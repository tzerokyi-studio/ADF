function trial(){
  const checks=[],check=(n,ok)=>{if(!ok)throw Error("FAIL "+n);checks.push(n)};
  const expected=["a","b","c","d"],deadline=20;
  const baseline=[["a","success",10],["b","success",10],["c","success",10],["d","success",10]];
  const candidate=[["a","success",1],["b","success",1],["c","timeout",20],["d","timeout",20]];
  const inspect=rows=>{
    if(rows.length!==expected.length||new Set(rows.map(r=>r[0])).size!==expected.length||!expected.every(id=>rows.some(r=>r[0]===id)))return {state:"UNKNOWN"};
    if(rows.some(([id,state,t])=>!["success","timeout","failed"].includes(state)||!Number.isSafeInteger(t)||t<0||t>deadline||(state==="timeout"&&t!==deadline)))return {state:"UNKNOWN"};
    const successes=rows.filter(r=>r[1]==="success");
    return {state:"OBSERVED",count:rows.length,successes:successes.length,successOnlyMean:successes.length?successes.reduce((s,r)=>s+r[2],0)/successes.length:null,
      cappedLossSum:rows.reduce((s,r)=>s+(r[1]==="success"?r[2]:deadline),0)};
  };
  const a=inspect(baseline),b=inspect(candidate);
  check("success-only mean falsely favors candidate",b.successOnlyMean<a.successOnlyMean);
  check("full task completion regresses",b.successes<a.successes);
  check("declared deadline-penalized loss reverses comparison",b.cappedLossSum===42&&a.cappedLossSum===40);
  check("missing failed tasks is unknown",inspect(candidate.slice(0,2)).state==="UNKNOWN");
  check("duplicate task cannot stand in for missing task",inspect([candidate[0],candidate[1],candidate[2],candidate[2]]).state==="UNKNOWN");
  check("all failed has no success mean",inspect(expected.map(id=>[id,"timeout",20])).successOnlyMean===null);
  check("early failure is not a fast success",inspect(expected.map(id=>[id,"failed",1])).cappedLossSum===80);
  check("retry wall time measured from task start",inspect([["a","success",15],...baseline.slice(1)]).cappedLossSum===45);
  check("inconsistent timeout is unknown",inspect([["a","timeout",3],...baseline.slice(1)]).state==="UNKNOWN");
  return {passed:checks.length,checks,baseline:a,candidate:b};
}
console.log(JSON.stringify(trial(),null,2));
