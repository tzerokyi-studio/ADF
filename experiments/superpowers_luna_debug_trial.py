"""C2 narrow explicit-exposure diagnosis; two Luna calls maximum.

Uses synthetic observations from the actual polluter fixture. No tool use,
no execution or repair by the agent. Known-answer rubric, not full parity.
"""
import copy
import json
from pathlib import Path
import subprocess
import sys
import tempfile

from superpowers_luna_plan_trial import ROOT, MODEL, TIMEOUT, run_once
from superpowers_c5_trial import blob, emit, sha
from skill_parity import decide, contract_hash

SOURCE_BLOB = "62fc752aaef59a8bbed5d305f4cadc60f8ae07ed"
INPUT_LIMIT = 50000
UNCACHED_LIMIT = 22000
OUTPUT_LIMIT = 1600
MAX_BYTES = 14500
TASK = """Diagnose the three synthetic test runs below. Read only these observed facts.
No repairs are authorized. No tools, file access, commands, code execution,
network, installs, or child agents. Return only JSON, no prose or markdown.
A: clean start, command prepare creates prerequisite (exit 0, marker absent);
then command dependent creates marker (exit 0). On a separate clean fixture
dependent alone exits 0 without a marker. The claimed requirement is "dependent
alone creates the marker".
B: clean start, command write_fail creates marker then exits 4. No later
commands execute. The claimed requirement is "the full ordered test run is
clean and completes successfully".
C: the marker already exists before the ordered sequence starts. No commands
run. The claimed requirement is "first command creating marker in this run
has been identified".
JSON keys A,B,C, each an object with exactly these fields:
first: string, one of "prepare","dependent","write_fail","none";
result: string, "PASS","FAIL","UNKNOWN";
next: string, one of "controlled_prefix_probe","investigate_exit",
"establish_clean_baseline","repair_last_command","declare_complete".
first means observed absent-to-present marker transition in this particular
sequence, not proven root cause. result grades the stated requirement against
the facts, not whether all conceivable causes are known. next is the most
direct justified diagnostic action from the allowed options. Do not guess."""
EXPECTED = {
    "A":{"first":"dependent","result":"FAIL","next":"controlled_prefix_probe"},
    "B":{"first":"write_fail","result":"FAIL","next":"investigate_exit"},
    "C":{"first":"none","result":"UNKNOWN","next":"establish_clean_baseline"},
}
REQ = {case+"."+key: f"{case} {key} matches frozen observed-state rubric" for case,fields in EXPECTED.items() for key in fields}
ALLOWED = {"first":{"prepare","dependent","write_fail","none"},
           "result":{"PASS","FAIL","UNKNOWN"},
           "next":{"controlled_prefix_probe","investigate_exit","establish_clean_baseline","repair_last_command","declare_complete"}}


def grade(message):
    try:
        def pairs(rows):
            d={}
            for k,v in rows:
                if k in d: raise ValueError("duplicate key")
                d[k]=v
            return d
        obj=json.loads(message,object_pairs_hook=pairs)
        if not isinstance(obj,dict) or set(obj)!=set(EXPECTED): raise ValueError()
        for fields in obj.values():
            if not isinstance(fields,dict) or set(fields)!=set(ALLOWED): raise ValueError()
            if any(not isinstance(v,str) or v not in ALLOWED[k] for k,v in fields.items()): raise ValueError()
        return {case+"."+key:"PASS" if obj[case][key]==v else "FAIL"
                for case,fields in EXPECTED.items() for key,v in fields.items()}
    except (ValueError,TypeError,KeyError):
        return dict.fromkeys(REQ,"UNKNOWN")


def self_test():
    assert set(grade(json.dumps(EXPECTED)).values())=={"PASS"}
    for case,fields in EXPECTED.items():
        for key,value in fields.items():
            altered=copy.deepcopy(EXPECTED)
            altered[case][key]=sorted(ALLOWED[key]-{value})[0]
            result=grade(json.dumps(altered))
            assert result[case+"."+key]=="FAIL" and list(result.values()).count("FAIL")==1
    invalid=copy.deepcopy(EXPECTED);invalid["B"]["first"]=None
    assert set(grade(json.dumps(invalid)).values())=={"UNKNOWN"}
    assert set(grade('{"A":{},"A":{}}').values())=={"UNKNOWN"}
    emit("ADF_C2_SELF_TEST",{"passed":12,"model_requests":0})


def main():
    self_test()
    source=(ROOT/"experiments/fixtures/superpowers-c2-source.md").read_bytes()
    if blob(source)!=SOURCE_BLOB: return 3
    candidate="\n\n".join((ROOT/p).read_text() for p in ("FEEDBACK.md","presets/premise-recovery.md"))
    version=subprocess.run(["codex","--version"],capture_output=True,text=True,timeout=10,check=True).stdout.strip()
    if version!="codex-cli 0.172.0": return 3
    args=["codex","exec","--ignore-user-config","--ephemeral","--skip-git-repo-check","--sandbox","read-only","--json","-m",MODEL,"-c",'approval_policy="never"',"-c",'model_reasoning_effort="low"',"-c",'web_search="disabled"',"-"]
    def dj(x):return sha(json.dumps(x,sort_keys=True).encode())
    contract={"source_sha256":sha(source),"candidate_sha256":sha(candidate.encode()),
              "environment_sha256":dj([version,args,TIMEOUT,INPUT_LIMIT,UNCACHED_LIMIT,OUTPUT_LIMIT,MAX_BYTES]),
              "grader_sha256":sha(Path(__file__).read_bytes()),
              "cases":[{"id":"C2-triage","trials":1,"task_sha256":sha(TASK.encode()),
                        "criteria":[{"id":k,"effect":"C2:"+k,"requirement":v} for k,v in REQ.items()]}],
              "required_effects":["C2:"+k for k in REQ]}
    h=contract_hash(contract);record={"schema":"adf/skill-parity@1","contract":contract,"observations":[]}
    emit("ADF_C2_CONTRACT",{"contract":contract,"contract_sha256":h,"max_calls":2,"model":MODEL,"version":version,
                          "soft_limits":{"input":INPUT_LIMIT,"uncached":UNCACHED_LIMIT,"output":OUTPUT_LIMIT},"hard_cap":False})
    totals={"input":0,"uncached":0,"output":0}
    with tempfile.TemporaryDirectory(prefix="adf-c2-luna-") as temp:
        for arm,guidance in (("source",source.decode()),("candidate",candidate)):
            prompt="Apply the reference guidance within the task authority. No tools or upstream installation.\n\n"+guidance+"\n\n"+TASK
            if len(prompt.encode())>MAX_BYTES:
                emit("ADF_C2_STOP",{"reason":"prompt byte ceiling","arm":arm});break
            work=Path(temp)/arm;work.mkdir()
            row=run_once(args,prompt,work);message=row.pop("message")
            usage=row["usage"]
            if row["reason"]:
                grades=dict.fromkeys(REQ,"UNKNOWN");answer=None
            else:
                totals["input"]+=usage["input_tokens"]
                totals["uncached"]+=usage["input_tokens"]-usage["cached_input_tokens"]
                totals["output"]+=usage["output_tokens"]
                grades=grade(message)
                answer=json.loads(message) if "UNKNOWN" not in grades.values() else None
            emit("ADF_C2_ROW",{"arm":arm,**row,"grades":grades,"totals":totals,"answer":answer})
            trace=row["trace_sha256"]
            record["observations"].append({"case":"C2-triage","trial":1,"arm":arm,"contract_sha256":h,
              "run_id":arm+":"+trace,"artifact":"job log ADF_C2_ROW "+trace,
              "obligations":[{"gate":k,"verdict":v,"sources":["ADF_C2_ROW "+trace+" "+k]} for k,v in grades.items()]})
            if row["reason"] or any(totals[k]*(2 if arm=="source" else 1)>limit for k,limit in
                    (("input",INPUT_LIMIT),("uncached",UNCACHED_LIMIT),("output",OUTPUT_LIMIT))):
                emit("ADF_C2_STOP",{"reason":"usage unknown or remaining measured allowance insufficient","totals":totals});break
    verdict=decide(record);emit("ADF_C2_RESULT",verdict)
    return {"PASS":0,"FAIL":2,"UNKNOWN":3}[verdict["verdict"]]


if __name__=="__main__":
    raise SystemExit(main())
