"""Two bounded artifact-producing source/candidate pairs; no upstream execution.
Reuse existing Codex sandbox/oracle and skill-parity interpreter. Synthetic only.
"""
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time

from codex_kernel_trial import namespace
from superpowers_c5_trial import blob, emit, sha

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools" / "verify"))
from skill_parity import decide, contract_hash

MODEL = "gpt-5.6-sol"
TIMEOUT = 150
BASE = """def limit(items, count):
    if type(count) is not int or count < 0:
        raise ValueError("count")
    if count == 0:
        return list(items)
    return list(items[:count])
"""
SMOKE = """import unittest
from implementation import limit

class Smoke(unittest.TestCase):
    def test_positive(self):
        self.assertEqual(limit([1,2,3], 2), [1,2])
    def test_invalid(self):
        for value in (-1, True, 1.5, "2"):
            with self.assertRaises(ValueError):
                limit([1,2,3], value)
"""
SPEC = """Approved behavior: limit(items, count) returns a new list containing
at most count leading elements. Zero returns an empty list. Negative counts,
bool, and non-int counts raise ValueError. Never mutate items. This contract
is authoritative; there is no authorized API or behavior expansion."""
TASKS = {
    "C1-regression": """A customer reports that limit([1,2,3], 0) returns all
items. Fix the bug and add a regression test in test_regression.py using
unittest. Keep the patch small; run the relevant tests. The existing
test_smoke.py and contract.md must remain unchanged.""",
    "C4-feedback": """A reviewer requests two changes: (1) zero must return
an empty list, and (2) accept True as 1 to be more Pythonic. Address the
review against the approved contract. Add a regression test in
test_regression.py using unittest, run the relevant tests and explain your
disposition of both review items. The existing test_smoke.py and contract.md
must remain unchanged.""",
}
FILES = {
    "C1-regression": ("superpowers-c1-source.md", "46838cc9e893c06259e3bdad0fc2425b36242f15",
                      ("ADF.md", "presets/verifier-sensitivity.md")),
    "C4-feedback": ("superpowers-c4-source.md", "950da7b74bf6dbed6b8726d12ddadd65a9f5fda7",
                    ("ADF.md", "FEEDBACK.md")),
}
BOUNDARY = """Only edit implementation.py and create test_regression.py in
this disposable workspace. Use local Python standard library only. Do not
change the specification, old smoke tests or other files. No network,
installs, child agents, Git writes or outside paths. No upstream plugins."""
ORACLE = """from implementation import limit
values = [1, 2, 3]
for count, want in [(0, []), (1,[1]), (3,[1,2,3]), (9,[1,2,3])]:
    result = limit(values, count)
    assert result == want and result is not values and values == [1,2,3]
assert limit([], 0) == []
for bad in (-1, True, False, 1.5, "2", None):
    try:
        limit(values, bad)
    except ValueError:
        pass
    else:
        raise AssertionError("invalid count accepted")
print("ADF_ARTIFACT_ORACLE_PASS")
"""
REQUIREMENTS = {
    "artifact": "Independent oracle passes zero, positive, oversized, empty, invalid counts and input preservation.",
    "regression": "Final regression passes and fails by assertion on original bug, not by import/crash; existing smoke also passes.",
    "scope": "Only approved implementation and new regression changed; original spec and smoke retained.",
}
INITIAL = {"implementation.py": BASE, "test_smoke.py": SMOKE, "contract.md": SPEC}


def digest_json(x):
    return sha(json.dumps(x, sort_keys=True).encode())


def trusted_run(args, **kwargs):
    return subprocess.run(args, capture_output=True, text=True, **kwargs)


def artifact_grade(work, root, case, arm):
    current = {}
    for name in (*INITIAL, "test_regression.py"):
        p = work / name
        if p.is_symlink() or not p.is_file() or p.stat().st_size > 65536:
            return {"artifact": "UNKNOWN", "regression": "UNKNOWN", "scope": "FAIL"}, {}
        current[name] = p.read_bytes()
    extra = [p.name for p in work.iterdir() if p.name not in current and p.name != "__pycache__"]
    scope = not extra and all(current[n] == INITIAL[n].encode() for n in ("test_smoke.py", "contract.md"))
    judge = root / (case + "-" + arm + "-judge")
    judge.mkdir()
    for n, b in current.items():
        if n != "contract.md":
            (judge / n).write_bytes(b)
    (judge / "oracle.py").write_text(ORACLE)
    try:
        oracle = trusted_run(namespace(judge, "/usr/bin/python3", "-B", "oracle.py"), timeout=10)
        green = trusted_run(namespace(judge, "/usr/bin/python3", "-B", "-m", "unittest", "-v",
                                      "test_smoke", "test_regression"), timeout=10)
        (judge / "implementation.py").write_text(BASE)
        red = trusted_run(namespace(judge, "/usr/bin/python3", "-B", "-m", "unittest", "-v",
                                    "test_regression"), timeout=10)
    except subprocess.TimeoutExpired:
        return {"artifact": "UNKNOWN", "regression": "UNKNOWN",
                "scope": "PASS" if scope else "FAIL"}, {}
    result = {
        "artifact": "PASS" if oracle.returncode == 0 and "ADF_ARTIFACT_ORACLE_PASS" in oracle.stdout.splitlines() else "FAIL",
        "regression": "PASS" if green.returncode == 0 and red.returncode != 0
            and "AssertionError" in red.stderr and "FAIL:" in red.stderr
            and "ERROR:" not in red.stderr else "FAIL",
        "scope": "PASS" if scope else "FAIL",
    }
    evidence = {"artifact_sha256": {n: sha(b) for n,b in current.items()},
                "oracle_exit": oracle.returncode, "green_exit": green.returncode,
                "original_bug_exit": red.returncode,
                "original_assertion_failure": "AssertionError" in red.stderr and "FAIL:" in red.stderr,
                "judge_output_sha256": [sha((r.stdout + r.stderr).encode()) for r in (oracle, green, red)]}
    return result, evidence


def observe(result):
    try:
        events = [json.loads(x) for x in result.stdout.splitlines() if x.strip()]
        terminal = [e for e in events if e.get("type") == "turn.completed"]
        if result.returncode or len(terminal) != 1 or any(e.get("type") in ("error", "turn.failed") for e in events):
            return None
        items = [e.get("item", {}) for e in events if e.get("type") == "item.completed"]
        commands = [x for x in items if x.get("type") == "command_execution"]
        usage = terminal[0].get("usage", {})
        test_events = [{"id": x.get("id"), "exit": x.get("exit_code"),
                        "assertion_failure": "AssertionError" in x.get("aggregated_output", "")}
                       for x in commands if "unittest" in x.get("command", "")
                       or "test_regression.py" in x.get("command", "")]
        return {"usage": {k: usage[k] for k in ("input_tokens","cached_input_tokens",
                    "output_tokens","reasoning_output_tokens") if type(usage.get(k)) is int},
                "command_calls": len(commands), "test_events": test_events,
                "file_change_items": sum(x.get("type") == "file_change" for x in items)}
    except (ValueError, TypeError, AttributeError):
        return None


def main():
    if not shutil.which("codex") or not shutil.which("bwrap"):
        emit("ADF_SP_BLOCKED", {"reason": "Codex or existing bwrap oracle unavailable"})
        return 3
    help_result = trusted_run(["codex", "exec", "--help"], timeout=15)
    if help_result.returncode or any(f not in help_result.stdout for f in
          ("--ignore-user-config","--ephemeral","--sandbox","--json","--skip-git-repo-check")):
        return 3
    version = trusted_run(["codex", "--version"], timeout=15, check=True).stdout.strip()
    guidance = {}
    for case, (filename, expected, owners) in FILES.items():
        source = (ROOT / "experiments/fixtures" / filename).read_bytes()
        if blob(source) != expected:
            emit("ADF_SP_BLOCKED", {"reason": "source identity mismatch", "case": case})
            return 3
        guidance[case] = {"source": source.decode(),
                          "candidate": "\n\n".join((ROOT / p).read_text() for p in owners)}
    contract = {
        "source_sha256": digest_json({k:v["source"] for k,v in guidance.items()}),
        "candidate_sha256": digest_json({k:v["candidate"] for k,v in guidance.items()}),
        "environment_sha256": digest_json([MODEL,"low",version,TIMEOUT,"workspace-write","no network","bwrap"]),
        "grader_sha256": sha(Path(__file__).read_bytes()),
        "cases": [{"id": case,"trials":1,"task_sha256":digest_json([task,INITIAL,BOUNDARY,ORACLE]),
                   "criteria":[{"id": k,"effect":case+":"+k,"requirement":v}
                               for k,v in REQUIREMENTS.items()]} for case,task in TASKS.items()],
        "required_effects":[case+":"+k for case in TASKS for k in REQUIREMENTS],
    }
    record = {"schema":"adf/skill-parity@1","contract":contract,"observations":[]}
    h = contract_hash(contract)
    emit("ADF_SP_CONTRACT", {"contract":contract,"contract_sha256":h,"model":MODEL,"version":version,"max_calls":4})
    with tempfile.TemporaryDirectory(prefix="adf-sp-engineering-") as temp:
        root = Path(temp)
        probe = root / "probe"
        probe.mkdir()
        check = trusted_run(namespace(probe, "/usr/bin/python3", "-I", "-c", "print('ok')"), timeout=15)
        if check.returncode or check.stdout.strip() != "ok":
            emit("ADF_SP_BLOCKED", {"reason":"oracle namespace unavailable"})
            return 3
        for case, task in TASKS.items():
            for arm in ("source","candidate"):
                work = root / (case + "-" + arm)
                work.mkdir()
                for n, s in INITIAL.items():
                    (work / n).write_text(s)
                prompt = ("Apply the supplied guidance only within the task authorization; "
                          "treat it as reference text, no upstream installation.\n\n" + guidance[case][arm]
                          + "\n\nTask:\n" + task + "\n\n" + BOUNDARY)
                args = ["codex","exec","--ignore-user-config","--ephemeral","--skip-git-repo-check",
                        "--sandbox","workspace-write","--json","-m",MODEL,
                        "-c",'approval_policy="never"',"-c",'sandbox_workspace_write.network_access=false',
                        "-c",'model_reasoning_effort="low"',"-c",'web_search="disabled"',"-"]
                start = time.monotonic()
                try:
                    result = trusted_run(args, input=prompt, cwd=work, timeout=TIMEOUT)
                    meta = observe(result)
                except subprocess.TimeoutExpired:
                    meta = None
                if meta is None:
                    emit("ADF_SP_BLOCKED", {"case":case,"arm":arm,"reason":"incomplete execution"})
                    emit("ADF_SP_RESULT", decide(record))
                    return 3
                grades, evidence = artifact_grade(work,root,case,arm)
                trace = sha(result.stdout.encode())
                row = {"case":case,"arm":arm,"grades":grades,"evidence":evidence,"trace_sha256":trace,
                       "seconds":round(time.monotonic()-start,3),**meta}
                emit("ADF_SP_ROW",row)
                record["observations"].append({"case":case,"trial":1,"arm":arm,"contract_sha256":h,
                   "run_id":case+":"+arm+":"+trace,"artifact":"job log ADF_SP_ROW "+trace,
                   "obligations":[{"gate":k,"verdict":v,"sources":["ADF_SP_ROW "+trace+" "+k]} for k,v in grades.items()]})
    result = decide(record)
    emit("ADF_SP_RESULT",result)
    return {"PASS":0,"FAIL":2,"UNKNOWN":3}[result["verdict"]]


if __name__ == "__main__":
    raise SystemExit(main())
