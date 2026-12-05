"""Scoped source comparisons and actual decoder-to-existing-gate trial."""
import base64
import json
import os
from pathlib import Path
import shutil
import struct
import tempfile
import sys

from abfs_ninja_tree_comparison import fetch,function,run_go,compare,ABFS,ROOT
from abfs_output_tracking import CASES,HARNESS
sys.path.insert(0,str(ROOT/'tools/transform'))
from file_effects import surviving_outputs,capture_footprint
from file_dependency import read_dependency
from keyed_rows import compare_keyed_rows
from content_cache import cached_observed_bytes

CASFS='c946f8efd1e7fa3dc2cae35745da9d2a507a00d9'


def tracker():
    blob='518c347a2ceff4c2cb8f8b8f1e177b2f6cc2d8b0'
    src=fetch('abfs-casfs',CASFS,'api/tap_resolve.go',blob)
    code=HARNESS.replace('"strings")','"strings"; "path/filepath")')+'\n'+src[src.index('func splitPath'):]
    events=[e for e,_ in CASES]
    want=[w for _,w in CASES]
    wire=[[[op,p,a if a is not None else ''] for op,p,a in case] for case in events]
    actual=[surviving_outputs(e,complete=True)['outputs'] for e in events]
    compare('casfs-output-tracking','casfs.surviving-output-paths',[CASFS,blob],code,
        'tools/analyze/file_effects.py',events,want,run_go(code,wire),actual)


def decoder():
    blob='9a568808650f085bdb2f8175992271c96b0fa38a'
    modeblob='023b95bf1bb0311ba2576e1a9f6ba85ea5e83da6'
    src=fetch('abfs-casfs',CASFS,'api/tapping/decode.go',blob)
    mode=fetch('abfs-casfs',CASFS,'api/mode.go',modeblob)
    code='''
package main
import("bufio";"bytes";"encoding/binary";"encoding/json";"fmt";"io";"io/fs";"os";"syscall")
type Hash [20]byte
func(h *Hash)Read(r io.Reader)(int,error){return io.ReadFull(r,h[:])}
type Hasher struct{}
func(Hasher)ZeroHash()*Hash{return &Hash{}}
type TapType int
type TapFSEntry struct{Type TapType;Dirty,IsARI bool;Hash *Hash;ARI,Path,AuxPath string;Size int64;Mode fs.FileMode}
type Overflow struct{}
func(Overflow)Read(p []byte)(int,error){return 0,syscall.ENOSPC}
'''
    code+=function(mode,'func OSModeToFSMode')+'\n'+src[src.index('const TapSeqVersion'):].replace('api.','')
    code+='''
type Case struct{Data []byte; Overflow bool}
type Answer struct{Paths []string; Error bool; Dirty []bool}
func main(){
 var cases []Case;if err:=json.NewDecoder(os.Stdin).Decode(&cases);err!=nil{panic(err)}
 out:=[]Answer{}
 for _,c:=range cases{
  var r io.Reader=bytes.NewReader(c.Data)
  if c.Overflow{r=io.MultiReader(r,Overflow{})}
  ch:=make(chan *TapFSEntry,32)
  err:=TapDecode(r,Hasher{},ch)
  close(ch);a:=Answer{Paths:[]string{},Dirty:[]bool{},Error:err!=nil}
  for v:=range ch{a.Paths=append(a.Paths,v.Path);a.Dirty=append(a.Dirty,v.Dirty)}
  out=append(out,a)
 }
 if err:=json.NewEncoder(os.Stdout).Encode(out);err!=nil{panic(err)}
}
'''
    def record(path,dirty=0):
        return bytes([8,dirty,0])+b'\x01'*20+struct.pack('=qI',3,0o100644)+path.encode()+b'\0\0'
    good=b'\x03'+record('a')+record('b',1)
    prefix=b'\x03'+record('a')
    inputs=[(good,False,True,True,0),(prefix+record('b')[:-1],False,True,True,0),
            (prefix,True,True,True,1),(prefix,False,True,False,0),
            (b'',False,False,False,0),(b'\x02',False,True,True,0),
            (prefix,False,True,True,0)]
    cases=[dict(Data=base64.b64encode(data).decode(),Overflow=overflow) for data,overflow,*_ in inputs]
    native=run_go(code,cases)
    expected=[(['a','b'],False,[False,True],True),(['a'],True,[False],False),
              (['a'],True,[False],False),(['a'],False,[False],False),
              ([],False,[],False),([],True,[],False),(['a'],False,[False],True)]
    with tempfile.TemporaryDirectory() as tmp:
        db=Path(tmp)/'cache.db'
        def cached(complete):
            return cached_observed_bytes(db,b's','decoder@1',b'',lambda name:b'a',
                lambda source,config,read:source+read('a'),complete=complete)
        assert not cached(True)[1]
        for obs,(_,_,finished,drained,dropped),(paths,error,dirty,eligible) in zip(native,inputs,expected):
            assert (obs['Paths'],obs['Error'],obs['Dirty'])==(paths,error,dirty),obs
            result=capture_footprint(obs['Paths'],[],finished=finished,drained=drained,
                dropped=dropped,errors=int(obs['Error']))
            assert result['complete']==eligible and result['reads']==sorted(set(paths)),result
            assert cached(result['complete'])[1]==eligible
    print('CASFS_NATIVE_DECODER_GATE',len(inputs),'PASS')


def required_links():
    blob='4f77492a0f0a829312523b587859d8a54f36fd28'
    src=fetch('abfs',ABFS,'shared/dagsync/requests.go',blob)
    code='''
package main
import("context";"encoding/json";"os";"fmt";"sort")
type Hash string
type Header struct{present bool}
func(h Header)IsEmpty()bool{return !h.present}
type ABFSUpdater interface{Headers(context.Context,[]Hash)([]Header,error)}
type ObjectAccessor interface{}
type PhonyRequest struct{links []Hash}
type ErrObjectLinkValidation struct{MissingLinks []Hash}
func(e *ErrObjectLinkValidation)Error()string{return "missing links"}
type Store map[Hash]bool
func(s Store)Headers(_ context.Context,keys []Hash)([]Header,error){
 out:=[]Header{};for _,k:=range keys{out=append(out,Header{s[k]})};return out,nil
}
'''
    code+=function(src,'func (r *PhonyRequest) Execute').replace('remote.','').replace('entities.','')
    code+='''
type Case struct{Required,Present []Hash}
func main(){
 var cases []Case;if err:=json.NewDecoder(os.Stdin).Decode(&cases);err!=nil{panic(err)}
 out:=[][]string{}
 for _,c:=range cases{
  store:=Store{};for _,k:=range c.Present{store[k]=true}
  err:=(&PhonyRequest{links:c.Required}).Execute(context.Background(),store,nil)
  seen:=map[Hash]bool{};missing:=[]string{}
  if err!=nil{v,ok:=err.(*ErrObjectLinkValidation);if !ok{panic(fmt.Sprint(err))}
   for _,k:=range v.MissingLinks{if !seen[k]{missing=append(missing,string(k));seen[k]=true}}
  }
  sort.Strings(missing);out=append(out,missing)
 }
 if err:=json.NewEncoder(os.Stdout).Encode(out);err!=nil{panic(err)}
}
'''
    cases=[dict(Required=r,Present=p) for r,p in [
        ([],[]),(['a'],[]),(['a'],['a']),(['a','b','a'],['b']),
        (['a','b'],['a','x']),(['a','b','a'],['a','b'])]]
    want=[[],['a'],[],['a'],['b'],[]]
    actual=[compare_keyed_rows([(x,1) for x in sorted(set(c['Required']))],
        [(x,1) for x in sorted(set(c['Required']) & set(c['Present']))])['missing'] for c in cases]
    compare('dag-required-links','abfs.required-object-missing-set',[ABFS,blob],code,
        'tools/verify/keyed_rows.py',cases,want,run_go(code,cases),actual)


def dependency_match():
    blob='7b0b61a93d89bc7a346e653bbfa881f637086de6'
    src=fetch('abfs',ABFS,'ninjago/match.go',blob)
    code='''
package main
import("encoding/json";"os";"fmt";"strings")
type FileMode int
const FileModeDir FileMode=2
const StatBit FileMode=16
func(m FileMode)IsStat()bool{return m&StatBit!=0}
func(m *FileMode)UnsetStat(){*m &= ^StatBit}
type PatchEntry struct{Path string;Mode FileMode;Hash string}
type HashStat struct{Mode FileMode;Hash string}
var notExistsStat=HashStat{}
type ABFSBackend struct{outDir string;stat HashStat}
func(c *ABFSBackend)ignoreMatch(_ *PatchEntry)bool{return false}
func(c *ABFSBackend)lookup(_ string)(HashStat,error){return c.stat,nil}
var dirHash string
func dirList(_ string)(string,error){return dirHash,nil}
'''
    code+=function(src,'func (c *ABFSBackend) cleanMatch').replace('entities.','').replace('binding.NewMatchError','fmt.Errorf').replace('bindcas.DirList','dirList')
    code+='''
type Case struct{Kind,Before,After string;BeforeMode,AfterMode int;Exists bool}
func main(){
 var cases []Case;if err:=json.NewDecoder(os.Stdin).Decode(&cases);err!=nil{panic(err)}
 out:=[]bool{}
 for _,v:=range cases{
  old,newMode:=FileMode(v.BeforeMode),FileMode(v.AfterMode)
  switch v.Kind{case "exists":old|=StatBit;case "names":old=FileModeDir;newMode=FileModeDir;case "link":old=3;newMode=3}
  stat:=HashStat{newMode,v.After};if !v.Exists{stat=notExistsStat}
  dirHash=v.After
  c:=ABFSBackend{outDir:"out/",stat:stat}
  out=append(out,c.cleanMatch(&PatchEntry{Path:"x",Mode:old,Hash:v.Before})==nil)
 }
 if err:=json.NewEncoder(os.Stdout).Encode(out);err!=nil{panic(err)}
}
'''
    cases=[dict(Kind=k,Before=b,After=a,BeforeMode=bm,AfterMode=am,Exists=e) for k,b,a,bm,am,e in [
        ('exists','a','b',1,4,True),('exists','a','',1,1,False),
        ('file','a','a',1,1,True),('file','a','b',1,1,True),
        ('file','a','a',1,4,True),('file','a','',1,1,False),
        ('names','a,b','a,b',2,2,True),('names','a,b','a,c',2,2,True),
        ('link','a','a',3,3,True),('link','a','b',3,3,True)]]
    want=[True,False,True,False,False,False,True,False,True,False]
    actual=[]
    for c in cases:
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp);p=root/'x'
            def write(value,mode):
                if c['Kind']=='names':
                    p.mkdir()
                    for name in value.split(','):(p/name).write_bytes(b'fixture')
                elif c['Kind']=='link':p.symlink_to(value)
                else:p.write_bytes(value.encode());p.chmod(0o755 if mode==4 else 0o644)
            identity=c['Kind']+':x'
            write(c['Before'],c['BeforeMode'])
            before=read_dependency(root,identity)
            if p.is_dir():shutil.rmtree(p)
            else:p.unlink()
            if c['Exists']:write(c['After'],c['AfterMode'])
            actual.append(before==read_dependency(root,identity))
    compare('typed-dependency-match','abfs.typed-dependency-match',[ABFS,blob],code,
        'tools/transform/file_dependency.py',cases,want,run_go(code,cases),actual)


if __name__=='__main__':
    tracker()
    decoder()
    required_links()
    dependency_match()
