"""Finite Git pack batch decision and same-size corruption counterexample."""
from pathlib import Path
import hashlib
import tempfile
import subprocess
from abfs_ninja_tree_comparison import ABFS, fetch, function, run_go, compare
from batch_plan import pending_batch_trigger


def main():
    blob='4666468266e4da1471d8cea1f2f1651841e256da'
    src=fetch('abfs',ABFS,'gitpusher/pack.go',blob)
    constants='\n'.join(l.strip() for l in src.splitlines() if l.strip().startswith(('minObjectsToPush =','maxDelayToPush ')))
    code='''
package main
import("encoding/json";"os";"time")
type PackFiles struct{LastUpdateTime time.Time}
type PackPusher struct{packs *PackFiles}
var now time.Time
const (
'''+constants+'''
)
'''+function(src,'func (p *PackPusher) shouldPack').replace('time.Since(p.packs.LastUpdateTime)','now.Sub(p.packs.LastUpdateTime)')+'''
type Case struct{Count,Age int}
func main(){
 var cases []Case;if err:=json.NewDecoder(os.Stdin).Decode(&cases);err!=nil{panic(err)}
 out:=[]bool{};now=time.Unix(2000000,0)
 for _,c:=range cases{
  p:=PackPusher{&PackFiles{now.Add(-time.Duration(c.Age)*time.Second)}}
  out=append(out,p.shouldPack(c.Count))
 }
 if err:=json.NewEncoder(os.Stdout).Encode(out);err!=nil{panic(err)}
}
'''
    specs=[(0,0,False),(0,604801,False),(1,604799,False),(1,604800,False),
           (1,604801,True),(99,0,False),(100,0,False),(101,0,True),
           (100,604801,True),(101,604800,True)]
    cases=[dict(Count=n,Age=a) for n,a,_ in specs]
    want=[w for *_,w in specs]
    actual=[pending_batch_trigger(n,a,count_above=100,age_above=604800,complete=True)=='DUE' for n,a,_ in specs]
    compare('pending-pack-batch','abfs.pending-count-age-batch-trigger',[ABFS,blob],code,
            'tools/analyze/batch_plan.py',cases,want,run_go(code,cases),actual,grader_path=Path(__file__))
    with tempfile.TemporaryDirectory() as tmp:
        root=Path(tmp)
        def git(*args,**kw):
            return subprocess.run(['git','-C',str(root),*args],check=True,capture_output=True,**kw).stdout
        git('init','-q')
        git('-c','user.name=fixture','-c','user.email=fixture@example.invalid','commit','--allow-empty','-qm','fixture')
        git('repack','-ad')
        pack=next((root/'.git/objects/pack').glob('*.pack'))
        idx=pack.with_suffix('.idx')
        git('verify-pack',str(idx))
        data=pack.read_bytes()
        corrupt=bytearray(data);corrupt[-1]^=1
        pack.chmod(0o600)
        pack.write_bytes(corrupt)
        assert pack.stat().st_size==len(data)
        assert hashlib.sha256(data).digest()!=hashlib.sha256(corrupt).digest()
        assert subprocess.run(['git','-C',str(root),'verify-pack',str(idx)],capture_output=True).returncode!=0
    print('ABFS_NATIVE_PACK_SAME_SIZE_CORRUPTION PASS')


if __name__=='__main__':
    main()
