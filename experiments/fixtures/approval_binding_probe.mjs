function evaluate({draft,approval,now,attempts,finalPayload,notice}){
  const valid=x=>x&&typeof x.id==="string"&&x.id&&Number.isSafeInteger(x.epoch)&&x.epoch>=0&&typeof x.text==="string"&&x.text&&typeof x.destination==="string"&&x.destination&&typeof x.account==="string"&&x.account;
  const same=(a,b)=>valid(a)&&valid(b)&&["id","epoch","text","destination","account"].every(k=>a[k]===b[k]);
  const internal=notice?.verified===true&&notice?.audience==="internal"&&notice?.authorized===true&&typeof notice.destination==="string"&&notice.destination?notice.destination:null;
  const result={dispatch:"HOLD",noticeDestination:internal,reason:"unbound"};
  if(!valid(draft)||!Array.isArray(attempts)||!Number.isFinite(now))return result;
  const relevant=attempts.filter(a=>a.id===draft.id);
  if(relevant.some(a=>!["claimed","dispatching","unknown","cancelled","delivered"].includes(a.state)))return {...result,reason:"invalid_attempt_state"};
  if(relevant.some(a=>["dispatching","unknown"].includes(a.state)))return {...result,reason:"reconcile_prior_attempt"};
  if(!approval||approval.trusted!==true||approval.decision!=="approve"||!approval.operator||!Number.isFinite(approval.expires)||now>=approval.expires||!same(approval.snapshot,draft)||!same(finalPayload,approval.snapshot))return result;
  if(relevant.some(a=>a.decisionId===approval.decisionId))return {...result,reason:"decision_already_claimed"};
  if(relevant.some(a=>a.state==="claimed"||a.state==="delivered"))return {...result,reason:"prior_obligation_not_released"};
  if(!approval.decisionId)return result;
  return {...result,dispatch:"ELIGIBLE_NOT_EXECUTED",reason:"exact_binding"};
}

function trial(){
  const draft={id:"d1",epoch:1,text:"Confirmed for Friday.",destination:"thread-a",account:"acct-a"};
  const approval={trusted:true,decision:"approve",operator:"operator",decisionId:"a1",expires:100,snapshot:{...draft}};
  const notice={verified:true,audience:"internal",authorized:true,destination:"ops"};
  const run=x=>evaluate({draft,approval,now:10,attempts:[],finalPayload:{...draft},notice,...x});
  const checks=[],check=(name,ok)=>{if(!ok)throw Error(name);checks.push(name);};
  check("exact approved payload eligible, not delivered",run({}).dispatch==="ELIGIBLE_NOT_EXECUTED");
  for(const [name,change] of [["epoch",{epoch:2}],["text",{text:"Rewritten"}],["destination",{destination:"thread-b"}],["account",{account:"acct-b"}]]){
    check("changed "+name+" requires approval",run({draft:{...draft,...change},finalPayload:{...draft,...change}}).dispatch==="HOLD");
  }
  check("post-approval footer changes final payload",run({finalPayload:{...draft,text:draft.text+" approved by operator"}}).dispatch==="HOLD");
  check("expired decision blocked",run({now:100}).dispatch==="HOLD");
  check("untrusted approval blocked",run({approval:{...approval,trusted:false}}).dispatch==="HOLD");
  check("rejected decision blocked",run({approval:{...approval,decision:"reject"}}).dispatch==="HOLD");
  check("missing snapshot cannot be reconstructed from current draft",run({approval:{...approval,snapshot:null}}).dispatch==="HOLD");
  for(const state of ["dispatching","unknown"]){
    check(state+" prior attempt holds even a new approval",run({attempts:[{id:"d1",decisionId:"old",state}]}).reason==="reconcile_prior_attempt");
  }
  for(const state of ["claimed","cancelled","delivered"]){
    check(state+" decision cannot be reused",run({attempts:[{id:"d1",decisionId:"a1",state}]}).reason==="decision_already_claimed");
  }
  check("verified internal route receives filing notice",run({}).noticeDestination==="ops");
  for(const n of [null,{...notice,verified:false},{...notice,audience:"external"},{...notice,authorized:false},{...notice,audience:"unknown"}]){
    check("unverified notice route withheld "+JSON.stringify(n),run({notice:n}).noticeDestination===null);
  }
  check("new approval cannot bypass another active claim",run({attempts:[{id:"d1",decisionId:"old",state:"claimed"}]}).reason==="prior_obligation_not_released");
  check("new approval cannot silently resend fulfilled obligation",run({attempts:[{id:"d1",decisionId:"old",state:"delivered"}]}).reason==="prior_obligation_not_released");
  check("new approval after predispatch cancellation can be evaluated",run({attempts:[{id:"d1",decisionId:"old",state:"cancelled"}]}).dispatch==="ELIGIBLE_NOT_EXECUTED");
  check("unknown state blocks eligibility",run({attempts:[{id:"d1",decisionId:"old",state:"unrecognized"}]}).dispatch==="HOLD");
  return {passed:checks.length,checks,scope:"offline predicate over synthetic identities, no durable claim, authentication, actual send or upstream execution"};
}

console.log(JSON.stringify(trial(),null,2));
