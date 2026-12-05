"""Pinned dirty directory frontier with stub node state/lock observations."""
from pathlib import Path
from abfs_ninja_tree_comparison import ABFS,fetch,function,run_go,compare
from batch_plan import dirty_directory_frontier


def main():
    blob='bb93042912e114a6636d27690b6a55d07f3b2af8'
    src=fetch('abfs',ABFS,'casfuse/fs/fscas/snapshot_dir.go',blob)
    code='''
package main
import("encoding/json";"os";"errors";"sort";"strings")
var ErrTryAgain=errors.New("busy")
type Mode int
func(m Mode)IsDir()bool{return true}
type Entry interface{Mode()Mode}
type Node interface{Entry;IsExcluded()bool;IsDirty()bool}
type dir struct{name string;dirty,excluded,inspectable bool;children map[string]Entry}
func(d *dir)Mode()Mode{return 0}
func(d *dir)IsExcluded()bool{return d.excluded}
func(d *dir)IsDirty()bool{return d.dirty}
func(d *dir)TryLock()bool{return d.inspectable}
func(d *dir)Unlock(){}
func(d *dir)InternalEntriesLocked()*map[string]Entry{return &d.children}
'''
    code+=src[src.index('type dirListItem struct'):src.index('func (d *dir) dirtyChildrenDirsLocked()')]
    for n in ('func (d *dir) DirtyChildrenDirs','func (d *dir) DirtyLeafs'):
        code+=function(src,n).replace('casfuse.ErrTryAgain','ErrTryAgain')+'\n'
    code+='''
type Row struct{Path string;Dirty,Excluded,Inspectable bool}
func main(){
 var cases [][]Row;if err:=json.NewDecoder(os.Stdin).Decode(&cases);err!=nil{panic(err)}
 out:=[][]string{}
 for _,rows:=range cases{
  nodes:=map[string]*dir{}
  for _,r:=range rows{nodes[r.Path]=&dir{r.Path,r.Dirty,r.Excluded,r.Inspectable,map[string]Entry{}}}
  for p,d:=range nodes{if p!=""{i:=strings.LastIndex(p,"/");parent:="";if i>=0{parent=p[:i]};nodes[parent].children[p]=d}}
  stack:=newDirStack()
  if nodes[""].dirty{if err:=nodes[""].DirtyLeafs(stack);err!=nil{panic(err)}}
  result:=[]string{}
  for !stack.empty(){result=append(result,stack.pop().name)}
  sort.Strings(result);out=append(out,result)
 }
 if err:=json.NewEncoder(os.Stdout).Encode(out);err!=nil{panic(err)}
}
'''
    r=lambda p,d=True,e=False,i=True:(p,d,e,i)
    specs=[([r('')],['']),([r('',False)],[]),
           ([r(''),r('a'),r('a/b')],['a/b']),
           ([r(''),r('a'),r('b')],['a','b']),
           ([r(''),r('a',False),r('b',True,True)],['']),
           ([r(''),r('a',True,False,False),r('a/b'),r('b')],['b']),
           ([r('',True,False,False),r('a')],[]),
           ([r(''),r('a'),r('a/b',False),r('b',True,True),r('b/c')],['a'])]
    cases=[[dict(Path=p,Dirty=d,Excluded=e,Inspectable=i) for p,d,e,i in rows] for rows,_ in specs]
    want=[w for _,w in specs]
    actual=[dirty_directory_frontier(rows,complete=True)['ready'] for rows,_ in specs]
    compare('dirty-directory-frontier','abfs.dirty-directory-recompute-frontier',[ABFS,blob],code,
            'tools/analyze/batch_plan.py',cases,want,run_go(code,cases),actual,grader_path=Path(__file__))


if __name__=='__main__':
    main()
