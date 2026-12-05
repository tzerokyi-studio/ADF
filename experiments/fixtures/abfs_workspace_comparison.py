"""Workspace identity and resource-lifetime composition trials, not a sync engine."""
import copy
import json
from pathlib import Path
import subprocess
import tempfile

from abfs_ninja_tree_comparison import ABFS, fetch, function, run_go
from keyed_rows import compare_keyed_rows
from resource_window import assess


def snapshot_rows(s):
    return [('root', s['Root'], None, None, None, None, None, None),
            *[('repo:'+str(i), *(r[k] for k in (
                'WorkDir','GitDir','ObjectsDir','WorkDirHash','PacksHash',
                'GitDirHash','IndexHash'))) for i,r in enumerate(s['GitRepos'])],
            *[('conflict:'+str(i), p, None, None, None, None, None, None)
              for i,p in enumerate(s['Conflicts'])]]


def equal_rows(a,b):
    d=compare_keyed_rows(snapshot_rows(a),snapshot_rows(b))
    return not (d['missing'] or d['unexpected'] or d['changed'])


def workspace_identity():
    blob='acad38b9f65a4429c7d2ab7e06d013842bd8bb01'
    src=fetch('abfs',ABFS,'binding/ws.go',blob)
    code='package main\nimport("encoding/json";"os";"slices")\ntype Hash string\n'
    code+=src[src.index('type GitRepoSnapshot struct'):src.index('type MountDaemon interface')].replace('entities.Hash','Hash')
    code+='''
func main(){
 var cases [][2]Snapshot
 if err:=json.NewDecoder(os.Stdin).Decode(&cases);err!=nil{panic(err)}
 out:=[]bool{}
 for _,c:=range cases{out=append(out,c[0].Equals(c[1]))}
 if err:=json.NewEncoder(os.Stdout).Encode(out);err!=nil{panic(err)}
}
'''
    repo=dict(WorkDir='app',GitDir='{workdir}/.git',ObjectsDir='{workdir}/.git/objects',
              WorkDirHash='work',PacksHash='pack',GitDirHash='git',IndexHash='index')
    a=dict(Root='root',GitRepos=[repo,dict(repo,WorkDir='lib')],Conflicts=['a','b'])
    variants=[copy.deepcopy(a)]
    for k in repo:
        v=copy.deepcopy(a);v['GitRepos'][0][k]+='-changed';variants.append(v)
    variants += [dict(a,Root='other'),dict(a,GitRepos=a['GitRepos'][:1]),
                 dict(a,GitRepos=a['GitRepos'][::-1]),
                 dict(a,Conflicts=['b','a']),dict(a,Conflicts=['a']),
                 dict(a,Conflicts=['a','c'])]
    cases=[[a,v] for v in variants]
    want=[True]+[False]*(len(cases)-1)
    assert run_go(code,cases)==want
    assert [equal_rows(x,y) for x,y in cases]==want
    print('ABFS_WORKSPACE_EQUALITY',len(cases),'PASS')
    assert a['Root']==variants[7]['Root'] and not equal_rows(a,variants[7])


def native_index_and_ref():
    with tempfile.TemporaryDirectory() as tmp:
        p=Path(tmp)
        def git(*args):
            return subprocess.check_output(['git','-C',str(p),*args],stderr=subprocess.PIPE)
        git('init','-q')
        git('config','user.name','Fixture')
        git('config','user.email','fixture@example.invalid')
        (p/'file').write_text('base')
        git('add','file');git('commit','-qm','base')
        old=git('rev-parse','HEAD').decode().strip()
        (p/'file').write_text('edited')
        def observe():
            return [('workspace',(p/'file').read_bytes()),('index',git('ls-files','--stage','-z')),
                    ('head',git('rev-parse','HEAD'))]
        before=observe()
        git('add','file')
        after=observe()
        assert compare_keyed_rows(before,after)['changed']==['index']
        git('commit','-qm','edited')
        new=git('rev-parse','HEAD').decode().strip()
        git('update-ref','refs/heads/fixture',old)
        assert git('rev-parse','refs/heads/fixture').decode().strip()==old
        git('update-ref','refs/heads/fixture',new,old)
        refused=subprocess.run(['git','-C',str(p),'update-ref','refs/heads/fixture',old,old],
                               capture_output=True)
        assert refused.returncode!=0
        assert git('rev-parse','refs/heads/fixture').decode().strip()==new
    print('ABFS_NATIVE_INDEX_REF_READBACK PASS')


def resource_lifetime():
    blob='cd3cede752352fead1b5b98ca8f0e672e4dabae4'
    src=fetch('abfs',ABFS,'shared/remote/limited.go',blob)
    code='''
package main
import("context";"sync";"encoding/json";"os")
type token struct{}
type LimitedRemoteProvider struct{mu sync.Mutex;sem chan token}
type concurrencyLimitedFuncWithReturn[T any] func(ctx context.Context)(T,error)
'''
    for name in ('func withConcurrencyLimitWithReturn','func (r *LimitedRemoteProvider) SetLimit','func (r *LimitedRemoteProvider) getSem'):
        code+=function(src,name)+'\n'
    code+='''
func main(){
 r:=&LimitedRemoteProvider{sem:make(chan token,1)}
 old:=r.getSem();old<-token{}
 r.SetLimit(2);fresh:=r.getSem();fresh<-token{}
 out:=[]int{}
 _,err:=withConcurrencyLimitWithReturn(context.Background(),fresh,func(ctx context.Context)(string,error){
  out=append(out,len(old)+len(fresh));return "stream",nil
 });if err!=nil{panic(err)}
 out=append(out,len(old)+len(fresh))
 <-old;<-fresh
 // A returned stream may still be open after its method token is released.
 stream,err:=withConcurrencyLimitWithReturn(context.Background(),fresh,func(ctx context.Context)(string,error){return "open",nil})
 if err!=nil||stream!="open"{panic("stream")}
 out=append(out,len(fresh))
 if err:=json.NewEncoder(os.Stdout).Encode(out);err!=nil{panic(err)}
}
'''
    assert run_go(code,None)==[3,2,0]
    rows=[('old',0,4,1),('new1',2,5,1),('new2',2,3,1)]
    assert assess(rows,window=(2,5),capacity=2,complete=True)['overloads']==[(2,3,3)]
    assert assess(rows[:2],window=(2,5),capacity=2,complete=False)['verdict']=='UNKNOWN'
    method=[('a',0,1,1),('b',1,2,1)]
    stream=[('a',0,3,1),('b',1,4,1)]
    assert assess(method,window=(0,4),capacity=1,complete=True)['verdict']=='PASS'
    assert assess(stream,window=(0,4),capacity=1,complete=True)['overloads']==[(1,3,2)]
    print('ABFS_RESOURCE_EPOCH_AND_STREAM_BOUNDARY PASS')


if __name__=='__main__':
    workspace_identity()
    native_index_and_ref()
    resource_lifetime()
