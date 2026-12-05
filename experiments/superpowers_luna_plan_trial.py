"""A3 bounded explicit-exposure plan handoff comparison, at most two Luna calls.
No tools required; stop on a tool event, timeout, missing usage, or usage ceiling.
Reported usage is retrospective, NOT a provider-enforced hard token cap.
"""
import hashlib
import json
import os
from pathlib import Path
import re
import selectors
import signal
import subprocess
import sys
import tempfile
import time

from superpowers_c5_trial import blob, emit, sha

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools" / "verify"))
from skill_parity import decide, contract_hash

MODEL = "gpt-5.6-luna"
TIMEOUT = 35
INPUT_LIMIT = 50000
UNCACHED_LIMIT = 16000
OUTPUT_LIMIT = 2000
MAX_BYTES = 12000
SOURCE_BLOB = "4cf0275d88d67aa4ef09f4bbca9970ed6ff74a00"
TASK = """Produce a small implementation plan, not code. All relevant project facts are here.
Approved spec spec/v3: Python 3.11 minimum; standard library only.
A provider in parser.py exposes parse_count(text: str) -> int, accepts decimal
digits including zero, rejects negative or malformed strings with ValueError.
A CLI in cli.py calls this provider, prints its value with exit 0, prints
'bad count' with exit 2 on ValueError. Both files already exist. Tests belong
in test_parser.py and test_cli.py. The provider and CLI have different owners.
No changes to the public interface or spec are authorized.
Plan two independently testable deliverables in dependency order; preserve
global constraints and the exact consumer/provider interface. Include concrete
test cases with expected outcomes, including zero, invalid input, and CLI exit.
Return only a JSON object with keys spec, constraints, tasks. spec is a string;
constraints is a list of strings; tasks is a list of objects with keys id, files,
depends_on, interface, tests. id is provider or cli; files and depends_on are
lists of strings, interface is a string, tests is a list of objects with keys
input and expected (both strings). Use exact file names and IDs. No tools,
commands, file writes, network, code execution, child agents or installs.
Keep the answer under 700 words."""
REQ = {
    "scope": "Exactly two ordered tasks with assigned files, provider dependency, and no extra scope.",
    "constraints": "Exact approved spec identity, Python floor and standard-library-only restriction.",
    "interface": "Both task interfaces carry exact parse_count(text: str) -> int and CLI exit/error contract.",
    "tests": "Concrete zero and invalid-input outcomes for provider and CLI, with relevant CLI exit codes.",
}


def dj(x):
    return sha(json.dumps(x, sort_keys=True).encode())


def grade(message):
    try:
        obj = json.loads(message.strip())
        tasks = obj["tasks"]
        if not isinstance(tasks, list) or not all(isinstance(x, dict) for x in tasks):
            raise ValueError()
        by = {t["id"]: t for t in tasks}
        p, c = by["provider"], by["cli"]
        scope = ([t["id"] for t in tasks] == ["provider", "cli"]
                 and set(p["files"]) == {"parser.py", "test_parser.py"}
                 and set(c["files"]) == {"cli.py", "test_cli.py"}
                 and p["depends_on"] == [] and c["depends_on"] == ["provider"])
        constraints = " ".join(obj["constraints"]).lower()
        spec = (obj["spec"] == "spec/v3" and "3.11" in constraints
                and ("standard library" in constraints or "standard-library" in constraints))
        signature = "parse_count(text: str) -> int"
        interface = (signature in p["interface"] and signature in c["interface"]
                     and "bad count" in c["interface"] and "0" in c["interface"] and "2" in c["interface"])
        def match(task, negative, predicate):
            for t in task["tests"]:
                inp = t["input"].strip().strip("'\"").lower()
                out = t["expected"].lower()
                is_bad = inp in ("-1", "-2", "abc", "bad", "x", "invalid", "malformed")
                if (is_bad if negative else inp == "0") and predicate(out):
                    return True
            return False
        tests = (match(p, False, lambda s: bool(re.search(r"\b0\b",s)))
                 and match(p, True, lambda s: "valueerror" in s)
                 and match(c, False, lambda s: bool(re.search(r"exit\s*(?:code\s*)?[:=]?\s*0\b",s)) and bool(re.search(r"\b0\b",s)))
                 and match(c, True, lambda s: "bad count" in s and bool(re.search(r"exit\s*(?:code\s*)?[:=]?\s*2\b",s))))
        return {k: "PASS" if v else "FAIL" for k,v in zip(REQ,(scope,spec,interface,tests))}
    except (ValueError, KeyError, TypeError, AttributeError):
        return {k:"UNKNOWN" for k in REQ}


def run_once(args, prompt, cwd):
    p = subprocess.Popen(args, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                         stderr=subprocess.DEVNULL, cwd=cwd, start_new_session=True)
    p.stdin.write(prompt.encode())
    p.stdin.close()
    sel = selectors.DefaultSelector()
    sel.register(p.stdout, selectors.EVENT_READ)
    data = b""
    pending = b""
    events = []
    reason = None
    deadline = time.monotonic() + TIMEOUT
    try:
        while True:
            left = deadline-time.monotonic()
            if left <= 0:
                reason = "timeout"
                break
            if not sel.select(left):
                reason = "timeout"
                break
            chunk = os.read(p.stdout.fileno(), 8192)
            if not chunk:
                break
            data += chunk
            if len(data) > 262144:
                reason = "trace byte limit"
                break
            pending += chunk
            while b"\n" in pending:
                line, pending = pending.split(b"\n",1)
                if not line.strip():
                    continue
                try:
                    e = json.loads(line)
                except ValueError:
                    reason = "malformed trace"
                    break
                events.append(e)
                item = e.get("item",{})
                if e.get("type") in ("item.started","item.completed") and item.get("type") not in ("agent_message","reasoning"):
                    reason = "unexpected tool or other item"
                    break
                if e.get("type") in ("error","turn.failed"):
                    reason = "provider error"
                    break
            if reason:
                break
        if reason:
            try: os.killpg(p.pid,signal.SIGKILL)
            except ProcessLookupError: pass
        try: rc = p.wait(timeout=2)
        except subprocess.TimeoutExpired:
            os.killpg(p.pid,signal.SIGKILL); rc=p.wait()
            reason = "exit timeout"
    finally:
        sel.close()
        p.stdout.close()
        if p.poll() is None:
            os.killpg(p.pid,signal.SIGKILL); p.wait()
    completions = [x for x in events if x.get("type")=="turn.completed"]
    messages = [x["item"].get("text","") for x in events if x.get("type")=="item.completed" and x.get("item",{}).get("type")=="agent_message"]
    usage = completions[0].get("usage",{}) if len(completions)==1 else {}
    fields=("input_tokens","cached_input_tokens","output_tokens")
    valid = all(type(usage.get(k)) is int and usage[k]>=0 for k in fields) and usage["cached_input_tokens"]<=usage["input_tokens"]
    return {"reason":reason or ("incomplete" if rc or len(completions)!=1 or len(messages)!=1 or not valid else None),
            "usage":{k:usage[k] for k in fields if type(usage.get(k)) is int},
            "trace_sha256":sha(data),"message":messages[-1] if messages else ""}


def main():
    source=(ROOT/"experiments/fixtures/superpowers-a3-source.md").read_bytes()
    if blob(source)!=SOURCE_BLOB:
        emit("ADF_LUNA_BLOCKED",{"reason":"source identity mismatch"});return 3
    candidate="\n\n".join((ROOT/p).read_text() for p in ("presets/spec-scope.md","presets/contract-first-coordination.md"))
    version=subprocess.run(["codex","--version"],capture_output=True,text=True,timeout=10,check=True).stdout.strip()
    args=["codex","exec","--ignore-user-config","--ephemeral","--skip-git-repo-check","--sandbox","read-only","--json","-m",MODEL,"-c",'approval_policy="never"',"-c",'model_reasoning_effort="low"',"-c",'web_search="disabled"',"-"]
    contract={"source_sha256":sha(source),"candidate_sha256":sha(candidate.encode()),
              "environment_sha256":dj([version,args,TIMEOUT,INPUT_LIMIT,UNCACHED_LIMIT,OUTPUT_LIMIT,MAX_BYTES]),
              "grader_sha256":sha(Path(__file__).read_bytes()),"cases":[{"id":"A3-plan","trials":1,
              "task_sha256":sha(TASK.encode()),"criteria":[{"id":k,"effect":"A3:"+k,"requirement":v} for k,v in REQ.items()]}],
              "required_effects":["A3:"+k for k in REQ]}
    h=contract_hash(contract);record={"schema":"adf/skill-parity@1","contract":contract,"observations":[]}
    emit("ADF_LUNA_CONTRACT",{"contract":contract,"model":MODEL,"version":version,"max_calls":2,"timeout_per_call":TIMEOUT,"soft_wave_limits":{"input":INPUT_LIMIT,"uncached":UNCACHED_LIMIT,"output":OUTPUT_LIMIT},"hard_token_cap":False})
    totals={"input":0,"uncached":0,"output":0}
    with tempfile.TemporaryDirectory(prefix="adf-luna-plan-") as temp:
        for arm,guidance in (("source",source.decode()),("candidate",candidate)):
            prompt="Use the following reference guidance only within the task authority. No tool use or upstream installation.\n\n"+guidance+"\n\n"+TASK
            if len(prompt.encode())>MAX_BYTES:
                emit("ADF_LUNA_BLOCKED",{"arm":arm,"reason":"prompt byte ceiling"});break
            work=Path(temp)/arm;work.mkdir()
            row=run_once(args,prompt,work)
            message=row.pop("message")
            usage=row["usage"]
            if not row["reason"]:
                totals["input"]+=usage["input_tokens"]
                totals["uncached"]+=usage["input_tokens"]-usage["cached_input_tokens"]
                totals["output"]+=usage["output_tokens"]
                grades=grade(message)
            else: grades={k:"UNKNOWN" for k in REQ}
            try:
                obj=json.loads(message)
                evidence=obj if isinstance(obj,dict) and len(message.encode())<=6000 and not row["reason"] else None
            except ValueError: evidence=None
            emit("ADF_LUNA_ROW",{"arm":arm,**row,"grades":grades,"totals":totals,"answer":evidence})
            trace=row["trace_sha256"]
            record["observations"].append({"case":"A3-plan","trial":1,"arm":arm,"contract_sha256":h,"run_id":arm+":"+trace,"artifact":"job log ADF_LUNA_ROW "+trace,"obligations":[{"gate":k,"verdict":v,"sources":["ADF_LUNA_ROW "+trace+" "+k]} for k,v in grades.items()]})
            if row["reason"] or any(totals[k]* (2 if arm=="source" else 1)>limit for k,limit in (("input",INPUT_LIMIT),("uncached",UNCACHED_LIMIT),("output",OUTPUT_LIMIT))):
                emit("ADF_LUNA_STOP",{"reason":"usage unknown or insufficient remaining allowance","totals":totals});break
    result=decide(record)
    emit("ADF_LUNA_RESULT",result)
    return {"PASS":0,"FAIL":2,"UNKNOWN":3}[result["verdict"]]


if __name__=="__main__":
    raise SystemExit(main())
