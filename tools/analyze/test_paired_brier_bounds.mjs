import { pairedBrierBounds } from "./paired_brier_bounds.mjs";

function trial(pairedBrierBounds){
  const checks=[],check=(name,ok)=>{if(!ok)throw Error("FAIL "+name);checks.push(name);};
  const r=(id,a,b,outcome)=>({id,a,b,outcome});
  let v=pairedBrierBounds([r("x",9000,8000,1),r("y",5000,5000,null)]);
  check("unresolved identical forecasts cancel exactly",v.lower==="-3000000"&&v.upper===v.lower&&v.state==="A_LOWER"&&v.denominator==="200000000");
  v=pairedBrierBounds([r("x",10000,0,null)]);
  check("shared unresolved outcome can reverse preference",v.lower==="-100000000"&&v.upper==="100000000"&&v.state==="UNDETERMINED");
  v=pairedBrierBounds([r("x",10000,0,1),r("y",6000,5000,null)]);
  check("known lead survives every missing outcome",v.state==="A_LOWER"&&BigInt(v.upper)<0n);
  check("opposite known lead",pairedBrierBounds([r("x",0,10000,1)]).state==="B_LOWER");
  check("exact equality with missing outcomes",pairedBrierBounds([r("x",5000,5000,null)]).state==="EQUAL");
  check("possible tie is not strict win",pairedBrierBounds([r("x",10000,0,1),r("y",10000,0,null)]).state==="UNDETERMINED");
  check("big integer exactness",pairedBrierBounds([r("x",Number.MAX_SAFE_INTEGER,Number.MAX_SAFE_INTEGER-1,1)],Number.MAX_SAFE_INTEGER).lower==="-1");
  for(const [name,rows] of [["empty",[]],["duplicate",[r("x",0,0,1),r("x",0,0,0)]],["bad outcome",[r("x",0,0,2)]],["out of bounds",[r("x",10001,0,1)]],["missing forecast",[r("x",null,0,1)]]]){
    let refused=false;try{pairedBrierBounds(rows);}catch{refused=true;}check(name+" rejected",refused);
  }
  let exhaustive=0;
  for(const a of [0,1,2])for(const b of [0,1,2])for(const c of [0,1,2])for(const d of [0,1,2])for(const x of [0,1,null])for(const y of [0,1,null]){
    const rows=[r("x",a,b,x),r("y",c,d,y)];
    const values=[];
    for(const i of [0,1])for(const j of [0,1]){
      if((x!==null&&x!==i)||(y!==null&&y!==j))continue;
      values.push((a-2*i)**2+(c-2*j)**2-((b-2*i)**2+(d-2*j)**2));
    }
    const out=pairedBrierBounds(rows,2);
    if(Number(out.lower)!==Math.min(...values)||Number(out.upper)!==Math.max(...values)||out.denominator!=="8")throw Error("oracle mismatch");
    exhaustive++;
  }
  check("exhaustive independent completion oracle",exhaustive===729);
  return {passed:checks.length,exhaustive,checks};
}

console.log(JSON.stringify(trial(pairedBrierBounds),null,2));
