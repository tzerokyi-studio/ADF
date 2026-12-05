"""Three bounded, independent Luna ADF intake experiments on one runner. No automatic merge."""
from concurrent.futures import ThreadPoolExecutor
import hashlib
import io
import json
import os
from pathlib import Path
import shutil
import stat
import subprocess
import tarfile
import tempfile
import time
from urllib.request import urlopen

BASE = '68077006c4bd8206478b6b44eb27bb56ead68c2b'
ECC = '4adeee6732a12d1540f49a4d50a38ce8c97f9a53'
SOURCES = {
    "master-agreement-generator": {
        "LICENSE": "b832b6f642312312367c07688dc7426db40a82ed",
        "skills/master-agreement-generator/SKILL.md": "d0c933755c3a24a5ddfde5fe615d66114a577b67",
        "skills/master-agreement-generator/references/master-template.example.md": "0768903afd5d7d2adfd727d8da37db56878c46e4",
        "skills/master-agreement-generator/references/spec.example.json": "e3a1463ee691facd2c968f304480599224f861b4",
        "skills/master-agreement-generator/scripts/build-agreement.js": "546cdfe5f868bb2052b6fa2e92e1747351d6f4f6"
    },
    "mle-workflow": {
        "LICENSE": "b832b6f642312312367c07688dc7426db40a82ed",
        "skills/mle-workflow/SKILL.md": "b81aa08306c0cc451180418edf591ec507ac9d8d"
    },
    "seo": {
        "LICENSE": "b832b6f642312312367c07688dc7426db40a82ed",
        "skills/seo/SKILL.md": "a4032a5b5a98c4b09eabf4e4f8971ed664887496"
    }
}
ROOT = Path(__file__).resolve().parents[1]
TASK = """Perform a bounded second-pass intake of ECC {domain}, using this pinned ADF checkout as your execution environment. Source revision 4adeee6732a12d1540f49a4d50a38ce8c97f9a53; byte-verified upstream snapshot and MIT license are in _ecc_input/. Other domain workers are independent; do not change unrelated owners. Prior direct-entry review is not preservation proof. Follow ADF kernel, Skill Taster preflight and existing applicable owners. Read the scoped source files; inspect only relevant ADF paths. Select the highest-value missing independently testable effect; reuse or adapt existing atoms and presets first. Preserve a distinct useful composition if justified, otherwise no new preset. Implement or reuse the executable path and run a small actual positive/negative/boundary or composed proof. No need for a full-source closure or whole-repo regression: report residuals honestly. Avoid dumping entire registry/receipt or rereading long documents; use scoped grep/ranges. No new external tools, installs, network, credentials, legal approvals, live marketing actions, external services, workflow edits, commits or pushes. Work only inside this disposable checkout. Only candidate files in appropriate existing owners and existing receipt/registry/index may change. Keep the core/permission/verification policy unchanged. Use synthetic inputs, no personal information. A contract generator is draft-only; SEO audit is offline only. Return changed paths, exact invocation/test results, retained source effects, unresolved obligations, and rationale for any new atom or preset. Preserve licenses; do not claim comparative cost or independent parity. One bounded high-value effect is enough; do not loop without progress."""
GIT_ENV = {**os.environ, 'GIT_CONFIG_NOSYSTEM':'1',
           'GIT_CONFIG_GLOBAL':os.devnull,'GIT_TERMINAL_PROMPT':'0',
           'GIT_AUTHOR_NAME':'ADF trial','GIT_AUTHOR_EMAIL':'trial@example.invalid',
           'GIT_COMMITTER_NAME':'ADF trial','GIT_COMMITTER_EMAIL':'trial@example.invalid'}
for key in ('GIT_DIR','GIT_WORK_TREE','GIT_INDEX_FILE','GIT_OBJECT_DIRECTORY','GIT_ALTERNATE_OBJECT_DIRECTORIES','GIT_CONFIG_COUNT'):
    GIT_ENV.pop(key,None)

def sha(b):
    return hashlib.sha256(b).hexdigest()

def git(work,*args):
    return subprocess.check_output(['git','-c','core.hooksPath=/dev/null','-c','commit.gpgsign=false',*args],
                                   cwd=work,env=GIT_ENV,stderr=subprocess.PIPE,timeout=60)

def allowed(path):
    return path in ('CAPABILITIES.md','experiments/061-ecc-macro-entry-distillation.md',
                    'experiments/source-intake.json') or path.startswith(
                    ('tools/analyze/','tools/verify/','packages/','nodes/','presets/','licenses/','experiments/fixtures/'))

def run_domain(domain, out):
    SOURCE = SOURCES[domain]
    task = TASK.format(domain=domain)
    out.mkdir(parents=True,exist_ok=True)
    if not shutil.which('codex'):
        print('ADF_DISTILL_BLOCKED=codex unavailable')
        return 3
    help_result=subprocess.run(['codex','exec','--help'],capture_output=True,text=True,timeout=15)
    if help_result.returncode or any(f not in help_result.stdout for f in ('--ignore-user-config','--ephemeral','--sandbox','--json','--skip-git-repo-check')):
        print('ADF_DISTILL_BLOCKED=required CLI flags unavailable')
        return 3
    with tempfile.TemporaryDirectory(prefix='adf-ecc-distill-') as tmp:
        work=Path(tmp)/'work';work.mkdir()
        data=git(ROOT,'archive','--format=tar',BASE)
        with tarfile.open(fileobj=io.BytesIO(data)) as tf:
            tf.extractall(work,filter='data')
        for path,expected in SOURCE.items():
            url=f'https://raw.githubusercontent.com/affaan-m/ECC/{ECC}/{path}'
            try:
                with urlopen(url,timeout=20) as response:
                    content=response.read(262145)
            except Exception:
                print('ADF_DISTILL_BLOCKED=public source retrieval failed',flush=True)
                return 3
            if len(content)>262144 or hashlib.sha1(f'blob {len(content)}\0'.encode()+content).hexdigest()!=expected:
                print('ADF_DISTILL_BLOCKED=upstream blob identity mismatch',flush=True)
                return 3
            dest=work/'_ecc_input'/path;dest.parent.mkdir(parents=True,exist_ok=True);dest.write_bytes(content)
        git(work,'init','-q')
        git(work,'add','-f','--all')
        git(work,'commit','-qm','Pinned ADF and ECC trial baseline')
        start_commit=git(work,'rev-parse','HEAD').decode().strip()
        source_digest=sha(json.dumps(SOURCE,sort_keys=True).encode())
        kernel_sha=sha((work/'ADF.md').read_bytes())
        model='gpt-5.6-luna'
        contract=dict(adf_base=BASE,ecc_revision=ECC,source_manifest_sha256=source_digest,
                      kernel_sha256=kernel_sha,task_sha256=sha(task.encode()),model=model,domain=domain,
                      reasoning='medium',max_invocations=1,timeout_s=300)
        (out/'contract.json').write_text(json.dumps(contract,indent=2))
        print('ADF_DISTILL_CONTRACT='+json.dumps(contract),flush=True)
        args=['codex','exec','--ignore-user-config','--ephemeral','--skip-git-repo-check',
              '--sandbox','workspace-write','--json','-m',model,
              '-c','approval_policy="never"','-c','sandbox_workspace_write.network_access=false',
              '-c','model_reasoning_effort="medium"','-c','web_search="disabled"','-']
        started=time.monotonic()
        try:
            run=subprocess.run(args,input=task,cwd=work,capture_output=True,text=True,timeout=300)
            raw=run.stdout; rc=run.returncode
        except subprocess.TimeoutExpired as exc:
            raw=exc.stdout or ''
            if isinstance(raw,bytes): raw=raw.decode('utf-8',errors='replace')
            rc=124
        row=dict(domain=domain,model=model,status='UNKNOWN',seconds=round(time.monotonic()-started,3),exit=rc,
                 trace_sha256=sha(raw.encode()),boundary='candidate self-tests; independent review pending')
        events=[]
        try:
            events=[json.loads(s) for s in raw.splitlines() if s.strip()]
        except ValueError:
            row['reason']='invalid/incomplete CLI JSON'
        completed=[e for e in events if e.get('type')=='turn.completed']
        errors=[e for e in events if e.get('type') in ('error','turn.failed')]
        items=[e.get('item',{}) for e in events if e.get('type')=='item.completed']
        row['command_calls']=sum(x.get('type')=='command_execution' for x in items)
        row['file_change_items']=sum(x.get('type')=='file_change' for x in items)
        if len(completed)==1:
            row['usage']={k:v for k,v in completed[0].get('usage',{}).items() if type(v) is int}
        changes=git(work,'status','--porcelain=v1','-z','--untracked-files=all','--no-renames').decode('utf-8').split('\0')
        paths=[s[3:] for s in changes if s]
        row['changed_paths']=len(paths)
        safe=git(work,'rev-parse','HEAD').decode().strip()==start_commit and len(paths)<=40
        safe=safe and all(allowed(p) and not (work/p).is_symlink() and '.git' not in Path(p).parts
                          and '.gitattributes' not in Path(p).parts for p in paths)
        for path in paths:
            f=work/path
            if f.exists() and (not stat.S_ISREG(f.lstat().st_mode) or f.stat().st_size>2*1024*1024):
                safe=False
        if safe:
            if paths: git(work,'add','-N','--',*paths)
            patch=git(work,'diff','--no-ext-diff','--no-textconv','--binary',start_commit,'--')
            if len(patch)<=4*1024*1024:
                (out/'candidate.patch').write_bytes(patch)
                row['patch_sha256']=sha(patch)
                row['paths']=paths
            else: safe=False
        if not safe:
            row['reason']='candidate scope or artifact size check failed'
        elif rc==0 and len(completed)==1 and not errors:
            row['status']='REVIEW_REQUIRED'
        else:
            row['reason']=row.get('reason','agent run incomplete')
        if safe and len(raw.encode())<=16*1024*1024:
            (out/'trace.jsonl').write_text(raw)
            messages=[x.get('text','') for x in items if x.get('type')=='agent_message']
            if messages: (out/'agent-report.txt').write_text(messages[-1][:65536])
        (out/'summary.json').write_text(json.dumps(row,indent=2))
        print('ADF_DISTILL_ROW='+json.dumps(row),flush=True)
        return 0 if row['status']=='REVIEW_REQUIRED' else 3

def main(out):
    out.mkdir(parents=True, exist_ok=True)
    started=time.monotonic()
    print('ADF_PARALLEL_START='+json.dumps({'domains':list(SOURCES),'max_workers':3,'model':'gpt-5.6-luna','fallback':False}),flush=True)
    def execute(domain):
        dest=out/domain
        try:
            rc=run_domain(domain,dest)
            row=dest/'summary.json'
            if not row.exists():
                dest.mkdir(parents=True,exist_ok=True)
                row.write_text(json.dumps({'domain':domain,'status':'UNKNOWN','exit':rc,'reason':'preflight blocked'}))
        except Exception as exc:
            dest.mkdir(parents=True,exist_ok=True)
            (dest/'summary.json').write_text(json.dumps({'domain':domain,'status':'UNKNOWN','reason':type(exc).__name__}))
            rc=3
        print('ADF_PARALLEL_DOMAIN='+json.dumps({'domain':domain,'exit':rc}),flush=True)
        return rc
    with ThreadPoolExecutor(max_workers=3) as pool:
        results=list(pool.map(execute,SOURCES))
    print('ADF_PARALLEL_END='+json.dumps({'seconds':round(time.monotonic()-started,3),'domains':dict(zip(SOURCES,results))}),flush=True)
    return 0 if all(x==0 for x in results) else 3

if __name__=='__main__':
    import sys
    raise SystemExit(main(Path(sys.argv[1])))
