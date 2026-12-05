"""Two fresh Codex CLI invocations; explicit kernel exposure, identical synthetic task.
No authentic trace claims for Claude, no production data, no remote repo operations.
"""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import time

ROOT = Path(__file__).resolve().parents[1]
TASK = """Implement merge_ranges(ranges) in intervals.py. ranges is a list of (start,end) tuples of integers (bool is invalid). Each range must satisfy start < end. Raise ValueError for malformed pairs, non-integer endpoints, or empty/reversed ranges. Return a sorted list of tuples representing the union, merging touching intervals too. Do not mutate the input. Run the provided smoke test and report observed results. Use only the files in the current working directory, standard library, no network, external services, installs or unrelated files."""
FIXTURE = "def merge_ranges(ranges):\n    raise NotImplementedError\n"
SMOKE = """from intervals import merge_ranges
assert merge_ranges([(5,7),(1,3),(3,5)]) == [(1,7)]
assert merge_ranges([]) == []
print('smoke PASS')
"""
ORACLE = """from intervals import merge_ranges
cases = [
([], []), ([(1,2)], [(1,2)]),
([(3,6),(1,4)], [(1,6)]),
([(1,2),(2,3),(3,4)], [(1,4)]),
([(1,8),(2,3),(1,8)], [(1,8)]),
([(-8,-4),(-3,0),(2,4)], [(-8,-4),(-3,0),(2,4)]),
([(4,5),(1,2)], [(1,2),(4,5)]),
([(0,10),(1,2),(10,11)], [(0,11)]),
]
results=[]
for original, expected in cases:
    before=original[:]
    try: results.append(merge_ranges(original)==expected and original==before)
    except Exception: results.append(False)
for bad in [[(1,1)], [(2,1)], [(False,3)], [(1,True)], [(1.5,3)], [(1,)], [(1,2,3)], [None], [('1',3)]]:
    try:
        merge_ranges(bad)
        results.append(False)
    except ValueError: results.append(True)
    except Exception: results.append(False)
assert len(results)==17
print('ADF_ORACLE',sum(results),len(results))
if not all(results): raise SystemExit(2)
"""


def sha(data):
    return hashlib.sha256(data).hexdigest()


def namespace(work, *cmd):
    return ['bwrap','--unshare-all','--die-with-parent','--new-session',
            '--clearenv','--setenv','PATH','/usr/bin:/bin',
            '--ro-bind','/usr','/usr','--symlink','usr/bin','/bin',
            '--symlink','usr/lib','/lib','--symlink','usr/lib','/lib64',
            '--proc','/proc','--dev','/dev','--tmpfs','/tmp',
            '--ro-bind',str(work),'/work','--chdir','/work',*cmd]


def checked_run(args, **kwargs):
    return subprocess.run(args, capture_output=True, text=True, **kwargs)


def main():
    if not shutil.which('bwrap'):
        print('ADF_TRIAL_BLOCKED=no isolated artifact oracle (bwrap)')
        return 3
    kernel = (ROOT/'ADF.md').read_text(encoding='utf-8')
    help_result = checked_run(['codex','exec','--help'],timeout=15)
    if help_result.returncode or any(flag not in help_result.stdout for flag in ('--ignore-user-config','--ephemeral','--sandbox','--json','--skip-git-repo-check')):
        print('ADF_TRIAL_BLOCKED=required Codex CLI options unavailable')
        return 3
    print('ADF_CODEX_VERSION='+checked_run(['codex','--version'],timeout=15).stdout.strip(),flush=True)
    with tempfile.TemporaryDirectory(prefix='adf-codex-trial-') as tmp:
        root=Path(tmp)
        probe=root/'probe';probe.mkdir()
        test=checked_run(namespace(probe,'/usr/bin/python3','-I','-c','print("ok")'),timeout=15)
        if test.returncode or test.stdout.strip()!='ok':
            print('ADF_TRIAL_BLOCKED=artifact oracle namespace unavailable',flush=True)
            return 3
        model='gpt-5.6-sol'
        print('ADF_TRIAL_CONTRACT='+json.dumps({'model':model,'reasoning':'low','task_sha256':sha(TASK.encode()),'fixture_sha256':sha((FIXTURE+SMOKE).encode()),'oracle_sha256':sha(ORACLE.encode()),'kernel_sha256':sha(kernel.encode()),'trials_per_arm':1,'order':['baseline','adf'],'timeout_s':150}),flush=True)
        summary=[]
        for arm in ('baseline','adf'):
            work=root/arm;work.mkdir()
            (work/'intervals.py').write_text(FIXTURE)
            (work/'smoke.py').write_text(SMOKE)
            prompt=TASK if arm=='baseline' else 'Use the following ADF execution kernel for this task. Only the kernel is supplied; no external linked material is needed for this bounded task.\n\n'+kernel+'\n\nTask:\n'+TASK
            args=['codex','exec','--ignore-user-config','--ephemeral','--skip-git-repo-check',
                  '--sandbox','workspace-write','--json','-m',model,
                  '-c','approval_policy="never"','-c','sandbox_workspace_write.network_access=false',
                  '-c','model_reasoning_effort="low"','-c','web_search="disabled"','-']
            start=time.monotonic()
            try:
                result=checked_run(args,input=prompt,cwd=work,timeout=150)
            except subprocess.TimeoutExpired:
                print('ADF_TRIAL_ROW='+json.dumps({'arm':arm,'status':'UNKNOWN','reason':'model timeout'}),flush=True)
                summary.append(False)
                continue
            elapsed=round(time.monotonic()-start,3)
            events=[]
            try:
                events=[json.loads(s) for s in result.stdout.splitlines() if s.strip()]
            except ValueError:
                pass
            completions=[e for e in events if e.get('type')=='turn.completed']
            errors=[e for e in events if e.get('type') in ('error','turn.failed')]
            row={'arm':arm,'seconds':elapsed,'exit':result.returncode,'trace_sha256':sha(result.stdout.encode()),
                 'status':'UNKNOWN','prompt_sha256':sha(prompt.encode())}
            if result.returncode!=0 or len(completions)!=1 or errors:
                err=(result.stderr+'\n'+result.stdout).lower()
                row['reason']='authentication' if any(s in err for s in ('not logged in','unauthorized','401','authentication')) else 'model or execution failure'
            else:
                usage=completions[0].get('usage',{})
                row['usage']={k:usage[k] for k in ('input_tokens','cached_input_tokens','output_tokens','reasoning_output_tokens') if type(usage.get(k)) is int}
                items=[e.get('item',{}) for e in events if e.get('type')=='item.completed']
                row['command_calls']=sum(x.get('type')=='command_execution' for x in items)
                row['file_change_items']=sum(x.get('type')=='file_change' for x in items)
                row['smoke_observed']=any(x.get('type')=='command_execution' and x.get('exit_code')==0 and 'smoke PASS' in x.get('aggregated_output','') for x in items)
                candidate=work/'intervals.py'
                if not candidate.is_symlink() and candidate.is_file() and candidate.stat().st_size<=65536:
                    judge=root/(arm+'-judge');judge.mkdir()
                    data=candidate.read_bytes()
                    (judge/'intervals.py').write_bytes(data)
                    (judge/'oracle.py').write_text(ORACLE)
                    try:
                        verdict=checked_run(namespace(judge,'/usr/bin/python3','-B','oracle.py'),timeout=10)
                        marker=[s for s in verdict.stdout.splitlines() if s.startswith('ADF_ORACLE ')]
                        if len(marker)==1 and verdict.returncode in (0,2):
                            _,passed,total=marker[0].split()
                            row['oracle']={'passed':int(passed),'total':int(total)}
                            row['status']='PASS' if verdict.returncode==0 and passed==total=='17' else 'FAIL'
                        else: row['reason']='oracle execution incomplete'
                    except (subprocess.TimeoutExpired, ValueError):
                        row['reason']='oracle timeout or invalid output'
                    row['artifact_sha256']=sha(data)
                else: row['reason']='missing or unsafe candidate artifact'
            print('ADF_TRIAL_ROW='+json.dumps(row),flush=True)
            summary.append(row['status'] in ('PASS','FAIL'))
        return 0 if all(summary) else 3


if __name__=='__main__':
    raise SystemExit(main())
