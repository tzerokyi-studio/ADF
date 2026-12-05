"""Priority inheritance paired source trial; separate native Git cut proof."""
from pathlib import Path
from tempfile import TemporaryDirectory
import subprocess
from abfs_ninja_tree_comparison import ABFS,fetch,function,run_go,compare
from dependency_paths import inherited_priorities,closure_cut


def priority():
    blob='a7ebe2e8a451b337f196b2dad65d24c399ea1257'
    src=fetch('abfs',ABFS,'shared/dagsync/dagsync.go',blob)
    code='''
package main
import("encoding/json";"os")
type RequestPriority float64
type QueuePriority struct{priority RequestPriority}
type node struct{priority QueuePriority;queuedRef int;deps map[*node]int}
type PriorityQueue struct{}
func(q *PriorityQueue)Update(n *node,p RequestPriority){}
type DAGSync struct{queue *PriorityQueue}
'''+function(src,'func (d *DAGSync) setPriorities')+'''
type Request struct{Name string;Priority int}
type Case struct{Graph map[string][]string;Requests []Request}
func main(){
 var cases []Case;if err:=json.NewDecoder(os.Stdin).Decode(&cases);err!=nil{panic(err)}
 out:=[]map[string]int{}
 for _,c:=range cases{
  ns:=map[string]*node{}
  for n:=range c.Graph{ns[n]=&node{queuedRef:-1,deps:map[*node]int{}}}
  for n,links:=range c.Graph{for _,m:=range links{ns[n].deps[ns[m]]++}}
  d:=&DAGSync{queue:&PriorityQueue{}}
  for _,r:=range c.Requests{d.setPriorities(ns[r.Name],RequestPriority(r.Priority))}
  result:=map[string]int{}
  for n,v:=range ns{result[n]=int(v.priority.priority)}
  out=append(out,result)
 }
 if err:=json.NewEncoder(os.Stdout).Encode(out);err!=nil{panic(err)}
}
'''
    graph={'r':['a','b'],'a':['leaf','leaf'],'b':['leaf'],'leaf':[],'other':[]}
    specs=[([],dict(r=0,a=0,b=0,leaf=0,other=0)),
           ([('r',4)],dict(r=4,a=4,b=4,leaf=4,other=0)),
           ([('a',7),('r',4)],dict(r=4,a=7,b=4,leaf=7,other=0)),
           ([('r',4),('a',7)],dict(r=4,a=7,b=4,leaf=7,other=0)),
           ([('r',9),('r',2)],dict(r=9,a=9,b=9,leaf=9,other=0)),
           ([('leaf',8),('other',3)],dict(r=0,a=0,b=0,leaf=8,other=3))]
    cases=[dict(Graph=graph,Requests=[dict(Name=n,Priority=p) for n,p in req]) for req,_ in specs]
    want=[w for _,w in specs]
    actual=[]
    for req,_ in specs:
        merged={}
        for n,p in req:merged[n]=max(merged.get(n,0),p)
        actual.append(inherited_priorities(graph,merged,complete=True)['priorities'])
    compare('dependency-priority','abfs.inherited-dependency-priority',[ABFS,blob],code,
            'tools/analyze/dependency_paths.py',cases,want,run_go(code,cases),actual,grader_path=Path(__file__))


def git_cut():
    with TemporaryDirectory() as tmp:
        root=Path(tmp)
        def git(*args):
            return subprocess.check_output(['git','-C',str(root),*args],text=True).strip()
        git('init','-q')
        commits=[]
        for i in range(3):
            (root/'f').write_text(str(i))
            git('add','f')
            git('-c','user.name=fixture','-c','user.email=fixture@example.invalid','commit','-qm',str(i))
            commits.append(git('rev-parse','HEAD'))
        graph={}
        for line in git('rev-list','--parents','HEAD').splitlines():
            node,*links=line.split();graph[node]=links
        for cuts in ([],[commits[0]],[commits[1]],[commits[2]]):
            actual=closure_cut(graph,[commits[2]],cuts,complete=True)['required']
            expected=git('rev-list','HEAD',*('^'+k for k in cuts)).splitlines()
            assert set(actual)==set(expected)
            index={k:i for i,k in enumerate(actual)}
            assert all(index[p]<index[k] for k in actual for p in graph[k] if p in index)
    print('ABFS_NATIVE_GIT_ANCESTRY_CUT 4 PASS')


if __name__=='__main__':
    priority()
    git_cut()
