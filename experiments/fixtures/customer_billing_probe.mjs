function assess({target,snapshot,intent,entitlement,portal,issue,authorization,contract}){
  const unknown=reason=>({classification:"UNKNOWN",reason,action:"OBSERVE",productGap:"UNKNOWN"});
  if(!target?.customer||!target?.account||!snapshot||!snapshot.id||snapshot.customer!==target.customer||snapshot.account!==target.account||snapshot.fresh!==true||snapshot.complete!==true||!Array.isArray(snapshot.subscriptions))return unknown("identity or coverage");
  const ids=new Set();
  for(const s of snapshot.subscriptions){
    if(!s?.id||ids.has(s.id)||s.customer!==target.customer||s.account!==target.account||!["active","ending","ended","incomplete"].includes(s.state)||!Number.isSafeInteger(s.seats)||s.seats<1||!s.plan||!s.term)return unknown("subscription evidence");
    ids.add(s.id);
  }
  if(!intent||intent.trusted!==true||intent.customer!==target.customer||intent.account!==target.account||!Array.isArray(intent.keep)||!Array.isArray(intent.extra))return unknown("intent not established");
  const allIntent=[...intent.keep,...intent.extra];
  if(new Set(allIntent).size!==allIntent.length||allIntent.some(id=>!ids.has(id)))return unknown("invalid intent binding");
  const active=snapshot.subscriptions.filter(s=>s.state==="active"||s.state==="ending");
  if(contract?.verified!==true||contract.snapshotId!==snapshot.id||contract.account!==target.account||contract.mode!=="additive_seats"||active.some(s=>!contract.plans?.includes(s.plan)||!contract.terms?.includes(s.term)))return unknown("unsupported or unverified seat contract");
  const retained=active.filter(s=>intent.keep.includes(s.id));
  const extras=active.filter(s=>intent.extra.includes(s.id));
  const unresolved=active.filter(s=>!allIntent.includes(s.id));
  if(unresolved.length)return unknown("unclassified active subscription");
  if(retained.length!==intent.keep.length)return unknown("intended retained subscription not active");
  const seats=retained.reduce((n,s)=>n+s.seats,0);
  if(!Number.isSafeInteger(seats))return unknown("seat range");
  const entitlementKnown=entitlement?.observed===true&&entitlement.customer===target.customer&&entitlement.account===target.account&&entitlement.snapshotId===snapshot.id&&Number.isSafeInteger(entitlement.seats)&&entitlement.seats>=0;
  const purchased=active.reduce((n,s)=>n+s.seats,0);
  if(!Number.isSafeInteger(purchased))return unknown("purchase range");
  const productGap=!entitlementKnown?"UNKNOWN":entitlement.seats===purchased?"NONE_IN_SCOPE":"ENTITLEMENT_MISMATCH";
  const result={classification:"REVIEW",action:"OBSERVE",productGap,selfService:"NOT_ASSESSED",keep:retained.map(s=>s.id),extra:extras.map(s=>s.id),observedSeats:entitlementKnown?entitlement.seats:null,purchasedSeats:purchased,desiredSeats:seats,refund:"NOT_ESTABLISHED",customerResolution:"UNVERIFIED"};
  if(issue==="cancel"){
    result.classification="CANCEL_REQUEST";
    result.action=portal?.verified===true&&portal.customer===target.customer&&portal.account===target.account&&portal.canCancel===true?"OFFER_EXISTING_PORTAL":"RESTORE_OR_ESCALATE_SELF_SERVICE";
    result.selfService=result.action==="OFFER_EXISTING_PORTAL"?"VERIFIED":portal?.verified===true&&portal.customer===target.customer&&portal.account===target.account&&portal.canCancel===false?"OBSERVED_GAP":"UNKNOWN";
    return result;
  }
  if(issue==="failed_checkout"){
    result.classification=snapshot.subscriptions.some(s=>s.state==="incomplete")?"INCOMPLETE_CHECKOUT":"REVIEW";
    result.action="RECONCILE_CHECKOUT";
    return result;
  }
  if(extras.length){
    result.classification="CONFIRMED_UNINTENDED_SUBSCRIPTIONS";
    if(extras.some(s=>s.state==="ending")){result.action="RECONCILE_SCHEDULED_CANCELLATION";return result;}
    if(!retained.length){result.action="REVIEW_NO_RETAINED_PLAN";return result;}
    const a=authorization;
    const exact=a?.granted===true&&a.customer===target.customer&&a.account===target.account&&a.snapshotId===snapshot.id&&a.action==="cancel_extras"&&Array.isArray(a.ids)&&a.ids.length===extras.length&&new Set(a.ids).size===a.ids.length&&extras.every(s=>a.ids.includes(s.id));
    result.action=exact?"CANCEL_EXTRAS_ELIGIBLE_NOT_EXECUTED":"REVIEW_EXTRAS_WITH_OWNER";
    result.refund="RECONCILE_AFFECTED_CHARGES_SEPARATELY";
    return result;
  }
  if(issue==="product_failure"||productGap==="ENTITLEMENT_MISMATCH"){
    result.classification="PRODUCT_OR_ENTITLEMENT_ISSUE";
    result.action="PRESERVE_INTENDED_PLANS_AND_REMEDIATE";
    return result;
  }
  if(seats>1){
    result.classification="INTENDED_MULTI_SEAT";
    result.action="PRESERVE_INTENDED_PLANS";
    return result;
  }
  result.classification="NO_CONFIRMED_DUPLICATE";
  result.action="NO_BILLING_MUTATION";
  return result;
}

function trial(){
  const checks=[],check=(name,ok)=>{if(!ok)throw Error("FAIL "+name);checks.push(name);};
  const target={customer:"c1",account:"a1"};
  const s=(id,seats=1,state="active",term="monthly")=>({...target,id,seats,state,term,plan:"basic"});
  const snapshot={...target,id:"snap1",fresh:true,complete:true,subscriptions:[s("s1"),s("s2")]};
  const intent={...target,trusted:true,keep:["s1","s2"],extra:[]};
  const entitlement={...target,observed:true,snapshotId:"snap1",seats:2};
  const contract={verified:true,snapshotId:"snap1",account:"a1",mode:"additive_seats",plans:["basic"],terms:["monthly","annual"]};
  const run=x=>assess({target,snapshot,intent,entitlement,contract,issue:"duplicate",...x});
  let a=run({});
  check("two subscriptions with verified intent are not duplicates",a.classification==="INTENDED_MULTI_SEAT"&&a.action==="PRESERVE_INTENDED_PLANS");
  a=run({snapshot:{...snapshot,subscriptions:[s("s1",2)]},intent:{...intent,keep:["s1"]}});
  check("single subscription quantity can represent multiple intended seats",a.desiredSeats===2&&a.classification==="INTENDED_MULTI_SEAT");
  a=run({entitlement:{...entitlement,seats:1}});
  check("paid two but actual quota one is product mismatch, not automatic duplicate",a.productGap==="ENTITLEMENT_MISMATCH"&&a.action==="PRESERVE_INTENDED_PLANS_AND_REMEDIATE");
  a=run({entitlement:{...entitlement,snapshotId:"old"}});
  check("stale entitlement cannot establish current product truth",a.productGap==="UNKNOWN");
  a=run({intent:{...intent,trusted:false}});
  check("untrusted customer intent cannot classify duplicate",a.classification==="UNKNOWN");
  a=run({intent:{...intent,keep:["s1"]}});
  check("unclassified active plan remains unknown",a.classification==="UNKNOWN");
  for(const [name,change] of [["stale",{fresh:false}],["partial",{complete:false}],["wrong account",{account:"a2"}],["wrong customer",{customer:"c2"}],["duplicate provider row",{subscriptions:[s("s1"),s("s1")]}],["foreign subscription",{subscriptions:[s("s1"),{...s("s2"),account:"a2"}]}],["unknown subscription state",{subscriptions:[s("s1"),s("s2",1,"unknown")]}]]){
    check(name+" snapshot cannot authorize diagnosis",run({snapshot:{...snapshot,...change}}).classification==="UNKNOWN");
  }
  const dup={...intent,keep:["s1"],extra:["s2"]};
  a=run({intent:dup});
  check("explicitly unintended extra becomes review target only",a.classification==="CONFIRMED_UNINTENDED_SUBSCRIPTIONS"&&a.action==="REVIEW_EXTRAS_WITH_OWNER"&&a.keep.join()==="s1");
  const auth={...target,snapshotId:"snap1",granted:true,action:"cancel_extras",ids:["s2"]};
  a=run({intent:dup,authorization:auth});
  check("exact authorization makes cancellation eligible but does not execute",a.action==="CANCEL_EXTRAS_ELIGIBLE_NOT_EXECUTED"&&a.customerResolution==="UNVERIFIED");
  check("refund requires separate affected charge reconciliation",a.refund==="RECONCILE_AFFECTED_CHARGES_SEPARATELY");
  for(const [name,change] of [["retained plan included",{ids:["s1","s2"]}],["wrong snapshot",{snapshotId:"old"}],["wrong action",{action:"refund"}],["wrong account",{account:"a2"}],["missing grant",{granted:false}]]){
    check(name+" cannot authorize cancellation",run({intent:dup,authorization:{...auth,...change}}).action==="REVIEW_EXTRAS_WITH_OWNER");
  }
  a=run({intent:dup,authorization:auth,snapshot:{...snapshot,subscriptions:[s("s1"),s("s2",1,"ending","annual")]}});
  check("scheduled cancellation must not be repeated blindly",a.action==="RECONCILE_SCHEDULED_CANCELLATION");
  a=run({issue:"cancel",portal:{...target,verified:true,canCancel:true}});
  check("verified existing self-service is preferred",a.action==="OFFER_EXISTING_PORTAL"&&a.customerResolution==="UNVERIFIED");
  a=run({issue:"cancel",portal:{...target,verified:true,canCancel:false}});
  check("broken self-service returns product gap, not canceled state",a.selfService==="OBSERVED_GAP"&&a.customerResolution==="UNVERIFIED");
  a=run({issue:"cancel",portal:{...target,account:"other",verified:true,canCancel:true}});
  check("wrong account portal is not offered",a.action==="RESTORE_OR_ESCALATE_SELF_SERVICE"&&a.selfService==="UNKNOWN");
  a=run({issue:"failed_checkout",snapshot:{...snapshot,subscriptions:[s("s1"),s("s2",1,"incomplete")]},intent:{...intent,keep:["s1"]}});
  check("incomplete checkout is not treated as active seat quantity",a.classification==="INCOMPLETE_CHECKOUT"&&a.purchasedSeats===1);
  a=run({issue:"product_failure"});
  check("customer remediation and product repair remain distinct",a.action==="PRESERVE_INTENDED_PLANS_AND_REMEDIATE"&&a.customerResolution==="UNVERIFIED");
  for(const [name,change] of [["missing contract",{contract:null}],["nonadditive product",{contract:{...contract,mode:"max_seats"}}],["unverified contract",{contract:{...contract,verified:false}}],["different contract snapshot",{contract:{...contract,snapshotId:"old"}}],["unmodeled plan",{snapshot:{...snapshot,subscriptions:[s("s1"),{...s("s2"),plan:"enterprise"}]}}]]){
    check(name+" cannot establish additive seat diagnosis",run(change).classification==="UNKNOWN");
  }
  a=run({issue:"cancel",entitlement:{...entitlement,seats:1},portal:{...target,verified:true,canCancel:false}});
  check("portal gap does not overwrite independently observed entitlement mismatch",a.selfService==="OBSERVED_GAP"&&a.productGap==="ENTITLEMENT_MISMATCH");
  return {passed:checks.length,checks,scope:"synthetic owner-supplied current snapshot, intent, entitlement and authorization; no provider mutation"};
}

console.log(JSON.stringify(trial(),null,2));
