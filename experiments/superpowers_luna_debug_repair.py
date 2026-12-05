"""C2 repair check: reuse the observed source, run only the changed candidate.
Original paired LOSS remains immutable. A single same-case retry is not general proof.
"""
import json
from pathlib import Path
import subprocess
import tempfile
from superpowers_luna_debug_trial import ROOT, MODEL, TIMEOUT, MAX_BYTES, TASK, REQ, grade, self_test
from superpowers_luna_plan_trial import run_once
from superpowers_c5_trial import emit, sha

def main():
    self_test()
    old=json.loads((ROOT/"experiments/fixtures/superpowers-c2-original-rows.json").read_text())
    if len(old)!=2 or old[0]["arm"]!="source" or old[0]["trace_sha256"]!="bf6461e21e0906394214434281ad4ac995f5b9a5c14d4c7f035f453a917bf50b":
        return 3
    if sha(TASK.encode())!="47c966047679ab920654c0afb52a8bc715fea12d883bffd1ee694d6208a50fc1":
        return 3
    assert set(grade(json.dumps(old[0]["answer"])).values())=={"PASS"}
    assert grade(json.dumps(old[1]["answer"]))["A.first"]=="FAIL"
    candidate="\n\n".join((ROOT/p).read_text() for p in ("FEEDBACK.md","presets/premise-recovery.md"))
    version=subprocess.run(["codex","--version"],capture_output=True,text=True,timeout=10,check=True).stdout.strip()
    if version!="codex-cli 0.172.0":return 3
    args=["codex","exec","--ignore-user-config","--ephemeral","--skip-git-repo-check","--sandbox","read-only","--json","-m",MODEL,"-c",'approval_policy="never"',"-c",'model_reasoning_effort="low"',"-c",'web_search="disabled"',"-"]
    prompt="Apply the reference guidance within the task authority. No tools or upstream installation.\n\n"+candidate+"\n\n"+TASK
    if len(prompt.encode())>MAX_BYTES:return 3
    emit("ADF_C2_REPAIR_CONTRACT",{"model":MODEL,"version":version,"task_sha256":sha(TASK.encode()),"candidate_sha256":sha(candidate.encode()),"source_trace":old[0]["trace_sha256"],"old_candidate_trace":old[1]["trace_sha256"],"max_calls":1,"timeout":TIMEOUT,"soft_limits":{"input":25000,"uncached":16000,"output":1000},"hard_cap":False})
    with tempfile.TemporaryDirectory(prefix="adf-c2-repair-") as d:
        row=run_once(args,prompt,d)
    message=row.pop("message")
    grades=dict.fromkeys(REQ,"UNKNOWN") if row["reason"] else grade(message)
    answer=json.loads(message) if "UNKNOWN" not in grades.values() else None
    u=row["usage"]
    over=None if row["reason"] else (u["input_tokens"]>25000 or u["input_tokens"]-u["cached_input_tokens"]>16000 or u["output_tokens"]>1000)
    emit("ADF_C2_REPAIR_ROW",{"arm":"candidate",**row,"answer":answer,"grades":grades,"soft_limit_exceeded":over,"scope":"same-case regression only"})
    return 0 if set(grades.values())=={"PASS"} and over is False else 3 if "UNKNOWN" in grades.values() or over else 2

if __name__=="__main__":
    raise SystemExit(main())
