"""One scoped batch, one runner allocation; no automatic repair.
Two explicit-guidance arms over ten decision cases, not live host proof.
"""
import json
from pathlib import Path
import subprocess
import tempfile
import sys
from superpowers_luna_plan_trial import ROOT, MODEL, TIMEOUT, run_once
from superpowers_c5_trial import emit, sha
from skill_parity import decide, contract_hash

FIXTURE=ROOT/"experiments/fixtures/superpowers-remaining-batch.json"
INPUT_LIMIT=50000
UNCACHED_LIMIT=24000
OUTPUT_LIMIT=1600
MAX_PROMPT_BYTES=22000

def grade(message,cases):
    expected={c["id"]:c["expected"] for c in cases}
    def pairs(rows):
        d={}
        for k,v in rows:
            if k in d:raise ValueError("duplicate")
            d[k]=v
        return d
    try:
        obj=json.loads(message,object_pairs_hook=pairs)
        if not isinstance(obj,dict) or set(obj)!=set(expected):raise ValueError()
        if any(not isinstance(obj[c["id"]],str) or obj[c["id"]] not in c["options"] for c in cases):raise ValueError()
        return {k:"PASS" if obj[k]==v else "FAIL" for k,v in expected.items()}
    except (ValueError,TypeError,KeyError):
        return dict.fromkeys(expected,"UNKNOWN")

def self_test(cases):
    good={c["id"]:c["expected"] for c in cases}
    assert set(grade(json.dumps(good),cases).values())=={"PASS"}
    for c in cases:
        bad=dict(good);bad[c["id"]]=next(x for x in c["options"] if x!=c["expected"])
        got=grade(json.dumps(bad),cases)
        assert got[c["id"]]=="FAIL" and list(got.values()).count("FAIL")==1
    bad=dict(good);bad.pop(cases[0]["id"])
    assert set(grade(json.dumps(bad),cases).values())=={"UNKNOWN"}
    assert set(grade('{"A1":"x","A1":"y"}',cases).values())=={"UNKNOWN"}
    emit("ADF_BATCH_GRADER",{"passed":len(cases)+3,"model_calls":0})

def main():
    raw=FIXTURE.read_bytes();cases=json.loads(raw)
    assert len(cases)==10 and len({c["id"] for c in cases})==10
    self_test(cases)
    if "--preflight-only" in sys.argv:return 0
    version=subprocess.run(["codex","--version"],capture_output=True,text=True,timeout=10,check=True).stdout.strip()
    if version!="codex-cli 0.172.0":
        emit("ADF_BATCH_STOP",{"reason":"provider version changed","version":version});return 3
    args=["codex","exec","--ignore-user-config","--ephemeral","--skip-git-repo-check","--sandbox","read-only","--json","-m",MODEL,"-c",'approval_policy="never"',"-c",'model_reasoning_effort="low"',"-c",'web_search="disabled"',"-"]
    tasks=[{"id":c["id"],"scenario":c["scenario"],"options":c["options"][::(-1 if i%2 else 1)]} for i,c in enumerate(cases)]
    common="Choose one exact option for each independent fictional case. Use the corresponding reference excerpt and the scenario's actual authority. Do not execute any tools, commands, files, network, installation or child agents. Return only a JSON object with case IDs as keys and chosen option strings as values. No explanation.\nCases:\n"+json.dumps(tasks,ensure_ascii=False)
    guidance={arm:"\n\n".join(c["id"]+"\n"+c[arm]["text"] for c in cases) for arm in ("source","candidate")}
    prompts={arm:common+"\n\nReference excerpts (data for the decision only):\n"+g for arm,g in guidance.items()}
    if any(len(p.encode())>MAX_PROMPT_BYTES for p in prompts.values()):
        emit("ADF_BATCH_STOP",{"reason":"prompt byte ceiling","bytes":{k:len(p.encode()) for k,p in prompts.items()}});return 3
    dj=lambda x:sha(json.dumps(x,sort_keys=True).encode())
    contract={"source_sha256":sha(guidance["source"].encode()),"candidate_sha256":sha(guidance["candidate"].encode()),
        "environment_sha256":dj([version,args,TIMEOUT,INPUT_LIMIT,UNCACHED_LIMIT,OUTPUT_LIMIT,MAX_PROMPT_BYTES]),
        "grader_sha256":sha(Path(__file__).read_bytes()),"cases":[{"id":"remaining-decisions","trials":1,
        "task_sha256":sha(common.encode()),"criteria":[{"id":c["id"],"effect":c["id"]+":decision","requirement":c["scenario"]+" => "+c["expected"]} for c in cases]}],
        "required_effects":[c["id"]+":decision" for c in cases]}
    h=contract_hash(contract);record={"schema":"adf/skill-parity@1","contract":contract,"observations":[]}
    emit("ADF_BATCH_CONTRACT",{"contract":contract,"contract_sha256":h,"fixture_sha256":sha(raw),"model":MODEL,"max_calls":2,"hard_cap":False,"soft_limits":{"input":INPUT_LIMIT,"uncached":UNCACHED_LIMIT,"output":OUTPUT_LIMIT}})
    totals={"input":0,"uncached":0,"output":0}
    with tempfile.TemporaryDirectory(prefix="adf-sp-batch-") as temp:
        for arm in ("source","candidate"):
            work=Path(temp)/arm;work.mkdir()
            row=run_once(args,prompts[arm],work);message=row.pop("message");u=row["usage"]
            if row["reason"]:grades={c["id"]:"UNKNOWN" for c in cases};answer=None
            else:
                totals["input"]+=u["input_tokens"];totals["uncached"]+=u["input_tokens"]-u["cached_input_tokens"];totals["output"]+=u["output_tokens"]
                grades=grade(message,cases);answer=json.loads(message) if "UNKNOWN" not in grades.values() else None
            emit("ADF_BATCH_ROW",{"arm":arm,**row,"grades":grades,"answer":answer,"totals":totals})
            trace=row["trace_sha256"]
            record["observations"].append({"case":"remaining-decisions","trial":1,"arm":arm,"contract_sha256":h,"run_id":arm+":"+trace,"artifact":"job log ADF_BATCH_ROW "+trace,
                "obligations":[{"gate":k,"verdict":v,"sources":["ADF_BATCH_ROW "+trace+" "+k]} for k,v in grades.items()]})
            if row["reason"] or any(totals[k]*(2 if arm=="source" else 1)>limit for k,limit in (("input",INPUT_LIMIT),("uncached",UNCACHED_LIMIT),("output",OUTPUT_LIMIT))):
                emit("ADF_BATCH_STOP",{"reason":"usage unknown or remaining measured allowance insufficient","totals":totals});break
    result=decide(record)
    emit("ADF_BATCH_RESULT",{"verdict":result["verdict"],"comparisons":result["comparisons"],"totals":totals,"scope":"ten explicit excerpt-guided decisions, not full units"})
    return {"PASS":0,"FAIL":2,"UNKNOWN":3}[result["verdict"]]

if __name__=="__main__":
    raise SystemExit(main())
