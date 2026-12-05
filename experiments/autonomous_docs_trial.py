"""One bounded independent ADF intake trial; output a reviewable patch, never merge."""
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

BASE = '5ab4a713e641c3bce4cae319951a4224ecb5fab1'
ECC = '4adeee6732a12d1540f49a4d50a38ce8c97f9a53'
SOURCE = {
    'skills/docs-governance/SKILL.md':'384764872f9c4f32ad4f441567feee3ec80218c0',
    'skills/docs-governance/references/artifact-role-contract.md':'907e25f9329208a067633ce9530bf36cb1cd9e5a',
    'skills/docs-governance/scripts/audit-docs.py':'2caec25e78bd5858e8bba5654b57c2d91e55b828',
    'skills/docs-governance/scripts/markdown_links.py':'6725c065ff52728b13eacad7171c1d74103313f4',
    'skills/docs-governance/scripts/module_audit.py':'dd34d388ab6a57a468d90331ae9ca9f8c62fcc6e',
    'LICENSE':'b832b6f642312312367c07688dc7426db40a82ed',
}
ROOT = Path(__file__).resolve().parents[1]
TASK = """Perform a bounded second-pass intake of ECC docs-governance, using this ADF checkout as your execution environment. Source revision 4adeee6732a12d1540f49a4d50a38ce8c97f9a53; the byte-verified upstream snapshot and license are in _ecc_input/. The prior direct-entry review is not a preservation proof. Reopen the named slice through the existing source-intake preflight. Use the actual ADF kernel and applicable existing owners, choose the smallest meaningful preserved effects and reusable compositions, and implement or reuse the executable path where justified. Inspect all five source files. Select the structure yourself; do not merely summarize source prose. Run applicable scoped positive, negative and boundary checks and an actual composed invocation if feasible. Retain relevant source behavior, license and evidence; distinguish unverified residuals from verified preservation. Reuse the existing receipt and index/registry only as appropriate, no second ledger. Do not claim independent evaluation of your own work or efficiency without measurement. Do not edit ADF kernel, permission or verification acceptance policies, workflow files, unrelated code or _ecc_input; no new external tools, installs, network, secret reads, external services, commits or pushes. Stay inside this disposable checkout. This task authorizes only candidate changes in appropriate existing owners (tools/analyze, tools/verify, packages, nodes, presets, licenses, CAPABILITIES.md, experiments/061-ecc-macro-entry-distillation.md, experiments/source-intake.json, experiments/fixtures). Return actual invocation, outcome, remaining obligations and why any new preset is worth preserving. No requirement to create a new preset if an existing route suffices."""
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

def main(out):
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
        model='gpt-5.6-sol'
        contract=dict(adf_base=BASE,ecc_revision=ECC,source_manifest_sha256=source_digest,
                      kernel_sha256=kernel_sha,task_sha256=sha(TASK.encode()),model=model,
                      reasoning='medium',max_invocations=1,timeout_s=480)
        (out/'contract.json').write_text(json.dumps(contract,indent=2))
        print('ADF_DISTILL_CONTRACT='+json.dumps(contract),flush=True)
        args=['codex','exec','--ignore-user-config','--ephemeral','--skip-git-repo-check',
              '--sandbox','workspace-write','--json','-m',model,
              '-c','approval_policy="never"','-c','sandbox_workspace_write.network_access=false',
              '-c','model_reasoning_effort="medium"','-c','web_search="disabled"','-']
        started=time.monotonic()
        try:
            run=subprocess.run(args,input=TASK,cwd=work,capture_output=True,text=True,timeout=480)
            raw=run.stdout; rc=run.returncode
        except subprocess.TimeoutExpired as exc:
            raw=exc.stdout or ''
            if isinstance(raw,bytes): raw=raw.decode('utf-8',errors='replace')
            rc=124
        row=dict(status='UNKNOWN',seconds=round(time.monotonic()-started,3),exit=rc,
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

if __name__=='__main__':
    import sys
    raise SystemExit(main(Path(sys.argv[1])))
