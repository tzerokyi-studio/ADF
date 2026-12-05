export function pairedBrierBounds(rows, scale=10000){
  if(!Number.isSafeInteger(scale)||scale<=0||!Array.isArray(rows)||!rows.length)throw new Error("invalid scale or population");
  const S=BigInt(scale),seen=new Set();
  let lower=0n,upper=0n,missing=0;
  const sq=x=>x*x;
  for(const r of rows){
    if(!r||typeof r.id!=="string"||!r.id||seen.has(r.id)||!Number.isSafeInteger(r.a)||!Number.isSafeInteger(r.b)||r.a<0||r.a>scale||r.b<0||r.b>scale||![0,1,null].includes(r.outcome))throw new Error("invalid row");
    seen.add(r.id);
    const a=BigInt(r.a),b=BigInt(r.b);
    const d0=sq(a)-sq(b),d1=sq(a-S)-sq(b-S);
    if(r.outcome===null){missing++;lower+=d0<d1?d0:d1;upper+=d0>d1?d0:d1;}
    else{const d=r.outcome===0?d0:d1;lower+=d;upper+=d;}
  }
  const denominator=BigInt(rows.length)*S*S;
  return {lower:lower.toString(),upper:upper.toString(),denominator:denominator.toString(),missing,state:upper<0n?"A_LOWER":lower>0n?"B_LOWER":lower===0n&&upper===0n?"EQUAL":"UNDETERMINED"};
}
