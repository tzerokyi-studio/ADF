#!/usr/bin/env python3
"""One scoped source/ADF comparison batch. Fixtures only, no real Git mutation."""
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
for sub in ('tools/verify', 'tools/transform', 'tools/analyze'):
    sys.path.insert(0, str(ROOT / sub))

from git_query import history, status, branches, patch, show, remotes
from git_change import stage, unstage, commit, create_branch, switch, merge_ff, merge_commit
from github_project import next_item_page, reconcile_item_batch

def git(path, *args):
    return subprocess.check_output(['git', *args], cwd=path, timeout=20,
                                   stderr=subprocess.PIPE).decode().strip()

def snapshot(path):
    return (git(path, 'status', '--porcelain=v1'), git(path, 'ls-files', '--stage'),
            git(path, 'rev-parse', 'HEAD^{tree}'),
            (path / 'a.txt').read_text(), (path / 'b.txt').read_text())

def check(condition, label):
    if not condition:
        raise AssertionError(label)

def local():
    import git as gp
    from mcp_server_git import server as src
    os.environ.update(GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM='1',
                      GIT_AUTHOR_DATE='2020-01-01 00:00:00 +0000',
                      GIT_COMMITTER_DATE='2020-01-01 00:00:00 +0000')
    with tempfile.TemporaryDirectory(prefix='adf-git-pair-') as temp:
        seed = Path(temp) / 'seed'
        seed.mkdir()
        git(seed, 'init', '-q', '-b', 'main')
        for k, v in [('user.name','Fixture'), ('user.email','fixture@example.invalid'),
                     ('core.hooksPath',os.devnull), ('commit.gpgsign','false')]:
            git(seed, 'config', k, v)
        for name in ('a.txt','b.txt'):
            (seed / name).write_text('base\n')
        git(seed, 'add', '--', 'a.txt','b.txt')
        git(seed, 'commit', '-qm','base')
        base = git(seed,'rev-parse','HEAD')
        git(seed,'remote','add','origin','https://fixture:fake-secret@example.invalid/repo')
        s, c = Path(temp)/'source', Path(temp)/'candidate'
        shutil.copytree(seed,s)
        shutil.copytree(seed,c)
        repo = gp.Repo(s)
        branch = 'refs/heads/main'
        other = 'refs/heads/other'
        checks = []
        def passed(effect):
            checks.append(effect)
            print('ADF_GIT_SOURCE_PAIR_PASS', effect, flush=True)
        check(base in src.git_log(repo)[0] and history(c)['items'][0]['sha']==base,'history')
        passed('G01')
        check(src.git_branch(repo,'local').strip()=='* main' and
              [x['ref'] for x in branches(c,'local')['items']]==[branch],'branches')
        passed('G03')
        check(src.git_show(repo,base+':a.txt')==show(c,base,'a.txt')['text'],'blob')
        passed('G07')
        remote = src.git_remote(repo)
        check('origin' in remote and 'fake-secret' not in remote and
              remotes(c)['items']==[{'name':'origin'}],'remote names/redaction')
        passed('G08-names-only')
        for path in (s,c):
            (path/'a.txt').write_text('changed\n')
        source_status=src.git_status(repo)
        candidate_status=status(c)
        check('a.txt' in source_status and not candidate_status['clean'] and
              candidate_status['items']==[dict(index=' ',worktree='M',path='a.txt')],'status')
        passed('G02')
        def delta(text):
            return [l for l in text.splitlines() if l.startswith(('+','-')) and
                    not l.startswith(('+++','---'))]
        check(delta(src.git_diff_unstaged(repo))==delta(patch(c,'unstaged')['patch'])
              ==['-base','+changed'],'unstaged patch')
        passed('G04')
        check(delta(src.git_diff(repo,base))==delta(patch(c,'worktree',base)['patch'])
              ==['-base','+changed'],'worktree patch')
        passed('G06')
        src.git_add(repo,['a.txt'])
        stage(c,branch,base,['a.txt'])
        check(snapshot(s)==snapshot(c),'stage state')
        passed('G09')
        check(delta(src.git_diff_staged(repo))==delta(patch(c,'staged')['patch'])
              ==['-base','+changed'],'staged patch')
        passed('G05')
        src.git_reset(repo)
        unstage(c,branch,base,['a.txt'])
        check(snapshot(s)==snapshot(c),'unstage state')
        passed('G10-explicit-staged-set')
        src.git_add(repo,['a.txt'])
        stage(c,branch,base,['a.txt'])
        src.git_commit(repo,'change')
        result=commit(c,branch,base,['a.txt'],'change')
        sh=git(s,'rev-parse','HEAD')
        ch=result['revision']
        check(snapshot(s)==snapshot(c) and git(s,'show','-s','--format=%P',sh)==base
              and result['parents']==[base],'commit tree/parent')
        passed('G11')
        src.git_create_branch(repo,'other',sh)
        create_branch(c,branch,ch,other,ch)
        check(git(s,'rev-parse','other^{tree}')==git(c,'rev-parse','other^{tree}'),'create branch')
        passed('G12')
        src.git_checkout(repo,'other')
        switch(c,branch,ch,other,ch)
        check(git(s,'symbolic-ref','HEAD')==git(c,'symbolic-ref','HEAD')==other,'switch')
        passed('G13')
        for path in (s,c):
            (path/'b.txt').write_text('branch\n')
        src.git_add(repo,['b.txt'])
        stage(c,other,ch,['b.txt'])
        src.git_commit(repo,'branch')
        ct=commit(c,other,ch,['b.txt'],'branch')['revision']
        st=git(s,'rev-parse','HEAD')
        src.git_checkout(repo,'main')
        switch(c,other,ct,branch,ch)
        src.git_merge(repo,'other')
        merge_ff(c,branch,ch,ct)
        check(snapshot(s)==snapshot(c) and git(s,'rev-parse','HEAD')==st
              and git(c,'rev-parse','HEAD')==ct,'fast forward')
        passed('G14-ff')
        src.git_checkout(repo,'other')
        switch(c,branch,ct,other,ct)
        for path in (s,c):
            (path/'b.txt').write_text('other\n')
        src.git_add(repo,['b.txt']); stage(c,other,ct,['b.txt'])
        src.git_commit(repo,'other')
        ct2=commit(c,other,ct,['b.txt'],'other')['revision']
        st2=git(s,'rev-parse','HEAD')
        src.git_checkout(repo,'main')
        switch(c,other,ct2,branch,ct)
        for path in (s,c):
            (path/'a.txt').write_text('main\n')
        src.git_add(repo,['a.txt']); stage(c,branch,ct,['a.txt'])
        src.git_commit(repo,'main')
        sm=git(s,'rev-parse','HEAD')
        cm=commit(c,branch,ct,['a.txt'],'main')['revision']
        src.git_merge(repo,'other',fast_forward_only=False)
        merged=merge_commit(c,branch,cm,ct2)
        check(snapshot(s)==snapshot(c) and git(s,'show','-s','--format=%P','HEAD').split()==[sm,st2]
              and merged['parents']==[cm,ct2],'divergent merge')
        passed('G14-divergent')
        print(json.dumps(dict(lane='local-source-handlers',checks=checks,
                              distinct_tools=14,scope='trusted fixture, not MCP transport')))
        repo.close()

def projects(path):
    payload=json.loads(Path(path).read_text())
    req=dict(method='list_project_items',owner='fixture',owner_type='org',
             project_number=1,fields=['123'],perPage=10,query='is:issue')
    expected=dict(req,after='next')
    check(next_item_page(req,payload['legacy_page'])==expected,'legacy page')
    check(next_item_page(req,payload['typed_page'])==expected,'typed source page')
    wanted=dict(succeeded=['A'],failed=['B'],unknown=['C'],complete=False)
    check(reconcile_item_batch(['A','B','C'],payload['legacy_batch'])==wanted,'legacy batch')
    check(reconcile_item_batch(['A','B','C'],payload['typed_batch'])==wanted,'typed source batch')
    print('ADF_GITHUB_PROJECT_SOURCE_WIRE_PASS')

if __name__=='__main__':
    if sys.argv[1:] == ['local']:
        local()
    elif len(sys.argv)==3 and sys.argv[1]=='projects':
        projects(sys.argv[2])
    else:
        raise SystemExit('local | projects OUTPUT_JSON')
