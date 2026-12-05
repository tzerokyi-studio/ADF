"""Native directory deletion readback boundary; no output replay engine."""
from pathlib import Path
import tempfile
from abfs_ninja_tree_comparison import ABFS, fetch, function, run_go
from git_delta import observe_typed_snapshots


def main():
    blob='6991077a200c5d08e591fd37a0d53e19befcd76f'
    src=fetch('abfs',ABFS,'filesystem/dirsync/dirsync.go',blob)
    code='''
package main
import("context";"encoding/json";"os";"path/filepath";"sort";"runtime")
type FileMode bool
func(m FileMode)IsDir()bool{return bool(m)}
type Hash bool
func(h Hash)IsZero()bool{return !bool(h)}
type DiffAction struct{Path string;ModeA FileMode;HashB Hash}
type CASStore interface{}
type Group struct{}
func(*Group)SetLimit(int){}
func(*Group)Go(func()error){panic("non-directory effect outside fixture")}
func(*Group)Wait()error{return nil}
type ErrGroup struct{}
func(ErrGroup)WithContext(c context.Context)(*Group,context.Context){return &Group{},c}
var errgroup ErrGroup
func syncItem(context.Context,CASStore,string,DiffAction)error{panic("outside fixture")}
'''
    code+=function(src,'func DirSyncDiff').replace('entities.','')
    code+='''
type Request struct{Root string;Paths []string}
func main(){
 var req Request
 if err:=json.NewDecoder(os.Stdin).Decode(&req);err!=nil{panic(err)}
 rows:=[]DiffAction{}
 for _,p:=range req.Paths{rows=append(rows,DiffAction{p,true,false})}
 err:=DirSyncDiff(context.Background(),nil,req.Root,rows)
 if err:=json.NewEncoder(os.Stdout).Encode(err==nil);err!=nil{panic(err)}
}
'''
    with tempfile.TemporaryDirectory() as tmp:
        root=Path(tmp)
        target=root/'expected';target.mkdir()
        actual=root/'actual';actual.mkdir()
        (actual/'parent'/'child').mkdir(parents=True)
        assert run_go(code,dict(Root=str(actual),Paths=['parent','parent/child'])) is True
        assert list(actual.iterdir())==[]
        (actual/'parent').mkdir()
        (actual/'parent'/'retained').write_bytes(b'not authorized to delete')
        assert run_go(code,dict(Root=str(actual),Paths=['parent'])) is True
        observed=observe_typed_snapshots(target,actual)
        assert set(observed['changed_paths'])=={'parent','parent/retained'},observed
    print('ABFS_DIRECTORY_DELETE_READBACK PASS')


if __name__=='__main__':
    main()
