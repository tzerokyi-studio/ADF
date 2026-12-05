"""Pinned directory prefetch selection; native walk, stub metadata and sink."""
from pathlib import Path
import sys
from abfs_ninja_tree_comparison import ABFS, fetch, function, run_go, compare, ROOT
sys.path.insert(0,str(ROOT/'tools/transform'))
from file_dependency import prefetch_candidates


def main():
    blob='98abe043cf7c22ba48e3e991fa86c3da2986cad8'
    src=fetch('abfs',ABFS,'binding/prefetch.go',blob)
    code='''
package main
import("encoding/json";"os";"path/filepath";"io/fs")
type Hash string
func(h Hash)IsZero()bool{return h==""}
type Row struct{Path,Kind string;Excluded,Dirty bool;Identity Hash}
type Metadata struct{root string;rows map[string]Row}
func(m Metadata)row(p string)Row{rel,_:=filepath.Rel(m.root,p);return m.rows[rel]}
func(m Metadata)Excluded(p string)(bool,error){return m.row(p).Excluded,nil}
func(m Metadata)Dirty(p string)(bool,error){return m.row(p).Dirty,nil}
func(m Metadata)Hash(p string)(Hash,error){return m.row(p).Identity,nil}
var bindcas Metadata
type Client struct{objects []Hash}
func(c *Client)Prefetch(blobs []Hash,_ any,_ float64)error{
 seen:=map[Hash]bool{}
 for _,h:=range blobs{if !seen[h]{c.objects=append(c.objects,h);seen[h]=true}}
 return nil
}
'''
    code+=function(src,'func prefetchDir').replace('entities.Hash','Hash').replace('client.Client','Client')
    code+='''
func main(){
 var cases [][]Row;if err:=json.NewDecoder(os.Stdin).Decode(&cases);err!=nil{panic(err)}
 out:=[][]Hash{}
 for _,rows:=range cases{
  root,err:=os.MkdirTemp("","prefetch-");if err!=nil{panic(err)}
  bindcas=Metadata{root,map[string]Row{}}
  for _,r:=range rows{
   bindcas.rows[r.Path]=r;p:=filepath.Join(root,r.Path)
   if r.Kind=="directory"{err=os.MkdirAll(p,0700)}else if r.Kind=="symlink"{err=os.Symlink("missing",p)}else{err=os.WriteFile(p,[]byte("fixture"),0600)}
   if err!=nil{panic(err)}
  }
  c:=&Client{objects:[]Hash{}}
  if err=prefetchDir(root,c,0.3);err!=nil{panic(err)}
  out=append(out,c.objects);if err=os.RemoveAll(root);err!=nil{panic(err)}
 }
 if err:=json.NewEncoder(os.Stdout).Encode(out);err!=nil{panic(err)}
}
'''
    d=lambda p,e=False:(p,'directory',e,None,None)
    f=lambda p,h,dirty=False:(p,'file',None,dirty,h)
    specs=[([],[]),([f('a','x')],['x']),
           ([f('a','x',True),f('b','y')],['y']),
           ([d('a',True),f('a/f','x'),f('b','y')],['y']),
           ([d('a'),d('a/b',True),f('a/b/f','x'),f('a/c','y')],['y']),
           ([f('a','x'),f('b','x'),f('c','y')],['x','y']),
           ([d('a'),('a/l','symlink',None,False,'link'),f('b','b')],['link','b'])]
    cases=[[dict(Path=p,Kind=k,Excluded=e,Dirty=d,Identity=h or '') for p,k,e,d,h in rows] for rows,_ in specs]
    want=[w for _,w in specs]
    actual=[prefetch_candidates(rows,complete=True)['objects'] for rows,_ in specs]
    compare('prefetch-selection','abfs.clean-subtree-prefetch-selection',[ABFS,blob],code,
            'tools/transform/file_dependency.py',cases,want,run_go(code,cases),actual,grader_path=Path(__file__))


if __name__=='__main__':
    main()
