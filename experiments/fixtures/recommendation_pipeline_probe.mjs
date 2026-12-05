function rank({candidates,hydrate,score,k,weights,categoryLimit,served,requestId,recordDelivery}){
  if(!Number.isSafeInteger(k)||k<0||!Number.isSafeInteger(categoryLimit)||categoryLimit<1||!requestId||!Array.isArray(weights)||!weights.length||weights.some(x=>!Number.isFinite(x)))throw Error("invalid contract");
  const groups=new Map(),excluded=[],unresolved=[],eligible=[];
  for(const c of candidates){
    if(!c||typeof c.id!=="string"||!c.id||typeof c.version!=="string"||!c.version){unresolved.push("invalid identity");continue;}
    const g=groups.get(c.id)||[];g.push(c);groups.set(c.id,g);
  }
  for(const [id,g] of groups){
    const c=g[0];
    if(g.some(x=>x.version!==c.version||x.blocked!==c.blocked)){unresolved.push(id);continue;}
    if(c.blocked===true||served.has(id)){excluded.push(id);continue;}
    if(c.blocked!==false){unresolved.push(id);continue;}
    let h;
    try{h=hydrate(c);}catch{unresolved.push(id);continue;}
    if(!h||h.id!==id||h.version!==c.version||typeof h.eligible!=="boolean"||typeof h.category!=="string"||!h.category){unresolved.push(id);continue;}
    if(!h.eligible){excluded.push(id);continue;}
    eligible.push({id,version:c.version,category:h.category});
  }
  const expected=new Map(eligible.map(x=>[x.id,x])),scored=new Map();
  let valid=true;
  if(eligible.length&&k>0){
    try{
      const out=score(eligible.map(x=>({...x})));
      if(!Array.isArray(out))valid=false;
      else for(const row of out){
        if(!row||!expected.has(row.id)||row.version!==expected.get(row.id).version||scored.has(row.id)||!Array.isArray(row.actions)||row.actions.length!==weights.length||row.actions.some(x=>!Number.isFinite(x)||x<0||x>1)){valid=false;break;}
        const value=row.actions.reduce((n,x,i)=>n+x*weights[i],0);
        if(!Number.isFinite(value)){valid=false;break;}
        scored.set(row.id,{...expected.get(row.id),value});
      }
    }catch{valid=false;}
    for(const c of eligible)if(!valid||!scored.has(c.id))unresolved.push(c.id);
  }
  const ordered=valid?[...scored.values()].sort((a,b)=>b.value-a.value||(a.id<b.id?-1:a.id>b.id?1:0)):[];
  const selected=[],counts=new Map();
  for(const c of ordered){if(selected.length>=k)break;const n=counts.get(c.category)||0;if(n>=categoryLimit)continue;selected.push(c.id);counts.set(c.category,n+1);}
  const result={selected,excluded,unresolved,complete:unresolved.length===0,delivery:"NOT_REQUESTED"};
  if(recordDelivery){
    try{const ack=recordDelivery({requestId,ids:[...selected]});result.delivery=ack===true?"CONFIRMED":ack===false?"REJECTED":"UNKNOWN";}catch{result.delivery="UNKNOWN";}
  }
  return result;
}

function trial(){
  let hydrated=[],scored=[],delivered=[];
  const c=(id,blocked=false,version="v1")=>({id,blocked,version});
  const meta={a:["x",true],b:["x",true],c:["y",true],d:["z",false],e:["z",true]};
  const values={a:[0.95,0.1],b:[0.9,0.0],c:[0.8,0.1],e:[0.7,0.0]};
  const defaults={candidates:[c("a"),c("b"),c("c"),c("d"),c("a"),c("e",true)],k:2,weights:[1,-1],categoryLimit:1,served:new Set(),requestId:"req-1",hydrate:x=>{hydrated.push(x.id);return {...x,category:meta[x.id][0],eligible:meta[x.id][1]};},score:xs=>{scored.push(...xs.map(x=>x.id));return xs.map(x=>({id:x.id,version:x.version,actions:values[x.id]})).reverse();},recordDelivery:x=>{delivered.push(x);return true;}};
  const run=x=>rank({...defaults,...x}),checks=[];
  const check=(name,ok)=>{if(!ok)throw Error("FAIL "+name);checks.push(name);};
  let a=run({});
  check("duplicate and cheap blocked candidate bypass hydration",hydrated.join(",")==="a,b,c,d");
  check("metadata-dependent filter precedes scorer",scored.join(",")==="a,b,c");
  check("reversed scorer results bind by ID and version",a.selected.join(",")==="b,c");
  check("category constraint survives weighted score ordering",a.selected.includes("c")&&!a.selected.includes("a"));
  check("delivery records selected ordered IDs only",delivered[0].ids.join(",")==="b,c"&&delivered[0].requestId==="req-1");
  a=run({weights:[1,0]});
  check("multi-action weights can alter ranking without invoking training",a.selected.join(",")==="a,c");
  a=run({categoryLimit:2});
  check("unconstrained ranking is distinguishable from constrained selection",a.selected.join(",")==="b,a");
  a=run({served:new Set(["b"])});
  check("already served candidate is excluded from next request",!a.selected.includes("b")&&a.excluded.includes("b"));
  a=run({candidates:[c("a"),c("a",false,"v2"),c("c")]});
  check("conflicting source versions remain unresolved",!a.complete&&a.unresolved.includes("a")&&a.selected.join(",")==="c");
  a=run({hydrate:x=>({...x,version:"stale",category:"x",eligible:true})});
  check("hydration version mismatch is not eligible",!a.complete&&a.selected.length===0);
  a=run({score:xs=>[{id:xs[0].id,version:xs[0].version,actions:[1,0]}]});
  check("partial scoring is explicitly incomplete",!a.complete&&a.unresolved.includes("b")&&a.selected.join(",")==="a");
  for(const [name,scorer] of [
    ["foreign score",xs=>[{id:"foreign",version:"v1",actions:[1,0]}]],
    ["duplicate score",xs=>[{id:"a",version:"v1",actions:[1,0]},{id:"a",version:"v1",actions:[1,0]}]],
    ["invalid probability",xs=>[{id:"a",version:"v1",actions:[2,0]}]],
    ["stale score",xs=>[{id:"a",version:"v2",actions:[1,0]}]],
    ["provider failure",xs=>{throw Error("offline");}]
  ]){a=run({score:scorer});check(name+" cannot establish a complete result",!a.complete&&a.selected.length===0);}
  a=run({recordDelivery:()=>{throw Error("ack lost");}});
  check("ambiguous delivery effect does not erase ranking or become confirmed",a.selected.join(",")==="b,c"&&a.delivery==="UNKNOWN");
  a=run({recordDelivery:undefined});
  check("ranking does not imply an impression or tracking grant",a.delivery==="NOT_REQUESTED");
  const beforeZero=scored.length;
  a=run({k:0});
  check("zero requested items does not call scorer",a.selected.length===0&&scored.length===beforeZero);
  const joint=(id,batch)=>batch.length===1?0.9:0.4;
  check("joint scoring counterexample invalidates item-only cache",joint("a",["a"])!==joint("a",["a","b"]));
  const isolated=batch=>batch.map(id=>({id,value:values[id][0]}));
  check("isolated fixture score is invariant under batch composition",isolated(["a"])[0].value===isolated(["b","a"])[1].value);
  a=run({categoryLimit:1,k:3});
  check("hard category cap can leave fewer than K results",a.selected.length===2);
  a=run({recordDelivery:()=>false});
  check("confirmed delivery-record rejection is not a successful side effect",a.delivery==="REJECTED"&&a.selected.join(",")==="b,c");
  return {passed:checks.length,checks,workComparison:{eagerDistinctCandidates:5,eligibleScored:3,scope:"synthetic same candidate set; not measured latency"}};
}

console.log(JSON.stringify(trial(), null, 2));
