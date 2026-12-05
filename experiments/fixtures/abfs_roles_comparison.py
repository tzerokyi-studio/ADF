"""Pinned ABFS single-entry role classification, not full postprocessing."""
import hashlib
import itertools
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import tempfile

from abfs_source_comparison import fetch, function, REV, SOURCES
from evidence_json import contract_hash
from skill_parity import decide
from file_effects import classify_build_access

ROOT=Path(__file__).resolve().parents[2]
HEADER=r'''
package main
import ("encoding/json"; "os")
type FileMode int
const FileModeDir FileMode = 1
type PatchEntry struct { Path string; Mode FileMode; State PatchEntryState }
'''
HARNESS=r'''
type Case struct { Direction string; Directory, Modified, Declared, Dependency, OrderOnly, Response, Depfile, AutoSnapshot bool }
func set(v bool) map[string]struct{} { m:=map[string]struct{}{}; if v {m["x"]=struct{}{}};return m }
func val(v bool) string {if v {return "x"};return ""}
func main(){
    var cases []Case
    if err:=json.NewDecoder(os.Stdin).Decode(&cases);err!=nil{panic(err)}
    result:=[]int{}
    for _,c:=range cases{
        p:=PatchEntry{Path:"x"}
        if c.Directory{p.Mode=FileModeDir}
        if c.AutoSnapshot{p.State=PatchEntryInfoAutoSnapshot}
        if c.Direction=="read"{
            rsp:=val(c.Response)
            processReadPatch(&p,set(c.Declared),set(c.OrderOnly),&rsp,set(c.Dependency),set(c.Modified))
        }else{
            dep:=val(c.Depfile)
            processWritePatch(&p,set(c.Declared),&dep)
        }
        result=append(result,int(p.State))
    }
    if err:=json.NewEncoder(os.Stdout).Encode(result);err!=nil{panic(err)}
}
'''
LABELS={1:'dir-modified',2:'dir',3:'input',4:'dep',5:'rsp',7:'hidden',
        10:'target',11:'depfile',12:'extra-write',20:'order-only',22:'auto-snapshot'}
READ=('directory','modified','declared','dependency','order_only','response','auto_snapshot')
WRITE=('directory','declared','depfile','auto_snapshot')
WIRE={'direction':'Direction','directory':'Directory','modified':'Modified','declared':'Declared',
      'dependency':'Dependency','order_only':'OrderOnly','response':'Response','depfile':'Depfile',
      'auto_snapshot':'AutoSnapshot'}


def expected(direction,f):
    if f.get('auto_snapshot'):
        return 'auto-snapshot'
    if direction=='read':
        table=[(f['directory'] and f['modified'],'dir-modified'),(f['directory'],'dir'),
               (f['declared'] and f['response'],'rsp'),(f['declared'],'input'),
               (f['dependency'],'dep'),(f['order_only'],'order-only'),(True,'hidden')]
    else:
        table=[(f['directory'],'dir'),(f['declared'] and f['depfile'],'depfile'),
               (f['declared'],'target'),(True,'extra-write')]
    return next(label for flag,label in table if flag)


def main():
    ep,patch=(fetch(p) for p in ('binding/evalprocess.go','shared/entities/patch.go'))
    states=patch[patch.index('type PatchEntryState int'):patch.index('// Const patch entry names')]
    code=HEADER+states+'\n'+function(patch,'func (s PatchEntryState) IsStateSetByTap')+'\n'
    code+=function(patch,'func (p *PatchEntry) SetState')+'\n'
    code+=function(ep,'func processReadPatch')+'\n'+function(ep,'func processWritePatch')+'\n'+HARNESS
    cases=[dict(direction=d,**dict(zip(keys,bits))) for d,keys in [('read',READ),('write',WRITE)]
           for bits in itertools.product((False,True),repeat=len(keys))]
    wire=[{WIRE[k]:v for k,v in c.items()} for c in cases]
    want=[expected(c['direction'],c) for c in cases]
    got=[classify_build_access(**c) for c in cases]
    go=shutil.which('go')
    if not go:
        raise RuntimeError('Go unavailable')
    env=os.environ|{'GO111MODULE':'off','GOTOOLCHAIN':'local','GOPROXY':'off','GOSUMDB':'off','GOWORK':'off','GOFLAGS':'-p=2'}
    with tempfile.TemporaryDirectory(prefix='adf-abfs-roles-') as tmp:
        p=Path(tmp)/'main.go'
        p.write_text(code)
        raw=subprocess.check_output([go,'run',str(p)],input=json.dumps(wire).encode(),cwd=tmp,env=env,timeout=120)
    original=[LABELS[n] for n in json.loads(raw)]
    key='build-access-roles'
    effect='abfs.typed-build-access-roles'
    contract=dict(source_sha256=contract_hash([REV,SOURCES,code]),
        candidate_sha256=hashlib.sha256((ROOT/'tools/analyze/file_effects.py').read_bytes()).hexdigest(),
        environment_sha256=contract_hash([platform.platform(),sys.version,subprocess.check_output([go,'version'],env=env,text=True).strip()]),
        grader_sha256=hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
        required_effects=[effect],cases=[dict(id=key,task_sha256=contract_hash([cases,want]),trials=1,
          criteria=[dict(id='known-answer',effect=effect,requirement='all finite role outputs equal known answers')])])
    run='https://github.com/tzerokyi-studio/ADF/actions/runs/'+os.environ.get('GITHUB_RUN_ID','local')
    attempt=os.environ.get('GITHUB_RUN_ATTEMPT','local')
    record=dict(schema='adf/skill-parity@1',contract=contract,observations=[])
    for arm,values in [('source',original),('candidate',got)]:
        marker='ABFS_OBSERVATION '+key+' '+arm
        print(marker,json.dumps(dict(count=len(values),sha256=contract_hash(values),expected=contract_hash(want),match=values==want)))
        record['observations'].append(dict(case=key,trial=1,arm=arm,contract_sha256=contract_hash(contract),
            run_id=run+'/'+attempt+'/'+key+'/'+arm,artifact=run+'#'+marker.replace(' ','-'),
            obligations=[dict(gate='known-answer',verdict='PASS' if values==want else 'FAIL',sources=[run+' '+marker])]))
    print('ABFS_PARITY_RECORD',key,json.dumps(record,separators=(',',':')))
    verdict=decide(record)['verdict']
    print('ABFS_ROLE_SOURCE_COMPARISON',len(want),verdict)
    if verdict!='PASS':
        raise AssertionError([(c,a,b,w) for c,a,b,w in zip(cases,original,got,want) if a!=w or b!=w][:8])


if __name__=='__main__':
    main()
