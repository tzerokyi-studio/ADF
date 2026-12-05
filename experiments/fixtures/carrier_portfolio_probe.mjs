function quote(q,fuel){
  const nat=x=>Number.isSafeInteger(x)&&x>=0;
  if(!q||q.verified!==true||!q.currency||![q.linehaul,q.minimum,q.accessorial,q.failureCost].every(nat)||!nat(fuel)||!Array.isArray(q.fuelTable)||!q.fuelTable.length)return null;
  let last=-1,adder=null;
  for(const row of q.fuelTable){
    if(!Array.isArray(row)||row.length!==2||!row.every(nat)||row[0]<=last)return null;
    last=row[0];if(fuel>=row[0])adder=row[1];
  }
  if(adder===null)return null;
  return BigInt(Math.max(q.linehaul,q.minimum))+BigInt(adder)+BigInt(q.accessorial)+BigInt(q.failureCost);
}

function allocation({lanes,offers,groups,assignments,scenario}){
  const nat=x=>Number.isSafeInteger(x)&&x>=0;
  if(!scenario||!nat(scenario.fuel)||!scenario.currency||!Array.isArray(scenario.failedGroups)||!Array.isArray(lanes)||!lanes.length||!Array.isArray(offers)||!Array.isArray(groups)||!Array.isArray(assignments))return {state:"UNKNOWN"};
  const keyed=(xs)=>{const m=new Map();for(const x of xs){if(!x?.id||m.has(x.id))return null;m.set(x.id,x);}return m;};
  const lm=keyed(lanes),om=keyed(offers),gm=keyed(groups);
  if(!lm||!om||!gm||lanes.some(l=>!nat(l.demand)||l.demand===0||!nat(l.maxShareBps)||l.maxShareBps>10000)||groups.some(g=>!nat(g.capacity)||g.verified!==true)||scenario.failedGroups.some(id=>!gm.has(id)))return {state:"UNKNOWN"};
  const used=new Map(),perLane=new Map(),perGroupLane=new Map(),perOffer=new Map(),seen=new Set(),violations=[],unknowns=[];
  let cost=0n;
  for(const row of assignments){
    const l=lm.get(row?.lane),o=om.get(row?.offer);
    if(!l||!o||!nat(row.loads)||row.loads===0||o.lane!==l.id||!gm.has(o.group)||!nat(o.capacity)){unknowns.push("invalid assignment");continue;}
    const key=JSON.stringify([l.id,o.id]);if(seen.has(key)){unknowns.push("duplicate assignment");continue;}seen.add(key);
    const n=BigInt(row.loads);
    if(o.eligibility==="FAIL"||scenario.failedGroups.includes(o.group))violations.push("unavailable:"+o.id);
    else if(o.eligibility!=="PASS")unknowns.push("eligibility:"+o.id);
    if(o.service==="FAIL")violations.push("service:"+o.id);
    else if(o.service!=="PASS")unknowns.push("service:"+o.id);
    const price=quote(o.quote,scenario.fuel);
    if(price===null||o.quote.currency!==scenario.currency)unknowns.push("price:"+o.id);else cost+=price*n;
    used.set(o.group,(used.get(o.group)||0n)+n);
    perLane.set(l.id,(perLane.get(l.id)||0n)+n);
    const gk=JSON.stringify([l.id,o.group]);perGroupLane.set(gk,(perGroupLane.get(gk)||0n)+n);
    perOffer.set(o.id,(perOffer.get(o.id)||0n)+n);
  }
  for(const l of lanes){
    if((perLane.get(l.id)||0n)!==BigInt(l.demand))violations.push("demand:"+l.id);
    for(const g of groups)if((perGroupLane.get(JSON.stringify([l.id,g.id]))||0n)*10000n>BigInt(l.demand)*BigInt(l.maxShareBps))violations.push("concentration:"+l.id+":"+g.id);
  }
  for(const g of groups)if((used.get(g.id)||0n)>BigInt(g.capacity))violations.push("shared-capacity:"+g.id);
  for(const o of offers)if(perOffer.has(o.id)&&perOffer.get(o.id)>BigInt(o.capacity))violations.push("offer-capacity:"+o.id);
  const malformed=unknowns.some(x=>x==="invalid assignment"||x==="duplicate assignment");
  return {state:malformed?"UNKNOWN":violations.length?"FAIL":unknowns.length?"UNKNOWN":"PASS",violations,unknowns,costMinor:unknowns.length?null:cost.toString()};
}

function trial(){
  const checks=[],check=(n,ok)=>{if(!ok)throw Error("FAIL "+n);checks.push(n);};
  const q=(linehaul,low,high,minimum=0)=>({verified:true,currency:"TEST",linehaul,minimum,accessorial:20,failureCost:10,fuelTable:[[0,low],[400,high]]});
  const cheap=q(100,10,90),stable=q(130,10,15);
  check("linehaul ranking reverses at higher fuel index",quote(cheap,300)<quote(stable,300)&&quote(cheap,400)>quote(stable,400));
  check("minimum charge applies to contracted component",quote(q(50,10,10,100),300)===140n);
  check("unknown or malformed fuel table does not become zero",quote({...cheap,fuelTable:[[100,10],[100,20]]},300)===null&&quote({...cheap,fuelTable:[[400,10]]},300)===null);
  const lanes=[{id:"L1",demand:4,maxShareBps:7500},{id:"L2",demand:4,maxShareBps:7500}];
  const groups=[{id:"A",verified:true,capacity:8},{id:"B",verified:true,capacity:5},{id:"C",verified:true,capacity:8}];
  const o=(id,lane,group,price=stable)=>({id,lane,group,capacity:4,eligibility:"PASS",service:"PASS",quote:price});
  const offers=[o("a1","L1","A",cheap),o("a2","L2","A",cheap),o("b1","L1","B"),o("b2","L2","B"),o("b3","L1","B"),o("c1","L1","C"),o("c2","L2","C")];
  const a=(lane,offer,loads)=>({lane,offer,loads});
  const normal=[a("L1","a1",3),a("L1","b1",1),a("L2","a2",3),a("L2","b2",1)];
  const scenario={fuel:300,currency:"TEST",failedGroups:[]};
  const run=x=>allocation({lanes,groups,offers,assignments:normal,scenario,...x});
  check("normal allocation satisfies demand, shares and capacity",run({}).state==="PASS");
  check("unqualified cheapest offer is not eligible",run({offers:offers.map(x=>x.id==="a1"?{...x,eligibility:"FAIL"}:x)}).state==="FAIL");
  check("missing compliance evidence is unknown",run({offers:offers.map(x=>x.id==="a1"?{...x,eligibility:"UNKNOWN"}:x)}).state==="UNKNOWN");
  check("service constraint cannot be bought off by cheap rate",run({offers:offers.map(x=>x.id==="a1"?{...x,service:"FAIL"}:x)}).state==="FAIL");
  check("currency mismatch blocks cost comparison",run({offers:offers.map(x=>x.id==="a1"?{...x,quote:{...x.quote,currency:"OTHER"}}:x)}).state==="UNKNOWN");
  check("underallocation fails coverage",run({assignments:normal.slice(0,3)}).violations.includes("demand:L2"));
  const sameFleet=[a("L1","b1",2),a("L1","b3",2),a("L2","a2",3),a("L2","b2",1)];
  check("two carrier IDs sharing fleet do not satisfy diversification",run({assignments:sameFleet}).violations.includes("concentration:L1:B"));
  const outage={...scenario,failedGroups:["A"]};
  const backup=[a("L1","b1",3),a("L1","c1",1),a("L2","b2",3),a("L2","c2",1)];
  check("individually feasible backups can overbook shared fleet across lanes",run({assignments:backup,scenario:outage}).violations.includes("shared-capacity:B"));
  const feasible=[a("L1","b1",2),a("L1","c1",2),a("L2","b2",3),a("L2","c2",1)];
  check("independent backup capacity can cover same outage without overbooking",run({assignments:feasible,scenario:outage}).state==="PASS");
  check("normal plan is not valid after its primary fleet fails",run({scenario:outage}).state==="FAIL");
  check("duplicate assignment evidence stays unknown",run({assignments:[...normal,normal[0]]}).state==="UNKNOWN");
  check("unknown shared capacity is not assumed available",run({groups:groups.map(x=>x.id==="B"?{...x,verified:false}:x)}).state==="UNKNOWN");
  check("per-offer capacity independently enforced",run({offers:offers.map(x=>x.id==="a1"?{...x,capacity:2}:x)}).violations.includes("offer-capacity:a1"));
  return {passed:checks.length,checks,scope:"synthetic fixed assignments, exact integer minor-unit quote contract, supplied fleet identities and capacity; no optimization, contract award or live carrier verification"};
}

console.log(JSON.stringify(trial(),null,2));
