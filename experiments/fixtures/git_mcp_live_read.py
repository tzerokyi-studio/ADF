#!/usr/bin/env python3
"""Read-only actual GitHub provider observations for this exact PR/head/run."""
import base64
import hashlib
import json
import os
from pathlib import Path
import re
import urllib.request

def main():
    repo=os.environ['GITHUB_REPOSITORY']
    if repo.lower()!='tzerokyi-studio/adf':
        raise ValueError('unexpected repository')
    event=json.loads(Path(os.environ['GITHUB_EVENT_PATH']).read_text())
    pr=event['pull_request']
    head=pr['head']['sha']
    number=pr['number']
    if number!=81 or not re.fullmatch('[0-9a-f]{40}',head):
        raise ValueError('unexpected scoped PR/head')
    token=os.environ['GH_TOKEN']
    def get(path):
        request=urllib.request.Request('https://api.github.com/repos/'+repo+path,
            headers={'Authorization':'Bearer '+token,'Accept':'application/vnd.github+json',
                     'User-Agent':'ADF-Git-MCP-read-proof'})
        with urllib.request.urlopen(request,timeout=15) as response:
            return json.load(response)
    current=get('/pulls/'+str(number))
    if current['head']['sha']!=head:
        raise ValueError('PR moved; stale proof')
    commit=get('/git/commits/'+head)
    file=get('/contents/ADF.md?ref='+head)
    if commit['sha']!=head or file['type']!='file' or file['encoding']!='base64':
        raise ValueError('pinned commit/file mismatch')
    data=base64.b64decode(file['content'])
    blob=hashlib.sha1(b'blob '+str(len(data)).encode()+b'\0'+data).hexdigest()
    if blob!=file['sha']:
        raise ValueError('file bytes do not match reported blob')
    ref=get('/git/ref/heads/feat/git-mcp-atoms')
    if ref['object']['sha']!=head:
        raise ValueError('branch moved')
    run=get('/actions/runs/'+os.environ['GITHUB_RUN_ID'])
    if run['id']!=int(os.environ['GITHUB_RUN_ID']) or run['head_sha'] not in (head,os.environ['GITHUB_SHA']):
        raise ValueError('run identity mismatch')
    print(json.dumps(dict(lane='live-github-read',head=head,blob=blob,pr=number,run=run['id'],
                          run_status=run['status'],verdict='PASS',
                          scope='PR, commit, file bytes, ref, run identity only')))
if __name__=='__main__':
    main()
