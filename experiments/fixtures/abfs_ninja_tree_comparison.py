"""Three pinned source slices; scoped shared behavior, not provider parity."""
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
import urllib.request

ROOT=Path(__file__).resolve().parents[2]
sys.path[:0]=[str(ROOT/'tools'/p) for p in ('verify','analyze')]
from evidence_json import contract_hash
from skill_parity import decide
from tree_delta import compare_trees,encode_manifest
from dependency_paths import count_paths
from depfile import parse_records

ABFS='cf026bcbdb5bf8bb49685c765ce5038da7577398'
NINJA='dd79e994423fd7d3e85057ce42f3be82ed4b7fcf'
GO=shutil.which('go')
ENV=os.environ|{'GO111MODULE':'off','GOTOOLCHAIN':'local','GOPROXY':'off','GOSUMDB':'off','GOWORK':'off','GOFLAGS':'-p=2'}


def fetch(repo,rev,path,blob):
    with urllib.request.urlopen(f'https://raw.githubusercontent.com/google/{repo}/{rev}/{path}',timeout=20) as stream:
        data=stream.read(1024*1024+1)
    if len(data)>1024*1024 or hashlib.sha1(b'blob '+str(len(data)).encode()+b'\0'+data).hexdigest()!=blob:
        raise ValueError('source identity mismatch')
    return data.decode()


def function(source,name):
    start=source.index(name)
    return source[start:source.index('\n}',start)+2]


def run_go(code,request):
    with tempfile.TemporaryDirectory(prefix='adf-source-slice-') as tmp:
        p=Path(tmp)/'main.go'
        p.write_text(code)
        return json.loads(subprocess.check_output([GO,'run',str(p)],input=json.dumps(request).encode(),
                         cwd=tmp,env=ENV,timeout=120))


def compare(key,effect,source_id,code,owner,cases,want,original,actual,grader_path=None):
    contract=dict(source_sha256=contract_hash([source_id,code]),
        candidate_sha256=hashlib.sha256((ROOT/owner).read_bytes()).hexdigest(),
        environment_sha256=contract_hash([platform.platform(),sys.version,subprocess.check_output([GO,'version'],env=ENV,text=True).strip()]),
        grader_sha256=(hashlib.sha256(Path(__file__).read_bytes()).hexdigest() if grader_path is None else contract_hash([hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),hashlib.sha256(grader_path.read_bytes()).hexdigest()])),
        required_effects=[effect],cases=[dict(id=key,task_sha256=contract_hash([cases,want]),trials=1,
          criteria=[dict(id='known-answer',effect=effect,requirement='finite outputs equal independently established answers')])])
    run='https://github.com/tzerokyi-studio/ADF/actions/runs/'+os.environ.get('GITHUB_RUN_ID','local')
    attempt=os.environ.get('GITHUB_RUN_ATTEMPT','local')
    record=dict(schema='adf/skill-parity@1',contract=contract,observations=[])
    for arm,values in [('source',original),('candidate',actual)]:
        marker='ABFS_OBSERVATION '+key+' '+arm
        print(marker,json.dumps(dict(count=len(values),sha256=contract_hash(values),expected=contract_hash(want),match=values==want)))
        record['observations'].append(dict(case=key,trial=1,arm=arm,contract_sha256=contract_hash(contract),
            run_id=run+'/'+attempt+'/'+key+'/'+arm,artifact=run+'#'+marker.replace(' ','-'),
            obligations=[dict(gate='known-answer',verdict='PASS' if values==want else 'FAIL',sources=[run+' '+marker])]))
    print('ABFS_PARITY_RECORD',key,json.dumps(record,separators=(',',':')))
    verdict=decide(record)['verdict']
    print('ABFS_BULK_SOURCE_COMPARISON',key,len(want),verdict)
    if verdict!='PASS':
        raise AssertionError((key,original,actual,want))


def depfiles():
    blob='cdb47ef3d088d08503be20e7234aae463c3289bb'
    src=fetch('ninja-go',NINJA,'parse/depparse.go',blob)
    code='package main\nimport ("errors";"strings";"encoding/json";"os")\n'+src[src.index('type DepsRecord struct'):src.index('// ReadDepFile')]
    code+='''
func main(){
 var inputs []string
 if err:=json.NewDecoder(os.Stdin).Decode(&inputs);err!=nil{panic(err)}
 out:=[][][]any{}
 for _,input:=range inputs {
  records,err:=ParseDeps([]byte(input));if err!=nil{panic(err)}
  rows:=[][]any{}
  for _,r:=range records{deps:=r.Deps;if deps==nil{deps=[]string{}};rows=append(rows,[]any{r.Target,deps})}
  out=append(out,rows)
 }
 if err:=json.NewEncoder(os.Stdout).Encode(out);err!=nil{panic(err)}
}
'''
    cases=['out: a b\n','out: a\\ b c\\:d\n','out: a \\\n b\n',
           'out: x\\\\y\nother: z\n','out:\n','out: a a\n','out: a # note\n',
           'out: a \\\r\n b\n']
    want=[[['out',['a','b']]],[['out',['a b','c:d']]],[['out',['a','b']]],
          [['out',['x\\y']],['other',['z']]],[['out',[]]],[['out',['a','a']]],
          [['out',['a']]],[['out',['a','b']]]]
    actual=[[[n,list(d)] for n,d in parse_records(x.encode())] for x in cases]
    compare('ninja-depfile','ninja.compiler-depfile-records',[NINJA,blob],code,
            'tools/analyze/depfile.py',cases,want,run_go(code,cases),actual)


def paths():
    blob='96ed7a03829b5008213b8f5376bdaf031d7d4df6'
    src=fetch('ninja-go',NINJA,'subcommands/cmd-path.go',blob)
    code='''
package main
import("encoding/json";"os";"fmt")
const maxPathsWithoutForce=10
type Build struct{ links []string }
func(b Build)AllInputs()[][]string{return [][]string{b.links}}
type Node struct{Build Build}
type Targets map[string]*Node
func(t Targets)Get(n string)*Node{return t[n]}
type Graph struct{Targets Targets;Nodes []*Node}
type Logger struct{result int}
func(l *Logger)Printf(f string,a ...any){if f=="%d"{l.result=a[0].(int)}}
type PathCommand struct{count,force bool;excludeNodes map[*Node]struct{};excludesMap map[string]struct{};Log *Logger}
'''
    code+=function(src,'func (c *PathCommand) runAllPaths').replace('graph.','')
    code+='''
type Case struct{Graph map[string][]string;Start,Goal string;Excluded []string}
func main(){
 var cases []Case;if err:=json.NewDecoder(os.Stdin).Decode(&cases);err!=nil{panic(err)}
 out:=[]int{}
 for _,v:=range cases{
  g:=&Graph{Targets:Targets{}}
  for n,links:=range v.Graph{p:=&Node{Build{links}};g.Targets[n]=p;g.Nodes=append(g.Nodes,p)}
  c:=&PathCommand{count:true,excludeNodes:map[*Node]struct{}{},excludesMap:map[string]struct{}{},Log:&Logger{}}
  for _,n:=range v.Excluded{c.excludeNodes[g.Targets.Get(n)]=struct{}{};c.excludesMap[n]=struct{}{}}
  if err:=c.runAllPaths(g,v.Start,v.Goal);err!=nil{panic(err)}
  out=append(out,c.Log.result)
 }
 if err:=json.NewEncoder(os.Stdout).Encode(out);err!=nil{panic(err)}
}
'''
    g={'r':['a','b'],'a':['z','z'],'b':['z'],'z':[]}
    cases=[dict(Graph=g,Start='r',Goal='z',Excluded=e) for e in ([],['a'],['b'],['z'],['r'])]
    cases += [dict(Graph={'a':[],'b':[]},Start='a',Goal='b',Excluded=[]),
              dict(Graph={'a':[]},Start='a',Goal='a',Excluded=[])]
    want=[3,1,2,0,0,0,1]
    actual=[count_paths(c['Graph'],c['Start'],c['Goal'],complete=True,excluded=c['Excluded'])['count'] for c in cases]
    compare('ninja-path-count','ninja.dependency-path-multiplicity',[NINJA,blob],code,
        'tools/analyze/dependency_paths.py',cases,want,run_go(code,cases),actual)


def trees():
    blob='faed3650339858c62f83118809c2f9dacb79666a'
    src=fetch('abfs',ABFS,'filesystem/dirsync/dirdiff.go',blob)
    code='''
package main
import("context";"path";"fmt";"encoding/json";"os";"sort")
type Hash string
type FileMode int
const FileModeDir FileMode=100000
const EmptyDirHash Hash=""
func(m FileMode)IsDir()bool{return m==FileModeDir}
type FileEntry struct{Name string;Hash Hash;Mode FileMode;Size int64}
type diffContext struct{trees map[Hash][]FileEntry;ch chan DiffActionErr;followDirs bool;reads map[Hash]bool}
func(d *diffContext)Go(f func()error)error{return f()}
func(d *diffContext)fetchTree(_ context.Context,h Hash)(map[string]FileEntry,error){
 rows,ok:=d.trees[h];if !ok{return nil,fmt.Errorf("missing tree")}
 d.reads[h]=true
 m:=map[string]FileEntry{};for _,r:=range rows{m[r.Name]=r};return m,nil
}
'''
    code+=src[src.index('type DiffAction struct'):src.index('func DirDiffList')].replace('entities.','')
    for f in ('func (d *diffContext) diff(', 'func (d *diffContext) pumpDirEntries('):
        code+='\n'+function(src,f).replace('entities.','')
    code+='''
type Case struct{Before,After Hash; Trees map[Hash][]FileEntry}
type Answer struct{Paths []string;Reads []string}
func main(){
 var cases []Case;if err:=json.NewDecoder(os.Stdin).Decode(&cases);err!=nil{panic(err)}
 out:=[]Answer{}
 for _,c:=range cases{
  d:=&diffContext{trees:c.Trees,ch:make(chan DiffActionErr,1000),reads:map[Hash]bool{}}
  if c.Before!=c.After{if err:=d.diff(context.Background(),"",c.Before,c.After);err!=nil{panic(err)}}
  close(d.ch);a:=Answer{Paths:[]string{},Reads:[]string{}}
  for row:=range d.ch{a.Paths=append(a.Paths,row.Path)}
  for h:=range d.reads{a.Reads=append(a.Reads,string(h))}
  sort.Strings(a.Paths);sort.Strings(a.Reads);out=append(out,a)
 }
 if err:=json.NewEncoder(os.Stdout).Encode(out);err!=nil{panic(err)}
}
'''
    store={}
    def h(b):return hashlib.sha256(b).hexdigest()
    def manifest(rows):
        raw=encode_manifest(rows);key=h(raw);store[key]=raw;return key
    def file(name,data,mode=0o644):return [name,'file',mode,h(data)]
    def directory(name,key):return [name,'directory',0o755,key]
    same=manifest([file('noise',b'unchanged')])
    a=manifest([file('f',b'a'),file('gone',b'g')])
    b=manifest([file('f',b'b'),file('new',b'n')])
    x=manifest([directory('same',same),directory('edit',a),file('mode',b'm')])
    y=manifest([directory('same',same),directory('edit',b),file('mode',b'm',0o755)])
    z=manifest([directory('same',same),directory('edit',a),file('mode',b'm',0o755)])
    source_trees={k:[dict(Name=n,Hash=d,Mode=100000 if kind=='directory' else mode,Size=0)
                     for n,kind,mode,d in json.loads(raw)] for k,raw in store.items()}
    pairs=[(x,x),(x,y),(y,x),(x,z)]
    cases=[dict(Before=l,After=r,Trees=source_trees) for l,r in pairs]
    want=[dict(Paths=[],Reads=[]),
          dict(Paths=['edit/f','edit/gone','edit/new','mode'],Reads=sorted([x,y,a,b])),
          dict(Paths=['edit/f','edit/gone','edit/new','mode'],Reads=sorted([x,y,a,b])),
          dict(Paths=['mode'],Reads=sorted([x,z]))]
    actual=[]
    for l,r in pairs:
        reads=[]
        def read(k):reads.append(k);return store[k]
        delta=compare_trees(l,r,read)
        actual.append(dict(Paths=delta['changed_paths'],Reads=sorted(reads)))
    compare('tree-pruning','abfs.unchanged-subtree-pruning',[ABFS,blob],code,
        'tools/verify/tree_delta.py',cases,want,run_go(code,cases),actual)


if __name__=='__main__':
    if GO is None:
        raise RuntimeError('existing Go compiler unavailable')
    depfiles()
    paths()
    trees()
