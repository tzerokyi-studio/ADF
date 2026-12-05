"""Resume A3 with ONE candidate call and the unchanged task/model/owners.
Historical source answer retained; original frozen grading stays untouched.
Deterministic structure check; free-text semantic grading requires readback.
"""
import copy
import json
from pathlib import Path
import subprocess
import tempfile

from superpowers_luna_plan_trial import ROOT, MODEL, TASK, MAX_BYTES, TIMEOUT, run_once
from superpowers_c5_trial import emit, sha

SOURCE = ROOT / "experiments/fixtures/superpowers-a3-luna-source-answer.json"


def scope_grade(message):
    try:
        obj=json.loads(message)
        tasks=obj['tasks']
        if not isinstance(tasks,list) or not all(isinstance(t,dict) for t in tasks): return 'UNKNOWN'
        if [t['id'] for t in tasks]!=['provider','cli']: return 'FAIL'
        for t,files,deps in zip(tasks, (['parser.py','test_parser.py'],['cli.py','test_cli.py']), ([],['provider'])):
            if not isinstance(t['files'],list) or not all(isinstance(f,str) for f in t['files']) or not isinstance(t['depends_on'],list): return 'UNKNOWN'
            if sorted(t['files'])!=sorted(files) or t['depends_on']!=deps: return 'FAIL'
        return 'PASS'
    except (ValueError,KeyError,TypeError): return 'UNKNOWN'


def self_test():
    base={'spec':'Implement spec/v3', 'constraints':['Python 3.11 minimum','Standard library only'],'tasks':[{'id':'provider','files':['parser.py','test_parser.py'],'depends_on':[]},{'id':'cli','files':['cli.py','test_cli.py'],'depends_on':['provider']}]}
    assert scope_grade(json.dumps(base))=='PASS'
    for key, val in [('files',['cli.py','test_cli.py','extra.py']),('depends_on',[])]:
        bad=copy.deepcopy(base);bad['tasks'][1][key]=val;assert scope_grade(json.dumps(bad))=='FAIL'
    bad=copy.deepcopy(base);bad['tasks'].reverse();assert scope_grade(json.dumps(bad))=='FAIL'
    bad=copy.deepcopy(base);bad['tasks'][1]['files']='cli.py';assert scope_grade(json.dumps(bad))=='UNKNOWN'
    assert scope_grade('not JSON')=='UNKNOWN'
    emit("ADF_A3_SELF_TEST",{"passed":6,"model_requests":0})


def main():
    self_test()
    previous=json.loads(SOURCE.read_text())
    if previous.get("trace_sha256")!="7946ebd7b63fa959e8734620e60a3b14f6b56f90753b4699861100410e985098":
        return 3
    assert scope_grade(json.dumps(previous["answer"]))=="PASS"
    candidate="\n\n".join((ROOT/p).read_text() for p in ("presets/spec-scope.md","presets/contract-first-coordination.md"))
    if sha(candidate.encode())!="bc40c41b66cca78708c9e0d93a5cd5b8fea84643989bfbf6da6df204e2e77c51" or sha(TASK.encode())!="17bb47ff3b76f56b3954d96b1ab13ef00d557f15fd6fdeff00d23652b56a7aca":
        emit("ADF_A3_BLOCKED",{"reason":"historical task or candidate identity changed"});return 3
    version=subprocess.run(["codex","--version"],capture_output=True,text=True,timeout=10,check=True).stdout.strip()
    if version!="codex-cli 0.172.0":
        emit("ADF_A3_BLOCKED",{"reason":"provider version changed","version":version});return 3
    prompt="Use the following reference guidance only within the task authority. No tool use or upstream installation.\n\n"+candidate+"\n\n"+TASK
    if len(prompt.encode())>MAX_BYTES:return 3
    args=["codex","exec","--ignore-user-config","--ephemeral","--skip-git-repo-check","--sandbox","read-only","--json","-m",MODEL,"-c",'approval_policy="never"',"-c",'model_reasoning_effort="low"',"-c",'web_search="disabled"',"-"]
    emit("ADF_A3_CONTRACT",{"max_calls":1,"model":MODEL,"version":version,"timeout":TIMEOUT,
        "soft_limits":{"input":25000,"uncached":16000,"output":1000},"hard_cap":False,
        "historical_source_trace":previous["trace_sha256"],"historical_source_usage":previous["usage"],
        "task_sha256":sha(TASK.encode()),"candidate_sha256":sha(candidate.encode()),
        "grader":"scope only automated; semantic readback required; not original frozen parity"})
    with tempfile.TemporaryDirectory(prefix="adf-a3-resume-") as d:
        row=run_once(args,prompt,d)
    message=row.pop("message")
    answer=None
    try:
        obj=json.loads(message)
        if isinstance(obj,dict) and len(message.encode())<=6000 and not row["reason"]: answer=obj
    except ValueError: pass
    usage=row["usage"]
    over=None if row["reason"] else (usage["input_tokens"]>25000 or usage["input_tokens"]-usage["cached_input_tokens"]>16000 or usage["output_tokens"]>1000)
    emit("ADF_A3_ROW",{"arm":"candidate",**row,"answer":answer,
        "scope":scope_grade(message) if answer is not None else "UNKNOWN","soft_limit_exceeded":over,
        "semantic":"REVIEW_REQUIRED","paired_verdict":"UNKNOWN"})
    return 0 if answer is not None and over is False else 3


if __name__=="__main__":
    raise SystemExit(main())
