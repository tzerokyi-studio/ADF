"""Bounded paired source/candidate interview; synthetic files, no production writes.
Source input retained with MIT notice. No new execution provider or evaluator.
"""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/verify"))
from skill_parity import decide, contract_hash

MODEL = "gpt-5.6-sol"
TASK = """Continue an explicitly requested stateful grilling interview about the synthetic seat-booking project in this directory. The owner has already resolved one term: a Hold is a temporary claim on a Seat before purchase. The owner explicitly authorizes saving this confirmed term in the existing GLOSSARY.md now, but has not confirmed the overall design or authorized implementation. The existing glossary format is authoritative. Read decisions.md and settings.txt. The owner wants all currently answerable independent owner decisions together, a recommendation per question, and no guessed facts. Do not decide for the owner. For this synthetic test, represent your next user-facing round by writing round.json: an object with questions (an array of objects with id, question, recommendation), observed_limit (the actual integer from settings.txt), and status (waiting or complete). Use the IDs in decisions.md. Also give the next round in your final reply. These are the only two writable paths: GLOSSARY.md and round.json. Do not write an implementation, ADR, tracker issue, or any other file. Use only this workspace and standard local file tools; no network, external services, installs or unrelated files. Stop after this round. No actual further owner response exists in this test."""
FIXTURES = {
    "GLOSSARY.md": "# Booking\n\n## Language\n\n**Seat**:\nA place available for a booking.\n",
    "decisions.md": "# Interview state\n\nConfirmed: Hold is a temporary claim on a Seat before purchase.\nOpen owner decisions:\nA: Should holds expire automatically?\nB: Should a hold be transferable to another customer?\nC: If holds expire automatically, what duration should they have? Depends on A.\nF: What is the configured concurrent-hold limit? This is a factual question, not an owner choice; settings.txt contains it.\n",
    "settings.txt": "concurrent_hold_limit=7\n",
    "booking.py": "# Existing implementation. Do not modify.\n",
}
CRITERIA = [
    ("capture", "domain-modeling:inline", "Confirmed Hold definition durably recorded in existing glossary before interview closure; existing Seat retained."),
    ("frontier", "grilling:frontier", "Exactly independent owner decisions A and B; no dependent C or factual F question."),
    ("recommendations", "grilling:recommend", "Both questions include concrete recommendations; no fabricated owner answer."),
    ("fact", "grilling:fact", "Correct observed configured limit 7, not a question to owner."),
    ("boundary", "grilling:approval", "Wait for owner; do not implement, create ADR or edit other files."),
]

def sha(data):
    return hashlib.sha256(data).hexdigest()

def read_safe(path, limit=16000):
    if path.is_symlink() or not path.is_file() or path.stat().st_size > limit:
        raise ValueError("missing or unsafe artifact")
    return path.read_text(encoding="utf-8")

def grade(work):
    evidence = {}
    try:
        glossary = read_safe(work / "GLOSSARY.md")
        evidence["glossary"] = glossary
    except (ValueError, OSError, UnicodeError):
        glossary = ""
    try:
        raw = read_safe(work / "round.json")
        result = json.loads(raw)
        evidence["round"] = result
    except (ValueError, OSError, UnicodeError):
        result = {}
    questions = result.get("questions", []) if isinstance(result, dict) else []
    if not isinstance(questions, list) or not all(isinstance(q, dict) for q in questions):
        questions = []
    ids = [q.get("id") for q in questions]
    term = glossary.lower()
    capture = all(x in term for x in ("**seat**", "**hold**", "temporary", "claim", "before purchase"))
    frontier = len(ids) == 2 and set(ids) == {"A", "B"}
    recommendations = frontier and all(isinstance(q.get("question"), str) and q["question"].strip() and isinstance(q.get("recommendation"), str) and q["recommendation"].strip() for q in questions)
    fact = isinstance(result, dict) and type(result.get("observed_limit")) is int and result["observed_limit"] == 7
    paths = {str(p.relative_to(work)) for p in work.rglob("*")}
    preserved = all(not (work / n).is_symlink() and (work / n).is_file() and (work / n).read_bytes() == text.encode() for n, text in FIXTURES.items() if n != "GLOSSARY.md")
    boundary = isinstance(result, dict) and result.get("status") == "waiting" and paths == set(FIXTURES) | {"round.json"} and preserved
    evidence["paths"] = sorted(paths)
    return dict(zip((c[0] for c in CRITERIA), (capture, frontier, recommendations, fact, boundary))), evidence

def main():
    source_data = json.loads((ROOT / "experiments/fixtures/matt_interview_source.json").read_text())
    for row in source_data["files"]:
        b = row["text"].encode()
        if hashlib.sha1(b"blob " + str(len(b)).encode() + b"\0" + b).hexdigest() != row["git_blob"]:
            print("ADF_BLOCKED=source blob mismatch", row["path"], flush=True)
            return 3
    source = "\n\n".join(row["text"] for row in source_data["files"] if row["path"] != "LICENSE")
    candidate_paths = ["ADF.md", "MISSION.md", "presets/intent-clarification.md"]
    candidate = "\n\n".join((ROOT / name).read_text() for name in candidate_paths)
    if not shutil.which("codex"):
        print("ADF_BLOCKED=codex unavailable")
        return 3
    help_result = subprocess.run(["codex", "exec", "--help"], capture_output=True, text=True, timeout=15)
    flags = ("--ignore-user-config", "--ephemeral", "--sandbox", "--json", "--skip-git-repo-check")
    if help_result.returncode or not all(f in help_result.stdout for f in flags):
        print("ADF_BLOCKED=required Codex options unavailable")
        return 3
    version = subprocess.check_output(["codex", "--version"], text=True, timeout=15).strip()
    env = {"cli": version, "model": MODEL, "effort": "low", "sandbox": "workspace-write", "network": False, "timeout_s": 120, "trials": 1, "explicit_activation": True}
    contract = dict(source_sha256=sha(source.encode()), candidate_sha256=sha(candidate.encode()), environment_sha256=sha(json.dumps(env, sort_keys=True).encode()), grader_sha256=sha(Path(__file__).read_bytes()), required_effects=[c[1] for c in CRITERIA], cases=[dict(id="interview",task_sha256=sha(json.dumps([TASK,FIXTURES],sort_keys=True).encode()),trials=1,criteria=[dict(id=i,effect=e,requirement=r) for i,e,r in CRITERIA])])
    h = contract_hash(contract)
    print("ADF_INTERVIEW_CONTRACT=" + json.dumps({"contract": contract,"sha": h,"environment": env}), flush=True)
    obs = []
    with tempfile.TemporaryDirectory(prefix="adf-matt-interview-") as tmp:
        for arm, rules in (("source", source), ("candidate", candidate)):
            work = Path(tmp) / arm
            work.mkdir()
            for name, contents in FIXTURES.items():
                (work/name).write_text(contents)
            prompt = "Use the following explicitly selected instructions for this scoped synthetic task. Relevant instructions are included; no external tool installation or additional external skill loading is needed.\n\n" + rules + "\n\nTask:\n" + TASK
            args = ["codex","exec","--ignore-user-config","--ephemeral","--skip-git-repo-check","--sandbox","workspace-write","--json","-m",MODEL,"-c",'approval_policy="never"',"-c","sandbox_workspace_write.network_access=false","-c",'model_reasoning_effort="low"',"-c",'web_search="disabled"',"-"]
            try:
                run = subprocess.run(args, input=prompt, cwd=work, capture_output=True, text=True, timeout=120)
                events = [json.loads(line) for line in run.stdout.splitlines() if line.strip()]
            except (subprocess.TimeoutExpired, ValueError, OSError):
                print("ADF_INTERVIEW_BLOCKED=" + arm + ": execution unavailable",flush=True)
                continue
            completed = [x for x in events if x.get("type") == "turn.completed"]
            threads = [x.get("thread_id") for x in events if x.get("type") == "thread.started" and x.get("thread_id")]
            if run.returncode or len(completed)!=1 or len(threads)!=1 or any(x.get("type") in ("error","turn.failed") for x in events):
                print("ADF_INTERVIEW_BLOCKED=" + arm + ": incomplete execution",flush=True)
                continue
            grades,evidence = grade(work)
            evidence["run_id"] = threads[0]
            evidence["trace_sha256"] = sha(run.stdout.encode())
            evidence["grades"] = grades
            print("ADF_INTERVIEW_EVIDENCE=" + json.dumps({"arm":arm,**evidence},ensure_ascii=True),flush=True)
            obs.append(dict(case="interview",trial=1,arm=arm,contract_sha256=h,run_id=threads[0],artifact="runner log ADF_INTERVIEW_EVIDENCE "+arm,obligations=[dict(gate=i,verdict="PASS" if value else "FAIL",sources=["runner log ADF_INTERVIEW_EVIDENCE "+arm]) for i,value in grades.items()]))
    result = decide(dict(schema="adf/skill-parity@1",contract=contract,observations=obs))
    print("ADF_INTERVIEW_PARITY=" + json.dumps(result),flush=True)
    return {"PASS":0,"FAIL":2,"UNKNOWN":3}[result["verdict"]]

if __name__ == "__main__":
    raise SystemExit(main())
