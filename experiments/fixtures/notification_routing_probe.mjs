function plan({events,rules,history}){
  const byOccurrence=new Map(),unresolved=[],suppressed=[],out=[];
  const keyOf=e=>JSON.stringify([e.scope,e.subject,e.occurrence]);
  for(const e of events){
    if(!e||!e.scope||!e.subject||!e.occurrence||!Number.isSafeInteger(e.revision)||e.revision<0||!["open","resolved"].includes(e.state)||!e.owner||!e.severity){unresolved.push({reason:"identity_or_state"});continue;}
    const key=keyOf(e),g=byOccurrence.get(key)||[];
    g.push(e);byOccurrence.set(key,g);
  }
  for(const [key,g] of byOccurrence){
    const max=Math.max(...g.map(e=>e.revision));
    const latest=g.filter(e=>e.revision===max),e=latest[0];
    if(latest.some(x=>x.state!==e.state||x.owner!==e.owner||x.severity!==e.severity)){unresolved.push({key,reason:"conflicting_revision"});continue;}
    const matching=rules.filter(r=>r.scope===e.scope&&r.owner===e.owner&&r.severity===e.severity);
    const rule=matching.length===1?matching[0]:null;
    if(!rule||!["interrupt","digest","log"].includes(rule.mode)||!rule.channel||rule.authorized!==true){unresolved.push({key,reason:"route_unknown"});continue;}
    const past=history.filter(h=>h.key===key);
    if(past.some(h=>h.revision>max)){suppressed.push({key,reason:"stale_revision"});continue;}
    if(past.some(h=>h.revision===max&&h.state!==e.state)){unresolved.push({key,reason:"history_conflict"});continue;}
    if(e.state==="resolved"){out.push({key,revision:max,state:"resolved",mode:"reconcile_pending",owner:e.owner});continue;}
    const sameRevision=past.filter(h=>h.revision===max);
    if(sameRevision.some(h=>!["confirmed","pending","unknown","rejected"].includes(h.delivery)||h.owner!==e.owner)){unresolved.push({key,reason:"history_or_owner_conflict"});continue;}
    if(sameRevision.some(h=>h.delivery==="unknown"||h.delivery==="pending")){unresolved.push({key,reason:"reconcile_before_retry"});continue;}
    if(sameRevision.some(h=>h.delivery==="confirmed"&&h.channel!==rule.channel)){suppressed.push({key,reason:"already_delivered_other_route"});continue;}
    const current=sameRevision.filter(h=>h.channel===rule.channel);
    if(current.some(h=>h.delivery==="confirmed")){suppressed.push({key,reason:"already_delivered"});continue;}
    if(current.some(h=>h.delivery==="unknown"||h.delivery==="pending")){unresolved.push({key,reason:"reconcile_before_retry"});continue;}
    if(current.some(h=>h.delivery==="rejected")){
      if(rule.fallback?.authorized!==true||!rule.fallback.channel||rule.fallback.channel===rule.channel){unresolved.push({key,reason:"rejected_no_authorized_fallback"});continue;}
      const f=past.filter(h=>h.revision===max&&h.channel===rule.fallback.channel&&h.owner===e.owner);
      if(f.some(h=>h.delivery==="confirmed")){suppressed.push({key,reason:"fallback_already_delivered"});continue;}
      if(f.length){unresolved.push({key,reason:"fallback_unresolved"});continue;}
      out.push({key,revision:max,state:e.state,mode:rule.mode,channel:rule.fallback.channel,owner:e.owner});continue;
    }
    out.push({key,revision:max,state:e.state,mode:rule.mode,channel:rule.channel,owner:e.owner});
  }
  return {out,unresolved,suppressed};
}

function trial(){
  const checks=[],check=(name,ok)=>{if(!ok)throw Error("FAIL "+name);checks.push(name);};
  const e={scope:"repo-a",subject:"ci-main",occurrence:"run-1",revision:1,state:"open",owner:"build",severity:"critical",source:"github"};
  const rule={scope:"repo-a",owner:"build",severity:"critical",mode:"interrupt",channel:"desktop",authorized:true,fallback:{channel:"mail",authorized:true}};
  const run=x=>plan({events:[e],rules:[rule],history:[],...x});
  const k=JSON.stringify([e.scope,e.subject,e.occurrence]);
  const h={key:k,revision:1,state:"open",owner:"build",channel:"desktop",delivery:"confirmed"};
  let a=run({events:[e,{...e,source:"local-hook"},{...e,source:"linear"}]});
  check("three source reports of one occurrence yield one planned notification",a.out.length===1);
  a=run({events:[e,{...e,occurrence:"run-2"}],history:[h]});
  check("new occurrence of same symptom is not suppressed",a.out.length===1&&a.out[0].key.includes("run-2"));
  a=run({events:[e,{...e,scope:"repo-b"}],rules:[rule,{...rule,scope:"repo-b"}]});
  check("same occurrence label in different scope remains separate",a.out.length===2);
  check("same revision conflicting state stays unresolved",run({events:[e,{...e,state:"resolved"}]}).unresolved[0].reason==="conflicting_revision");
  check("missing causal identity not guessed from text",run({events:[{...e,occurrence:null}]}).unresolved.length===1);
  a=run({events:[e,{...e,revision:2,state:"resolved"}]});
  check("newer resolution reconciles pending alert rather than emitting stale open",a.out.length===1&&a.out[0].mode==="reconcile_pending");
  check("out-of-order old revision suppressed",run({history:[{...h,revision:2,state:"resolved"}]}).suppressed[0].reason==="stale_revision");
  check("confirmed delivery suppresses repeat",run({history:[h]}).suppressed[0].reason==="already_delivered");
  check("unknown primary outcome requires reconciliation not fallback",run({history:[{...h,delivery:"unknown"}]}).unresolved[0].reason==="reconcile_before_retry");
  check("pending primary outcome requires reconciliation",run({history:[{...h,delivery:"pending"}]}).out.length===0);
  check("confirmed rejection can use separately authorized fallback",run({history:[{...h,delivery:"rejected"}]}).out[0].channel==="mail");
  check("unauthorized fallback not used",run({history:[{...h,delivery:"rejected"}],rules:[{...rule,fallback:{channel:"mail",authorized:false}}]}).out.length===0);
  check("confirmed fallback prevents repeat",run({history:[{...h,delivery:"rejected"},{...h,channel:"mail"}]}).suppressed[0].reason==="already_delivered_other_route");
  check("unknown fallback outcome cannot trigger another send",run({history:[{...h,delivery:"rejected"},{...h,channel:"mail",delivery:"unknown"}]}).out.length===0);
  check("unapproved channel remains unresolved",run({rules:[{...rule,authorized:false}]}).unresolved.length===1);
  check("missing severity policy does not assume interruption",run({events:[{...e,severity:"medium"}]}).out.length===0);
  check("owner policy can choose digest",run({rules:[{...rule,mode:"digest"}]}).out[0].mode==="digest");
  check("new revision severity escalation is not suppressed by old delivery",run({events:[{...e,revision:2}],history:[h]}).out.length===1);
  check("conflicting route rules do not silently select first",run({rules:[rule,{...rule,channel:"other"}]}).unresolved.length===1);
  check("route change with unknown prior delivery cannot silently resend",run({history:[{...h,delivery:"unknown"}],rules:[{...rule,channel:"chat"}]}).unresolved[0].reason==="reconcile_before_retry");
  check("route change after confirmed delivery does not duplicate same revision",run({history:[h],rules:[{...rule,channel:"chat"}]}).suppressed[0].reason==="already_delivered_other_route");
  check("owner conflict in prior delivery is unresolved",run({history:[{...h,owner:"other"}]}).unresolved[0].reason==="history_or_owner_conflict");
  check("unknown receipt vocabulary cannot authorize new delivery",run({history:[{...h,delivery:"unrecognized"}]}).out.length===0);
  return {passed:checks.length,checks,scope:"synthetic trusted causal identities and owner routes; no actual notification, provider receipt or policy authentication"};
}

console.log(JSON.stringify(trial(),null,2));
