function paymentClosure({refund,consistent,unresolved,dispute,eligibility,physicalComplete,vendorState}) {
  return refund==="ALREADY_SETTLED"&&consistent===true&&!unresolved&&!dispute&&eligibility==="approved"&&physicalComplete===true&&["CREDIT_OBSERVED","NOT_APPLICABLE"].includes(vendorState)?"OBSERVED_AT_SCOPE":"OPEN";
}

function assess({order,receipt,eligibility,payments,request,options,vendor}) {
  const minor=n=>Number.isSafeInteger(n)&&n>=0;
  const identity=!!order?.id&&!!order?.paymentId&&!!request?.id&&request.orderId===order.id&&request.paymentId===order.paymentId;
  const paid=identity&&minor(order.paidMinor)&&typeof order.currency==="string"&&order.currency.length===3;
  const ledger=new Map();
  let consistent=paid&&Array.isArray(payments);
  if(Array.isArray(payments)) for(const p of payments) {
    if(!p?.id||p.paymentId!==order.paymentId||p.currency!==order.currency||!minor(p.amount)||!["settled","pending","rejected","unknown"].includes(p.state)||!["refund","chargeback"].includes(p.kind)){consistent=false;continue;}
    const prev=ledger.get(p.id);
    if(prev&&(prev.kind!==p.kind||prev.amount!==p.amount||prev.state!==p.state))consistent=false;
    else ledger.set(p.id,p);
  }
  let settled=0, unresolved=false, dispute=false;
  for(const p of ledger.values()){
    if(p.state==="settled")settled+=p.amount;
    if(p.state==="pending"||p.state==="unknown")unresolved=true;
    if(p.kind==="chargeback"&&p.state!=="rejected")dispute=true;
  }
  consistent=consistent&&minor(settled)&&settled<=order.paidMinor;
  const existing=ledger.get(request.id);
  const remaining=consistent&&!unresolved?order.paidMinor-settled:null;
  let refund="REVIEW";
  if(!identity||!consistent||request.currency!==order.currency||!minor(request.amount)||request.amount===0)refund="UNKNOWN";
  else if(existing&&existing.kind==="refund"&&existing.amount===request.amount&&existing.state==="settled")refund="ALREADY_SETTLED";
  else if(existing&&(existing.kind!=="refund"||existing.amount!==request.amount))refund="UNKNOWN";
  else if(dispute||unresolved)refund="RECONCILE_PAYMENT";
  else if(eligibility!=="approved")refund="REVIEW_ELIGIBILITY";
  else if(request.amount>remaining)refund="EXCEEDS_REMAINING";
  else if(request.authorized!==true)refund="AWAIT_AUTHORITY";
  else refund="READY_FOR_AUTHORIZED_EXECUTION";

  let disposition="REVIEW_RECEIPT", selected=null;
  if(receipt?.safety==="hold")disposition="SPECIAL_HANDLING";
  else if(receipt?.safety!=="clear")disposition="RESOLVE_SAFETY";
  else if(receipt?.orderId!==order.id||receipt?.inspected!==true||receipt?.identityMatch!==true)disposition="REVIEW_RECEIPT";
  else {
    const valid=Array.isArray(options)&&options.length>0&&new Set(options.map(x=>x?.id)).size===options.length&&options.every(x=>x?.id&&typeof x.permitted==="boolean"&&minor(x.recoveryMinor)&&minor(x.costMinor)&&Number.isInteger(x.probabilityBps)&&x.probabilityBps>=0&&x.probabilityBps<=10000);
    if(!valid)disposition="UNKNOWN_OPTIONS";
    else {
      const feasible=options.filter(x=>x.permitted).map(x=>({id:x.id,net:BigInt(x.recoveryMinor)*BigInt(x.probabilityBps)-BigInt(x.costMinor)*10000n})).sort((a,b)=>a.net===b.net?0:a.net>b.net?-1:1);
      if(feasible.length===0)disposition="NO_PERMITTED_OPTION";
      else if(feasible.length>1&&feasible[0].net===feasible[1].net)disposition="REVIEW_TIE";
      else {selected=feasible[0].id;disposition="PROPOSED";}
    }
  }
  const vendorState=vendor?.applicable===false?"NOT_APPLICABLE":vendor?.applicable!==true||vendor?.verifiedTerms!==true?"UNKNOWN":vendor?.creditObserved===true?"CREDIT_OBSERVED":vendor?.submitted===true?"AWAIT_CREDIT":"REVIEW_CLAIM";
  return {refund,remaining,disposition,selected,vendorState,closure:paymentClosure({refund,consistent,unresolved,dispute,eligibility,physicalComplete:receipt?.dispositionObserved===true&&receipt.safety==="clear"&&receipt.orderId===order.id&&receipt.inspected===true&&receipt.identityMatch===true,vendorState})};
}

function trial(){
  const defaults={order:{id:"order-1",paymentId:"pay-1",paidMinor:10000,currency:"USD"},receipt:{orderId:"order-1",inspected:true,identityMatch:true,safety:"clear"},eligibility:"approved",payments:[],request:{id:"refund-1",orderId:"order-1",paymentId:"pay-1",currency:"USD",amount:6000,authorized:true},options:[{id:"restock",permitted:true,recoveryMinor:9000,costMinor:4000,probabilityBps:10000},{id:"vendor",permitted:true,recoveryMinor:8000,costMinor:500,probabilityBps:9000}],vendor:{applicable:true,verifiedTerms:true}};
  const run=x=>assess({...defaults,...x}),checks=[];
  const check=(name,ok)=>{if(!ok)throw new Error("FAIL "+name);checks.push(name);};
  const p=(id,amount,state="settled",kind="refund")=>({id,paymentId:"pay-1",currency:"USD",amount,state,kind});
  let a=run({});
  check("original payment amount and identity establish refund ceiling",a.remaining===10000&&a.refund==="READY_FOR_AUTHORIZED_EXECUTION");
  check("net probability-weighted recovery wins over larger gross recovery",a.selected==="vendor");
  check("ready refund and proposed disposition are not completed effects",a.closure==="OPEN");
  a=run({payments:[p("old",5000),p("old",5000)]});
  check("duplicate ledger observation counted once",a.remaining===5000&&a.refund==="EXCEEDS_REMAINING");
  a=run({payments:[p("old",4000),p("old",5000)]});
  check("conflicting payment evidence does not resolve to last row",a.refund==="UNKNOWN"&&a.remaining===null);
  a=run({payments:[p("refund-1",6000)]});
  check("same settled refund operation is not issued again",a.refund==="ALREADY_SETTLED"&&a.remaining===4000);
  a=run({payments:[p("refund-1",5000)]});
  check("reused operation ID with different amount is unresolved",a.refund==="UNKNOWN");
  a=run({payments:[p("old",1000,"unknown")]});
  check("uncertain prior payment blocks repeat refund",a.refund==="RECONCILE_PAYMENT"&&a.remaining===null);
  a=run({payments:[p("dispute",10000,"pending","chargeback")]});
  check("chargeback is reconciled independently of return eligibility",a.refund==="RECONCILE_PAYMENT");
  a=run({payments:[{...p("old",5000),currency:"KRW"}]});
  check("different currency cannot be subtracted",a.refund==="UNKNOWN");
  a=run({request:{...defaults.request,orderId:"other"}});
  check("wrong order cannot authorize payment",a.refund==="UNKNOWN");
  a=run({request:{...defaults.request,authorized:false}});
  check("financial action requires actual authority",a.refund==="AWAIT_AUTHORITY");
  a=run({eligibility:"unknown"});
  check("unresolved eligibility goes to review, not automatic denial",a.refund==="REVIEW_ELIGIBILITY");
  a=run({receipt:{...defaults.receipt,safety:"hold"}});
  check("safety hold defeats profitable restock but does not imply refund denial",a.disposition==="SPECIAL_HANDLING"&&a.selected===null&&a.refund==="READY_FOR_AUTHORIZED_EXECUTION");
  a=run({receipt:{...defaults.receipt,safety:"unknown"}});
  check("unknown safety cannot select routine disposition",a.disposition==="RESOLVE_SAFETY");
  a=run({receipt:{...defaults.receipt,identityMatch:false}});
  check("identity mismatch requires evidence review, not fraud verdict",a.disposition==="REVIEW_RECEIPT");
  a=run({options:defaults.options.map(x=>x.id==="vendor"?{...x,permitted:false}:x)});
  check("ineligible high-value recovery is excluded",a.selected==="restock");
  a=run({options:[{...defaults.options[0],probabilityBps:10001}]});
  check("invalid recovery probability is unresolved",a.disposition==="UNKNOWN_OPTIONS");
  a=run({options:[defaults.options[0],{...defaults.options[0],id:"other"}]});
  check("equal net value remains decision rather than hidden tie-break",a.disposition==="REVIEW_TIE");
  a=run({payments:[p("refund-1",6000)],receipt:{...defaults.receipt,dispositionObserved:true},vendor:{applicable:true,verifiedTerms:true,submitted:true}});
  check("completed customer refund and physical handling do not imply vendor credit",a.vendorState==="AWAIT_CREDIT"&&a.closure==="OPEN");
  a=run({payments:[p("refund-1",6000)],receipt:{...defaults.receipt,dispositionObserved:true},vendor:{applicable:true,verifiedTerms:true,creditObserved:true}});
  check("all three independently observed effects close only modeled scope",a.closure==="OBSERVED_AT_SCOPE");
  a=run({payments:[p("refund-1",6000)],receipt:{...defaults.receipt,dispositionObserved:true},vendor:{applicable:true,verifiedTerms:false,creditObserved:true}});
  check("unverified vendor terms leave recovery unresolved",a.vendorState==="UNKNOWN"&&a.closure==="OPEN");
  return {passed:checks.length,checks};
}

console.log(JSON.stringify(trial(), null, 2));

function closureTrial(){
  const base={"refund":"ALREADY_SETTLED","consistent":true,"unresolved":false,"dispute":false,"eligibility":"approved","physicalComplete":true,"vendorState":"CREDIT_OBSERVED"};
  const cases=[["all applicable obligations observed",{},"OBSERVED_AT_SCOPE"],["pending other financial effect",{"unresolved":true},"OPEN"],["active or settled chargeback still requires owner reconciliation",{"dispute":true},"OPEN"],["conflicting payment ledger",{"consistent":false},"OPEN"],["eligibility not established",{"eligibility":"unknown"},"OPEN"],["unobserved physical effect",{"physicalComplete":false},"OPEN"],["vendor claim submitted but not credited",{"vendorState":"AWAIT_CREDIT"},"OPEN"],["refund only proposed",{"refund":"READY_FOR_AUTHORIZED_EXECUTION"},"OPEN"],["vendor recovery explicitly inapplicable",{"vendorState":"NOT_APPLICABLE"},"OBSERVED_AT_SCOPE"]];
  for(const [name,change,expected] of cases) if(paymentClosure({...base,...change})!==expected) throw Error(name);
  return {passed:cases.length,checks:cases.map(x=>x[0])};
}
console.log(JSON.stringify(closureTrial(),null,2));
