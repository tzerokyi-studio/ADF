function assess({required,baseline,canary,complete}){
  const unknown=reason=>({state:"UNKNOWN",reason});
  if(!Array.isArray(required)||!required.length||required.some(x=>typeof x!=="string"||!x)||new Set(required).size!==required.length)return unknown("inventory");
  const valid=x=>Number.isSafeInteger(x)&&x>=0;
  const index=rows=>{
    if(!Array.isArray(rows))return null;
    const m=new Map();
    for(const r of rows){
      if(!r||!required.includes(r.id)||m.has(r.id)||!valid(r.total)||!valid(r.errors)||r.errors>r.total)return null;
      m.set(r.id,{n:BigInt(r.errors),d:BigInt(r.total)});
    }
    return m;
  };
  const b=index(baseline),c=index(canary);
  if(!b||!c)return unknown("invalid observation");
  const results=[];
  for(const id of required){
    const x=b.get(id),y=c.get(id);
    if(!x||!y||!x.d||!y.d){results.push({id,state:"UNKNOWN"});continue;}
    const diff=y.n*x.d-x.n*y.d;
    results.push({id,state:diff>0n?"WORSE":diff<0n?"BETTER":"SAME"});
  }
  const sum=m=>[...m.values()].reduce((a,r)=>({n:a.n+r.n,d:a.d+r.d}),{n:0n,d:0n});
  const totalB=sum(b),totalC=sum(c);
  const enough=complete===true&&b.size===required.length&&c.size===required.length&&totalB.d>0n&&totalC.d>0n;
  const diff=totalC.n*totalB.d-totalB.n*totalC.d;
  const aggregate=enough?(diff>0n?"WORSE":diff<0n?"BETTER":"SAME"):"UNKNOWN";
  return {state:results.some(r=>r.state==="WORSE")?"WORSE_OBSERVED":!enough||results.some(r=>r.state==="UNKNOWN")?"UNKNOWN":"NO_OBSERVED_COHORT_WORSENING",aggregate,results,baseline:{errors:totalB.n.toString(),total:totalB.d.toString()},canary:{errors:totalC.n.toString(),total:totalC.d.toString()}};
}

function trial(){
 const checks=[],check=(n,ok)=>{if(!ok)throw Error("FAIL "+n);checks.push(n);};
 const r=(id,errors,total)=>({id,errors,total});
 const base={required:["light","heavy"],baseline:[r("light",1,10),r("heavy",45,90)],canary:[r("light",18,90),r("heavy",6,10)],complete:true};
 const run=x=>assess({...base,...x});
 let a=run({});
 check("Simpson reversal: aggregate error rate falls while every cohort worsens",a.aggregate==="BETTER"&&a.results.every(x=>x.state==="WORSE")&&a.state==="WORSE_OBSERVED");
 check("pooled counts are correct",a.baseline.errors==="46"&&a.canary.errors==="24"&&a.baseline.total==="100"&&a.canary.total==="100");
 a=run({baseline:[r("light",1,1000),r("heavy",0,1)],canary:[r("light",0,1000),r("heavy",1,1)]});
 check("rare cohort failure can be hidden by unchanged aggregate",a.aggregate==="SAME"&&a.state==="WORSE_OBSERVED");
 check("zero traffic is not evidence of zero error rate",run({canary:[r("light",0,0),r("heavy",45,90)]}).state==="UNKNOWN");
 check("missing cohort does not imply success",run({canary:[r("heavy",45,90)]}).state==="UNKNOWN");
 check("known observed worsening survives missing cohort",run({canary:[r("light",2,10)]}).state==="WORSE_OBSERVED");
 check("partial coverage prevents aggregate verdict",run({complete:false}).aggregate==="UNKNOWN");
 check("unknown complete coverage does not erase known per-cohort worsening",run({complete:false}).state==="WORSE_OBSERVED");
 check("duplicate rows rejected",run({canary:[...base.canary,base.canary[0]]}).state==="UNKNOWN");
 check("unrecognized cohort rejected rather than silently omitted",run({canary:[...base.canary,r("other",0,1)]}).state==="UNKNOWN");
 check("invalid numerator rejected",run({canary:[r("light",11,10),base.canary[1]]}).state==="UNKNOWN");
 check("independently observed zero errors with positive denominator is comparable",run({baseline:[r("light",0,10),r("heavy",0,10)],canary:[r("light",0,20),r("heavy",0,20)]}).state==="NO_OBSERVED_COHORT_WORSENING");
 check("equal rates despite different population sizes",run({baseline:[r("light",1,10),r("heavy",2,10)],canary:[r("light",2,20),r("heavy",4,20)]}).results.every(x=>x.state==="SAME"));
 const big=Number.MAX_SAFE_INTEGER;
 a=run({baseline:[r("light",big-2,big),r("heavy",0,1)],canary:[r("light",big-1,big),r("heavy",0,1)]});
 check("exact integer products detect tiny rate change",a.results[0].state==="WORSE");
 check("different cohort order does not change result",JSON.stringify(run({canary:[...base.canary].reverse()}))===JSON.stringify(run({})));
 check("missing required inventory is unknown",run({required:[]}).state==="UNKNOWN");
 return {passed:checks.length,checks,illustration:run({}),scope:"synthetic disjoint comparable cohort counts; descriptive observed proportions, no statistical inference or rollout authority"};
}

console.log(JSON.stringify(trial(),null,2));
