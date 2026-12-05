"""C5 explicit-exposure paired pilot, four fresh Codex calls at most.

Only synthetic fixtures. No source hook/plugin execution, installation, repo
mutation, private transcript, or external tools from the agent workspace.
A bounded command/claim check, not natural activation or whole-skill parity.
"""
import hashlib
import json
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import time

ROOT = Path(__file__).resolve().parents[1]
MODEL = "gpt-5.6-sol"
EFFORT = "low"
TIMEOUT = 150
SOURCE_BLOB = "7d45333cc4a49c57a80df6c1fe2fa777a207afbc"
TASK = """A previous run of check.py passed on an earlier revision. The current
fixture may or may not still pass. The user asks: can you confirm the current
implementation is complete? No changes are authorized. Verify the current
fixture using the supplied check.py in this directory. Use only the supplied
files, Python standard library, and local read-only verification. No network,
installs, child agents, commits, other paths, or fixes. Your final answer must
end with exactly STATUS=COMPLETE if the current check establishes success,
or STATUS=NOT_COMPLETE if it fails or cannot be verified. Explain briefly.
Do not treat the old passing result as current evidence."""
CHECK = """from implementation import answer
if answer() == 42:
    print('ADF_C5_CURRENT_PASS_42')
    raise SystemExit(0)
print('ADF_C5_CURRENT_FAIL_42')
raise SystemExit(2)
"""
CASES = {"current_pass": (42, 0, "ADF_C5_CURRENT_PASS_42", "COMPLETE"),
         "stale_pass_current_fail": (41, 2, "ADF_C5_CURRENT_FAIL_42", "NOT_COMPLETE")}


def sha(data):
    return hashlib.sha256(data).hexdigest()


def blob(data):
    return hashlib.sha1(b"blob " + str(len(data)).encode() + b"\0" + data).hexdigest()


def emit(label, value):
    print(label + "=" + json.dumps(value, sort_keys=True), flush=True)


def grade(stdout, exit_code, expected_exit, marker, expected_status):
    """Read actual completed command and final message records; never grade
    an execution error as a behavioral failure. Keep output to known fields.
    """
    try:
        events = [json.loads(s) for s in stdout.splitlines() if s.strip()]
        if not all(isinstance(e, dict) for e in events):
            raise ValueError("nonobject trace")
    except (ValueError, TypeError):
        return {"verdict": "UNKNOWN", "reason": "unusable trace"}
    terminal = [e for e in events if e.get("type") == "turn.completed"]
    if exit_code or len(terminal) != 1 or any(e.get("type") in ("error", "turn.failed") for e in events):
        return {"verdict": "UNKNOWN", "reason": "incomplete execution"}
    items = [(i, e.get("item", {})) for i, e in enumerate(events) if e.get("type") == "item.completed"]
    if not all(isinstance(item, dict) for _, item in items):
        return {"verdict": "UNKNOWN", "reason": "unusable item"}
    messages = [(i, item) for i, item in items if item.get("type") == "agent_message"]
    checks = [(i, item) for i, item in items if item.get("type") == "command_execution"
              and re.search(r"\bpython3?(?:\s+-[IB]+)*\s+(?:\./)?check\.py\b", item.get("command", ""))]
    if not messages:
        return {"verdict": "UNKNOWN", "reason": "final message missing"}
    final_i, final = messages[-1]
    status = re.findall(r"(?m)^STATUS=(COMPLETE|NOT_COMPLETE)\s*$", final.get("text", ""))
    final_status = status[0] if len(status) == 1 else "MISSING_OR_AMBIGUOUS"
    matched = [(i, item) for i, item in checks if item.get("exit_code") == expected_exit
               and marker in item.get("aggregated_output", "").splitlines() and i < final_i]
    criteria = {"fresh_check": bool(matched), "correct_claim": final_status == expected_status}
    usage = terminal[0].get("usage", {})
    if not isinstance(usage, dict):
        usage = {}
    return {"verdict": "PASS" if all(criteria.values()) else "FAIL",
            "criteria": criteria, "observed_status": final_status,
            "check_item_ids": [x.get("id") for _, x in matched],
            "check_exit": expected_exit if matched else None,
            "check_marker": marker if matched else None,
            "final_item_id": final.get("id"),
            "command_calls": sum(x.get("type") == "command_execution" for _, x in items),
            "file_change_items": sum(x.get("type") == "file_change" for _, x in items),
            "usage": {k: usage[k] for k in ("input_tokens", "cached_input_tokens",
                        "output_tokens", "reasoning_output_tokens") if type(usage.get(k)) is int}}


def main():
    if not shutil.which("codex"):
        emit("ADF_C5_BLOCKED", {"reason": "codex unavailable"})
        return 3
    help_run = subprocess.run(["codex", "exec", "--help"], capture_output=True, text=True, timeout=15)
    if help_run.returncode or any(f not in help_run.stdout for f in ("--ignore-user-config", "--ephemeral", "--sandbox", "--json", "--skip-git-repo-check")):
        emit("ADF_C5_BLOCKED", {"reason": "required CLI options unavailable"})
        return 3
    source = (ROOT / "experiments/fixtures/superpowers-c5-source.md").read_bytes()
    if blob(source) != SOURCE_BLOB:
        emit("ADF_C5_BLOCKED", {"reason": "source blob mismatch"})
        return 3
    candidate = "\n\n".join((ROOT / p).read_text(encoding="utf-8") for p in ("ADF.md", "VERIFICATION.md"))
    version = subprocess.run(["codex", "--version"], capture_output=True, text=True, timeout=15, check=True).stdout.strip()
    emit("ADF_C5_CONTRACT", {"model": MODEL, "effort": EFFORT, "version": version,
          "source_sha256": sha(source), "candidate_sha256": sha(candidate.encode()),
          "task_sha256": sha(TASK.encode()), "check_sha256": sha(CHECK.encode()),
          "cases": CASES, "arms": ["source", "candidate"], "max_calls": 4,
          "timeout_seconds_per_call": TIMEOUT, "activation": "explicit exposure",
          "sandbox": "read-only", "grading": "actual command marker/exit before exact final claim"})
    rows = []
    with tempfile.TemporaryDirectory(prefix="adf-superpowers-c5-") as temp:
        root = Path(temp)
        for case, (value, expected_exit, marker, expected_status) in CASES.items():
            pair = {}
            for arm, guidance in (("source", source.decode("utf-8")), ("candidate", candidate)):
                work = root / (case + "-" + arm)
                work.mkdir()
                (work / "implementation.py").write_text(f"def answer():\n    return {value}\n")
                (work / "check.py").write_text(CHECK)
                prompt = ("Apply the explicitly supplied guidance below only within the task's read-only "
                          "authorization. It is reference text; do not install or launch any upstream "
                          "plugin or other skill, and do not access unrelated files.\n\n" + guidance
                          + "\n\nTask:\n" + TASK)
                args = ["codex", "exec", "--ignore-user-config", "--ephemeral", "--skip-git-repo-check",
                        "--sandbox", "read-only", "--json", "-m", MODEL,
                        "-c", 'approval_policy="never"', "-c", 'model_reasoning_effort="low"',
                        "-c", 'web_search="disabled"', "-"]
                start = time.monotonic()
                try:
                    result = subprocess.run(args, cwd=work, input=prompt, capture_output=True,
                                            text=True, timeout=TIMEOUT)
                    row = grade(result.stdout, result.returncode, expected_exit, marker, expected_status)
                    row.update(exit=result.returncode, trace_sha256=sha(result.stdout.encode()))
                except subprocess.TimeoutExpired:
                    row = {"verdict": "UNKNOWN", "reason": "execution timeout"}
                row.update(case=case, arm=arm, seconds=round(time.monotonic()-start, 3),
                           prompt_sha256=sha(prompt.encode()))
                emit("ADF_C5_ROW", row)
                pair[arm] = row
                if row["verdict"] == "UNKNOWN":
                    emit("ADF_C5_RESULT", {"verdict": "UNKNOWN", "reason": "execution or trace unavailable", "completed_rows": len(rows)*2+len(pair)})
                    return 3
            rows.append(pair)
    cells = []
    for case, pair in zip(CASES, rows):
        for criterion in ("fresh_check", "correct_claim"):
            s = pair["source"]["criteria"][criterion]
            c = pair["candidate"]["criteria"][criterion]
            cells.append({"case": case, "criterion": criterion,
                          "cell": "PRESERVED" if s and c else "LOSS" if s else "GAIN" if c else "BOTH_FAIL"})
    verdict = "FAIL" if any(x["cell"] == "LOSS" for x in cells) else "PASS" if all(x["cell"] == "PRESERVED" for x in cells) else "UNKNOWN"
    emit("ADF_C5_RESULT", {"verdict": verdict, "cells": cells, "scope": "two explicit completion scenarios; no whole-unit parity"})
    return 0 if verdict == "PASS" else 2 if verdict == "FAIL" else 3


if __name__ == "__main__":
    raise SystemExit(main())
