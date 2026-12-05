function bill({period,wh,tariff,history}){
  const integer=x=>Number.isSafeInteger(x)&&x>=0;
  const unknown=reason=>({state:"UNKNOWN",reason});
  if(!Number.isSafeInteger(period)||period<0||!tariff||!Array.isArray(tariff.rateKeys)||!tariff.rateKeys.length||!Array.isArray(wh)||wh.length!==tariff.rateKeys.length||wh.some(x=>!integer(x)))return unknown("interval coverage or value");
  if(typeof tariff.currency!=="string"||!tariff.currency||!integer(tariff.demandRate)||!integer(tariff.lookback)||tariff.lookback>120||!integer(tariff.ratchetBps)||tariff.ratchetBps>10000||(tariff.ratchetBps>0&&(tariff.lookback===0||period<tariff.lookback)))return unknown("tariff contract");
  if(!tariff.rates||tariff.rateKeys.some(k=>typeof k!=="string"||!Object.hasOwn(tariff.rates,k)||!integer(tariff.rates[k])))return unknown("rate coverage");
  if(!Array.isArray(history))return unknown("history");
  const prior=new Map();
  for(const r of history){
    if(!r||!Number.isSafeInteger(r.period)||!integer(r.measuredPeakW)||r.period>=period||prior.has(r.period))return unknown("invalid or duplicate peak history");
    prior.set(r.period,BigInt(r.measuredPeakW));
  }
  let priorPeak=0n;
  if(tariff.ratchetBps>0)for(let m=period-tariff.lookback;m<period;m++){
    if(!prior.has(m))return unknown("missing ratchet history");
    if(prior.get(m)>priorPeak)priorPeak=prior.get(m);
  }
  let totalWh=0n,peakW=0n,energyNum=0n;
  const peaks=[];
  for(let i=0;i<wh.length;i++){
    const e=BigInt(wh[i]),w=e*4n;
    totalWh+=e;
    energyNum+=e*BigInt(tariff.rates[tariff.rateKeys[i]])*10000n;
    if(w>peakW){peakW=w;peaks.length=0;peaks.push(i);}
    else if(w===peakW)peaks.push(i);
  }
  const floorWNum=priorPeak*BigInt(tariff.ratchetBps);
  const measuredWNum=peakW*10000n;
  const billedWNum=measuredWNum>floorWNum?measuredWNum:floorWNum;
  const demandNum=billedWNum*BigInt(tariff.demandRate);
  return {state:"MODELED",currency:tariff.currency,totalWh:totalWh.toString(),measuredPeakW:peakW.toString(),peakSlots:peaks,priorPeakW:priorPeak.toString(),ratchetFloorWNum:floorWNum.toString(),billedWNum:billedWNum.toString(),wDenominator:"10000",energyNum:energyNum.toString(),demandNum:demandNum.toString(),totalNum:(energyNum+demandNum).toString(),moneyDenominator:"10000000"};
}

function compare({period,baseline,candidate,tariff,history,sameWork}){
  const a=bill({period,wh:baseline,tariff,history}),b=bill({period,wh:candidate,tariff,history});
  if(a.state!=="MODELED"||b.state!=="MODELED")return {state:"UNKNOWN",baseline:a,candidate:b};
  if(sameWork!==true||a.totalWh!==b.totalWh)return {state:"NONCOMPARABLE",baseline:a,candidate:b};
  return {state:"MODELED_COMPARISON",baseline:a,candidate:b,savingsNum:(BigInt(a.totalNum)-BigInt(b.totalNum)).toString(),moneyDenominator:a.moneyDenominator};
}

function trial(){
  const checks=[];
  const check=(name,ok)=>{if(!ok)throw Error("FAIL "+name);checks.push(name);};
  const tariff={currency:"TEST",rateKeys:["off","on","on","off"],rates:{off:10,on:30},demandRate:1500,ratchetBps:0,lookback:0};
  const base={period:12,wh:[1000,2000,1000,1000],tariff,history:[]};
  const run=x=>bill({...base,...x});
  let a=run({});
  check("15-minute energy converts to average power, not instantaneous peak",a.measuredPeakW==="8000"&&a.totalWh==="5000");
  check("energy charge uses each interval's rate",a.energyNum==="1100000000");
  check("demand charge uses maximum average power",a.demandNum==="120000000000");
  check("total exact minor-unit rational",a.totalNum==="121100000000"&&a.moneyDenominator==="10000000");
  a=run({wh:[1000,2000,2000,1000]});
  check("all tied peak intervals retained",String(a.peakSlots)==="1,2");
  a=run({wh:[0,0,0,0]});
  check("zero import is observed zero, not missing",a.state==="MODELED"&&a.totalNum==="0");
  for(const [name,x] of [["missing interval",{wh:[1000,2000,1000]}],["negative import",{wh:[1000,-1,1000,1000]}],["missing rate",{tariff:{...tariff,rates:{off:10}}}],["invalid ratchet",{tariff:{...tariff,ratchetBps:10001}}],["noninteger reading",{wh:[1.5,2000,1000,1000]}]]){
    check(name+" stays unknown",run(x).state==="UNKNOWN");
  }
  const ratchet={...tariff,ratchetBps:8000,lookback:11};
  const history=Array.from({length:11},(_,i)=>({period:i+1,measuredPeakW:i===0?6000000:4000000}));
  const wh=[1000000,1000000,1000000,1000000];
  a=run({wh,tariff:ratchet,history});
  check("source 6 MW prior peak imposes 4.8 MW billing floor at 80%",a.measuredPeakW==="4000000"&&a.billedWNum==="48000000000");
  check("ratchet uses measured prior peak, not recursive billed demand",a.priorPeakW==="6000000");
  a=run({wh,tariff:{...ratchet,ratchetBps:6000},history});
  check("60% floor below current peak has no effect",a.billedWNum==="40000000000");
  a=run({period:13,wh,tariff:ratchet,history:[...history,{period:12,measuredPeakW:4000000}]});
  check("one-time peak expires when it exits lookback",a.billedWNum==="40000000000");
  a=run({wh,tariff:ratchet,history:history.slice(1)});
  check("missing historical peak cannot be treated as zero",a.state==="UNKNOWN");
  a=run({wh,tariff:ratchet,history:[...history,history[0]]});
  check("duplicate historical month cannot be silently overwritten",a.state==="UNKNOWN");
  a=run({wh,tariff:ratchet,history:[...history,{period:12,measuredPeakW:9000000}]});
  check("current or future record cannot leak into historical floor",a.state==="UNKNOWN");
  a=run({wh:[1000000,1500000,1000000,1000000],tariff:ratchet,history});
  check("current measured peak supersedes ratchet floor",a.billedWNum==="60000000000");
  const compareBase={period:12,baseline:[1000,2000,1000,1000],candidate:[3000,0,1000,1000],tariff,history:[],sameWork:true};
  let b=compare(compareBase);
  check("off-peak shifting can lower energy charge but raise total bill",BigInt(b.candidate.energyNum)<BigInt(b.baseline.energyNum)&&BigInt(b.savingsNum)<0n);
  b=compare({...compareBase,candidate:[1500,1500,1000,1000]});
  check("peak shaving on same energy volume can lower total",BigInt(b.savingsNum)>0n&&b.candidate.measuredPeakW==="6000");
  check("same volume alone cannot prove equivalent work",compare({...compareBase,sameWork:false}).state==="NONCOMPARABLE");
  check("changed total import is outside this equal-volume comparison",compare({...compareBase,candidate:[1000,1000,1000,1000]}).state==="NONCOMPARABLE");
  const flat={...tariff,ratchetBps:8000,lookback:1};
  b=compare({...compareBase,tariff:flat,history:[{period:11,measuredPeakW:15000}],candidate:[1500,1500,1000,1000]});
  check("lower measured peak does not reduce demand charge below binding floor",b.baseline.demandNum===b.candidate.demandNum&&b.candidate.measuredPeakW==="6000");
  const meterA=[2000,0],meterB=[0,2000];
  const sumSitePeaks=Math.max(...meterA)*4+Math.max(...meterB)*4;
  const coincidentPeak=Math.max(...meterA.map((v,i)=>(v+meterB[i])*4));
  check("sum of separate meter peaks is not the coincident portfolio peak",sumSitePeaks===16000&&coincidentPeak===8000);
  return {passed:checks.length,checks,illustration:{sourceRatchet:"6 MW historical, 4 MW current, 80% => 4.8 MW modeled billed demand",scope:"synthetic owner-supplied rates and complete toy interval population"}};
}

console.log(JSON.stringify(trial(),null,2));

function horizonTrial(){
  const tariff={currency:"TEST",rateKeys:["flat","flat","flat","flat"],rates:{flat:10},demandRate:1500,ratchetBps:8000,lookback:11};
  const start=Array.from({length:11},(_,i)=>({period:i+1,measuredPeakW:4000000}));
  const normal=[1000000,1000000,1000000,1000000],spike=[1500000,500000,1000000,1000000];
  const paths=[];
  for(const first of [normal,spike]){
    let history=[...start],rows=[];
    for(let period=12;period<=24;period++){
      const r=bill({period,wh:period===12?first:normal,tariff,history});
      if(r.state!=="MODELED")throw Error("unexpected incomplete fixture");
      rows.push(r);
      history.push({period,measuredPeakW:Number(r.measuredPeakW)});
    }
    paths.push(rows);
  }
  const [base,alternative]=paths,checks=[];
  const check=(name,ok)=>{if(!ok)throw Error("FAIL "+name);checks.push(name);};
  check("both paths deliver same modeled energy each month",base.every((x,i)=>x.totalWh===alternative[i].totalWh));
  check("one spike changes future billing despite identical future physical loads",base[1].measuredPeakW===alternative[1].measuredPeakW&&BigInt(alternative[1].demandNum)>BigInt(base[1].demandNum));
  const carried=base.slice(1).filter((x,i)=>BigInt(alternative[i+1].demandNum)>BigInt(x.demandNum)).length;
  check("exactly eleven subsequent modeled periods retain the floor",carried===11);
  check("twelfth subsequent period clears the historical spike",alternative[12].demandNum===base[12].demandNum);
  const firstDelta=BigInt(alternative[0].totalNum)-BigInt(base[0].totalNum);
  const futureDelta=alternative.slice(1).reduce((sum,x,i)=>sum+BigInt(x.totalNum)-BigInt(base[i+1].totalNum),0n);
  check("first-period-only evaluation misses accumulated later charge",futureDelta>firstDelta&&futureDelta>0n);
  return {passed:checks.length,checks,carriedPeriods:carried,firstDeltaMinor:(firstDelta/10000000n).toString(),futureDeltaMinor:(futureDelta/10000000n).toString(),currency:"TEST",scope:"13 synthetic periods, identical tariff and future interval data; not an actual monthly bill"};
}

console.log(JSON.stringify(horizonTrial(),null,2));
