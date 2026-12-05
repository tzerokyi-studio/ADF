"""Pinned ACL wrapper finite boundary with stub policy and receiver.

No real permissions, authentication, remote calls or policy implementation.
"""
from abfs_ninja_tree_comparison import ABFS, fetch, function, run_go
from keyed_rows import compare_keyed_rows


def main():
    blob='15716b6eafd4ffda7de634107c04f0445b97bb2d'
    src=fetch('abfs',ABFS,'shared/remote/servers/aclserver.go',blob)
    code='''
package main
import("context";"encoding/json";"os";"fmt";"log";"errors")
type Hash string
type User struct{Email string}
type RefHash struct{Ref string;Hash Hash}
type ErrPermissionDenied struct{Action string}
func(e *ErrPermissionDenied)Error()string{return e.Action}
const AuthRead="read"
const AuthWrite="write"
const ACLRef="acl"
type Receiver struct{calls int;fail bool}
func(r *Receiver)GetRefs(_ context.Context,_,_ string,refs []string)([]Hash,error){
 r.calls++;out:=[]Hash{};for _,x:=range refs{if x==""{out=append(out,"")}else{out=append(out,Hash("value:"+x))}};return out,nil
}
func(r *Receiver)PutRefs(_ context.Context,_,_ string,_ []RefHash)error{
 r.calls++;if r.fail{return errors.New("receiver failure")};return nil
}
type Evaluator struct{drops int}
func(e *Evaluator)DropCaches(){e.drops++}
type ACLServer struct{RemoteCloser *Receiver;evaluator *Evaluator;denied,broken string;noUser bool}
func(s *ACLServer)requireUser(context.Context)(User,error){
 if s.noUser{return User{},errors.New("missing user")};return User{"fixture"},nil
}
func(s *ACLServer)hasAccess(_,_,ref,_,_ string)(bool,error){
 if ref==s.broken{return false,errors.New("policy error")};return ref!=s.denied,nil
}
'''
    for n in ('func (s *ACLServer) GetRefs','func (s *ACLServer) PutRefs'):
        code+=function(src,n).replace('entities.','').replace('remote.','')+'\n'
    code+='''
type Case struct{Write bool;Refs []string;Denied,Broken string;NoUser,Fail bool}
type Result struct{Values []Hash;Calls,Drops int;Error bool}
func main(){
 var cases []Case;if err:=json.NewDecoder(os.Stdin).Decode(&cases);err!=nil{panic(err)}
 out:=[]Result{}
 for _,v:=range cases{
  s:=&ACLServer{RemoteCloser:&Receiver{fail:v.Fail},evaluator:&Evaluator{},denied:v.Denied,broken:v.Broken,noUser:v.NoUser}
  var values []Hash;var err error
  if v.Write{refs:=[]RefHash{};for _,r:=range v.Refs{refs=append(refs,RefHash{r,"v"})};err=s.PutRefs(context.Background(),"s","p",refs)}else{values,err=s.GetRefs(context.Background(),"s","p",v.Refs)}
  out=append(out,Result{values,s.RemoteCloser.calls,s.evaluator.drops,err!=nil})
 }
 if err:=json.NewEncoder(os.Stdout).Encode(out);err!=nil{panic(err)}
}
'''
    cases=[
        dict(Refs=['a','b','a'],Denied='b'),
        dict(Refs=['a','b'],Broken='b'),
        dict(Refs=['a'],NoUser=True),
        dict(Write=True,Refs=['a','b'],Denied='b'),
        dict(Write=True,Refs=['a','b'],Broken='b'),
        dict(Write=True,Refs=['a','acl'],Fail=True),
        dict(Write=True,Refs=['a','acl']),
        dict(Write=True,Refs=['a']),
    ]
    want=[(['value:a','','value:a'],1,0,False),(None,0,0,True),
          (None,0,0,True),(None,0,0,True),(None,0,0,True),
          (None,1,0,True),(None,1,1,False),(None,1,0,False)]
    got=run_go(code,cases)
    def rows(items):
        return [(str(i),str(vals),calls,drops,int(err))
                for i,(vals,calls,drops,err) in enumerate(items)]
    actual=[(r['Values'],r['Calls'],r['Drops'],r['Error']) for r in got]
    def equal(a,b):
        result=compare_keyed_rows(rows(a),rows(b))
        return not any(result[k] for k in ('missing','unexpected','changed'))
    assert equal(want,actual)
    for i,bad in [(0,(['value:a','value:b','value:a'],1,0,False)),
                  (0,(['value:a','value:a'],1,0,False)),
                  (3,(None,1,0,True)),(5,(None,1,1,True))]:
        changed=list(actual);changed[i]=bad
        assert not equal(want,changed)
    print('ABFS_ACL_WRAPPER_BOUNDARY',len(cases),'PASS')


if __name__=='__main__':
    main()
