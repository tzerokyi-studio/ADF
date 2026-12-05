function assess({expected, receipts, deliveryComplete, tracking, disputed, safety, deadlines, now, evidence}) {
  const byId=new Map(), conflicts=new Set();
  let invalid=false;
  for (const r of receipts) {
    if (!r || typeof r.id!=="string" || !r.id || !Number.isSafeInteger(r.qty) || r.qty<0) {invalid=true;continue;}
    if (byId.has(r.id) && byId.get(r.id)!==r.qty) conflicts.add(r.id);
    else byId.set(r.id,r.qty);
  }
  let total=0;
  for(const [id,qty] of byId) if(!conflicts.has(id)) total+=qty;
  const valid=Number.isSafeInteger(expected)&&expected>=0&&Number.isSafeInteger(total)&&!invalid&&conflicts.size===0&&!disputed;
  const countState=!valid?"UNKNOWN":total>expected?"OVERAGE":deliveryComplete===true?(total===expected?"MATCH":"SHORTAGE"):"PARTIAL";
  const lossState=tracking==="delivered"&&disputed?"DISPUTED_DELIVERY":tracking==="stale"?"TRACE_REQUIRED":"NOT_ESTABLISHED";
  const clockIds=new Set(), duplicated=new Set();
  for(const d of deadlines){if(clockIds.has(d.id))duplicated.add(d.id);clockIds.add(d.id);}
  const clocks=deadlines.map(d=>({id:d.id,state:!d.id||duplicated.has(d.id)||d.verified!==true||!Number.isSafeInteger(d.due)||!Number.isSafeInteger(now)?"UNKNOWN":d.fulfilled===true?"FULFILLED":now>=d.due?"DUE_OR_PAST":"OPEN",due:d.due}));
  const actions=[];
  if(safety===true)actions.push("CONTAIN_AND_ESCALATE");
  else if(safety!==false)actions.push("RESOLVE_SAFETY");
  for(const c of clocks.filter(x=>x.state==="DUE_OR_PAST"||x.state==="UNKNOWN"))actions.push("REVIEW_CLOCK:"+c.id);
  if(lossState!=="NOT_ESTABLISHED")actions.push("TRACE");
  if(countState==="UNKNOWN"||countState==="PARTIAL"||countState==="OVERAGE")actions.push("RECONCILE_RECEIPTS");
  const packet=valid&&deliveryComplete===true&&evidence.tender===true&&evidence.delivery===true&&evidence.amount===true&&evidence.authority===true?"READY_FOR_AUTHORIZED_REVIEW":"INCOMPLETE";
  return {countState,lossState,observedQuantity:valid?total:null,clocks,actions,packet,liability:"NOT_DETERMINED"};
}

function trial(){
  const defaults={expected:10,receipts:[],deliveryComplete:false,tracking:"normal",disputed:false,safety:false,deadlines:[],now:100,evidence:{tender:false,delivery:false,amount:false,authority:false}};
  const run=x=>assess({...defaults,...x}), checks=[];
  function check(name,ok){if(!ok)throw new Error("FAIL "+name);checks.push(name);}
  let a=run({receipts:[{id:"a",qty:4},{id:"a",qty:4}]});
  check("duplicate receipt does not inflate quantity",a.observedQuantity===4&&a.countState==="PARTIAL");
  a=run({receipts:[{id:"a",qty:4},{id:"b",qty:6}],deliveryComplete:true});
  check("partial deliveries reconcile before closure",a.countState==="MATCH"&&a.observedQuantity===10);
  a=run({receipts:[{id:"a",qty:4}],deliveryComplete:true});
  check("confirmed final quantity shortfall is distinct from pending partial",a.countState==="SHORTAGE");
  a=run({receipts:[{id:"a",qty:4},{id:"a",qty:6}],deliveryComplete:true});
  check("contradictory receipt is not settled by last write",a.countState==="UNKNOWN"&&a.observedQuantity===null);
  a=run({receipts:[{id:"a",qty:11}]});
  check("overage triggers reconciliation before closure",a.countState==="OVERAGE"&&a.actions.includes("RECONCILE_RECEIPTS"));
  a=run({receipts:[{id:"a",qty:-1}]});
  check("invalid quantity remains unknown",a.countState==="UNKNOWN");
  a=run({tracking:"stale"});
  check("stale scan prompts trace, not a confirmed loss",a.lossState==="TRACE_REQUIRED"&&a.liability==="NOT_DETERMINED");
  a=run({tracking:"delivered",disputed:true,deliveryComplete:true,receipts:[{id:"a",qty:10}]});
  check("disputed proof of delivery is not clean completion",a.lossState==="DISPUTED_DELIVERY"&&a.countState==="UNKNOWN");
  a=run({safety:true,tracking:"stale",deadlines:[{id:"notice",due:100,verified:true},{id:"claim",due:200,verified:true}]});
  check("safety action precedes trace or financial review",a.actions[0]==="CONTAIN_AND_ESCALATE");
  check("notice and claim clocks are distinct; deadline survives missing receipts",a.clocks[0].state==="DUE_OR_PAST"&&a.clocks[1].state==="OPEN"&&a.actions.includes("REVIEW_CLOCK:notice"));
  a=run({deadlines:[{id:"notice",due:20,verified:false}]});
  check("unverified deadline is not declared expired",a.clocks[0].state==="UNKNOWN");
  a=run({deadlines:[{id:"claim",due:200,verified:true},{id:"claim",due:20,verified:true}]});
  check("conflicting clock identity remains unknown",a.clocks.every(x=>x.state==="UNKNOWN"));
  a=run({deadlines:[{id:"notice",due:20,verified:true,fulfilled:true},{id:"claim",due:20,verified:true}]});
  check("fulfilled notice does not imply filed claim",a.clocks[0].state==="FULFILLED"&&a.clocks[1].state==="DUE_OR_PAST");
  const complete={deliveryComplete:true,receipts:[{id:"a",qty:4}],evidence:{tender:true,delivery:true,amount:true,authority:true}};
  a=run(complete);
  check("complete evidence packet is for authorized review, not liability",a.packet==="READY_FOR_AUTHORIZED_REVIEW"&&a.liability==="NOT_DETERMINED");
  for(const k of ["tender","delivery","amount","authority"]){
    a=run({...complete,evidence:{...complete.evidence,[k]:false}});
    check("missing "+k+" blocks complete packet",a.packet==="INCOMPLETE");
  }
  a=run({safety:null});
  check("unresolved safety is not treated as safe",a.actions[0]==="RESOLVE_SAFETY");
  return {passed:checks.length,checks};
}

console.log(JSON.stringify(trial(), null, 2));
