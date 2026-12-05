"""Scoped source comparison of ordered followed-link provenance."""
from pathlib import Path
import tempfile
from abfs_ninja_tree_comparison import ABFS, fetch, function, run_go, compare
import sys
sys.path.insert(0,str(Path(__file__).resolve().parents[2]/'tools/transform'))
from file_dependency import resolve_file_links


def main():
    blob='a931f5f14ab0df981d0e2f5c4b5168be6a42f7b4'
    src=fetch('abfs',ABFS,'ninjago/remote.go',blob)
    code='package main\nimport("encoding/json";"os";"fmt";"path/filepath";"strings")\n'
    code+=function(src,'func evalSymlinks')
    code+='''
type Request struct{Root string;Paths []string}
type Answer struct{Final string;Links []string;Error bool}
func main(){
 var r Request;if err:=json.NewDecoder(os.Stdin).Decode(&r);err!=nil{panic(err)}
 out:=[]Answer{}
 for _,p:=range r.Paths{
  final,links,err:=evalSymlinks(r.Root,filepath.Join(r.Root,p))
  if links==nil{links=[]string{}}
  if err!=nil{out=append(out,Answer{"",[]string{},true})}else{out=append(out,Answer{final,links,false})}
 }
 if err:=json.NewEncoder(os.Stdout).Encode(out);err!=nil{panic(err)}
}
'''
    with tempfile.TemporaryDirectory() as tmp:
        root=Path(tmp).resolve()
        (root/'a').write_bytes(b'a')
        (root/'d').mkdir()
        (root/'d'/'file').write_bytes(b'd')
        for name,target in [('alias','a'),('chain','alias'),('dir','d'),
                            ('d/up','../a'),('broken','missing'),('loop','loop')]:
            (root/name).symlink_to(target)
        paths=['a','alias','chain','dir/file','dir/up','broken','loop']
        want=[dict(Final=f,Links=l,Error=e) for f,l,e in [
          ('a',[],False),('a',['alias'],False),('a',['chain','alias'],False),
          ('d/file',['dir'],False),('a',['dir','d/up'],False),
          ('',[],True),('',[],True)]]
        source=run_go(code,dict(Root=str(root),Paths=paths))
        actual=[]
        for path in paths:
            try:
                final,links=resolve_file_links(root,path)
            except OSError:
                actual.append(dict(Final='',Links=[],Error=True))
            else:
                actual.append(dict(Final=final,Links=[p.decode() for p,t in links],Error=False))
        assert source==want,(source,want)
        assert actual==want,(actual,want)
        compare('followed-link-provenance','abfs.followed-link-provenance',[ABFS,blob],code,
                'tools/transform/file_dependency.py',paths,want,source,actual)
        print('ABFS_FOLLOWED_LINK_PROVENANCE',len(paths),'PASS')


if __name__=='__main__':
    main()
