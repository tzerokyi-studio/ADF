"""Pinned reopenAndSkip against scoped finite chunk input, not transport parity."""
from pathlib import Path
import io
import sys
from abfs_ninja_tree_comparison import ABFS, fetch, function, run_go, compare, ROOT
sys.path.insert(0,str(ROOT/'packages/resource-cache'))
from verified_stream import verify_replayed_prefix


def main():
    blob='052aac0cb26a2e6817a510b49c8966ece978a60a'
    src=fetch('abfs',ABFS,'shared/remote/grpc/stream.go',blob)
    code='''
package main
import("encoding/json";"os";"fmt";"errors";"io")
type Chunk struct{Key []byte;Encoding string;Data []byte;IsLast bool}
type Chunker interface{GetChunk()*Chunk}
type Box struct{c Chunk}
func(b *Box)GetChunk()*Chunk{return &b.c}
type Stream interface{RecvMsg(any)error}
type Input struct{chunks []string;index int}
func(s *Input)RecvMsg(m any)error{
 if s.index>=len(s.chunks){return io.EOF}
 b:=m.(*Box);b.c=Chunk{Data:[]byte(s.chunks[s.index]),IsLast:s.index==len(s.chunks)-1}
 s.index++;return nil
}
type recvStream struct{stream Stream;openStream func()(Stream,error);totalBytesRead int64;
 newChunker func()Chunker;releaseChunker func(Chunker);key string;encoding string;
 buf []byte;last bool;currChunker Chunker}
func HashFromInputBytes(b []byte)string{return string(b)}
'''
    code+=function(src,'func (s *recvStream) reopenAndSkip')+'\n'
    code+='''
type Case struct{Chunks []string;Offset int64}
func main(){
 var cases []Case;if err:=json.NewDecoder(os.Stdin).Decode(&cases);err!=nil{panic(err)}
 out:=[]string{}
 for _,c:=range cases{
  s:=&recvStream{totalBytesRead:c.Offset,newChunker:func()Chunker{return &Box{}},
   openStream:func()(Stream,error){return &Input{chunks:c.Chunks},nil}}
  if err:=s.reopenAndSkip();err!=nil{panic(err)}
  result:=string(s.buf)
  for !s.last{
   box:=&Box{};if err:=s.stream.RecvMsg(box);err!=nil{panic(err)}
   result+=string(box.c.Data);s.last=box.c.IsLast
  }
  out=append(out,result)
 }
 if err:=json.NewEncoder(os.Stdout).Encode(out);err!=nil{panic(err)}
}
'''
    specs=[(['abc'],0,'abc'),(['abc'],1,'bc'),(['abc'],3,''),
           (['ab','cd','ef'],2,'cdef'),(['ab','cd','ef'],3,'def'),
           (['ab','cd','ef'],5,'f'),(['','ab','','c'],2,'c'),
           (['ab','cd'],4,'')]
    cases=[dict(Chunks=c,Offset=o) for c,o,_ in specs]
    want=[w for _,_,w in specs]
    actual=[]
    for chunks,offset,_ in specs:
        data=''.join(chunks).encode()
        stream=verify_replayed_prefix(io.BytesIO(data),io.BytesIO(data[:offset]),
                                      offset=offset,max_bytes=len(data))
        actual.append(stream.read().decode())
    compare('stream-resume-suffix','abfs.replayed-stream-suffix-position',[ABFS,blob],code,
            'packages/resource-cache/verified_stream.py',cases,want,run_go(code,cases),actual,grader_path=Path(__file__))


if __name__=='__main__':
    main()
