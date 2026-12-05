"""Pinned file-access and build-delta diagnostic comparisons; not causal proof."""
from pathlib import Path
from abfs_ninja_tree_comparison import ABFS, fetch, function, run_go, compare
from file_effects import select_accesses, triage_build_change


def access():
    blob='3376a1e464146d25ebf87c6cb8e5811e7eb14715'
    src=fetch('abfs',ABFS,'cmd/abfs/file-access/cmd.go',blob)
    code='''
package main
import("context";"encoding/json";"os";"fmt";"bytes";"strings";"regexp")
type Hash string
type PatchEntry struct{Path,State string}
type EvalResponse struct{EvalRequest Hash;ReadPatch,WritePatch []*PatchEntry;Deletes []string}
type Store struct{resp *EvalResponse}
func(s Store)GetObject(context.Context,Hash)(*EvalResponse,error){return s.resp,nil}
type Factory struct{}
func(Factory)Decode(_ Hash,obj *EvalResponse)(int,any,error){return 0,obj,nil}
var factory Factory
var output bytes.Buffer
type fileAccessCmd struct{
 Store Store; filesMap map[string]bool; matcher *regexp.Regexp; patchStates []string
 showReads,showWrites,showDeletes bool
}
'''
    code+=function(src,'func (c *fileAccessCmd) patchMatch').replace('entities.','')+'\n'
    code+=function(src,'func (c *fileAccessCmd) processResp').replace('entities.','').replace('objects.Factory','factory').replace('binding.','').replace('fmt.Printf(', 'fmt.Fprintf(&output,')
    code+='''
type Case struct{Paths,Roles,Directions []string}
func main(){
 var cases []Case;if err:=json.NewDecoder(os.Stdin).Decode(&cases);err!=nil{panic(err)}
 out:=[][][]string{}
 resp:=&EvalResponse{"r",[]*PatchEntry{{"a","hidden"},{"b","input"}},[]*PatchEntry{{"a","target"},{"c","extra-write"}},[]string{"a","d"}}
 for _,v:=range cases{
  output.Reset()
  c:=fileAccessCmd{Store:Store{resp},filesMap:map[string]bool{},patchStates:v.Roles}
  for _,p:=range v.Paths{c.filesMap[p]=true}
  for _,d:=range v.Directions{switch d{case "read":c.showReads=true;case "write":c.showWrites=true;case "delete":c.showDeletes=true}}
  if err:=c.processResp(context.Background(),"s");err!=nil{panic(err)}
  rows:=[][]string{}
  for _,line:=range strings.Split(strings.TrimSpace(output.String()),"\\n"){if line!=""{rows=append(rows,strings.Fields(line))}}
  out=append(out,rows)
 }
 if err:=json.NewEncoder(os.Stdout).Encode(out);err!=nil{panic(err)}
}
'''
    rows=[('r','s','read','a','hidden'),('r','s','read','b','input'),
          ('r','s','write','a','target'),('r','s','write','c','extra-write'),
          ('r','s','delete','a',None),('r','s','delete','d',None)]
    specs=[(['a'],[],['read','write','delete'],[0,2,4]),
           ([],['hidden'],['read','write','delete'],[0]),
           (['b'],['extra-write'],['read','write'],[1,3]),
           (['a'],['hidden'],['read'],[0]),
           (['a'],[],['delete'],[4]),
           (['missing'],[],['read'],[]),
           ([],['target'],['delete'],[])]
    cases=[dict(Paths=p,Roles=r,Directions=d) for p,r,d,_ in specs]
    want=[[list(rows[i][:4]) for i in ix] for *_,ix in specs]
    actual=[[list(row[:4]) for row in select_accesses(rows,paths=p,roles=r,
              directions=d,complete=True)['matches']] for p,r,d,_ in specs]
    compare('access-provenance','abfs.access-provenance-selection',[ABFS,blob],code,
            'tools/analyze/file_effects.py',cases,want,run_go(code,cases),actual,grader_path=Path(__file__))


def triage():
    blob='fb4a26f111f41ca0efdd1a1db62ec0fceb641357'
    src=fetch('abfs',ABFS,'cmd/abfs/diff/build.go',blob)
    code='''
package main
import("encoding/json";"os")
type PatchEntry struct{Path string}
type change struct{a,b *PatchEntry}
type patchDiff struct{adds,removes []*PatchEntry;changes []change}
type logDiffEntry struct{rd,wr,in *patchDiff}
type sectionDiff struct{diffs map[string]*logDiffEntry}
type buildCmd struct{}
'''
    for name in ('func (p *patchDiff) isDiff','func (d *logDiffEntry) isDiff','func (c *buildCmd) isUnique'):
        code+=function(src,name)+'\n'
    code+='''
type Case struct{Output,Added,Removed bool;Inputs []string;Producers map[string]bool}
func diff(v bool)*patchDiff{if v{return &patchDiff{adds:[]*PatchEntry{{"x"}}}};return nil}
func main(){
 var cases []Case;if err:=json.NewDecoder(os.Stdin).Decode(&cases);err!=nil{panic(err)}
 out:=[]bool{}
 for _,v:=range cases{
  in:=&patchDiff{}
  if v.Added{in.adds=[]*PatchEntry{{"x"}}};if v.Removed{in.removes=[]*PatchEntry{{"x"}}}
  for _,p:=range v.Inputs{in.changes=append(in.changes,change{&PatchEntry{p},&PatchEntry{p}})}
  s:=&sectionDiff{diffs:map[string]*logDiffEntry{}}
  for p,v:=range v.Producers{s.diffs[p]=&logDiffEntry{rd:diff(v)}}
  c:=&buildCmd{};out=append(out,c.isUnique(&logDiffEntry{rd:diff(v.Output),in:in},s))
 }
 if err:=json.NewEncoder(os.Stdout).Encode(out);err!=nil{panic(err)}
}
'''
    specs=[(False,False,False,[],{},True),(True,False,False,[],{},True),
           (True,True,False,['a'],{'a':True},True),
           (True,False,True,['a'],{'a':True},True),
           (True,False,False,['a'],{'a':True},False),
           (True,False,False,['a'],{'a':False},True),
           (True,False,False,['a','b'],{'a':True,'b':True},False),
           (True,False,False,['a','b'],{'a':False,'b':False},True)]
    cases=[dict(Output=o,Added=a,Removed=r,Inputs=i,Producers=p) for o,a,r,i,p,_ in specs]
    want=[w for *_,w in specs]
    actual=[triage_build_change(output_changed=o,input_added=a,input_removed=r,
             changed_inputs=i,producer_changes=p,complete=True)['state']!='UPSTREAM_ASSOCIATED'
             for o,a,r,i,p,_ in specs]
    compare('upstream-association','abfs.direct-upstream-change-association',[ABFS,blob],code,
            'tools/analyze/file_effects.py',cases,want,run_go(code,cases),actual,grader_path=Path(__file__))


if __name__=='__main__':
    access()
    triage()
