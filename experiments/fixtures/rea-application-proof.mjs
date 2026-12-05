import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { readFileSync,writeFileSync,mkdirSync,cpSync } from 'node:fs';

const rea = '/opt/provider/node_modules/.bin/rea';
const archive = '/opt/proof/app.asar';
const app = '/opt/proof/app';
const digest = createHash('sha256').update(readFileSync(archive)).digest('hex');
function run(args,label,expectSuccess=true) {
  const p=spawnSync(rea,[...args,'--json'],{encoding:'utf8',timeout:150000,maxBuffer:32*1024*1024});
  if(p.error || (p.status===0)!==expectSuccess) {
    console.error('REA_APPLICATION_FAILURE',JSON.stringify({args,status:p.status,signal:p.signal,error:String(p.error||''),stdout:p.stdout,stderr:p.stderr}));
    throw new Error(label);
  }
  const e=JSON.parse(p.stdout);
  console.log('REA_APPLICATION_RECORD',label,JSON.stringify(e));
  return e;
}
function evidence(e) {
  assert.match(e.evidence_id,/^ev_[0-9a-f]{64}$/);
  assert.ok(e.normalized_result);
  return e.normalized_result;
}
function inspect(result) {
  assert.equal(result.statistics.parse_failures,0);
  assert.equal(result.statistics.parsed_javascript_files,3);
  assert.equal(result.summary.browser_windows,1);
  assert.equal(result.summary.preload_entrypoints,1);
  assert.equal(result.summary.context_bridge_apis,1);
  assert.equal(result.summary.ipc.main_handlers,1);
  assert.equal(result.summary.ipc.renderer_transmissions,1);
  assert.equal(result.summary.ipc.paired_renderer_transmissions,1);
  assert.equal(result.summary.ipc.ambiguous_renderer_transmissions,0);
  assert.ok(result.graph.nodes.some(x=>x.kind==='ipc-channel'));
  assert.ok(result.graph.nodes.some(x=>x.kind==='ipc-handler'));
}
if(process.argv[2]==='static') {
  const packed=run(['analyze-javascript-application',archive],'asar');
  const a=evidence(packed);
  assert.equal(a.format,'asar');
  assert.equal(a.root_artifact_sha256,digest);
  inspect(a);
  const unpacked=run(['analyze-javascript-application',app],'directory');
  const b=evidence(unpacked);
  assert.equal(b.format,'directory');
  inspect(b);
  assert.deepEqual(a.summary.ipc,b.summary.ipc);
  const request={application:packed,seed:{kind:'channel',value:'fixture:quote',match:'exact'},direction:'both'};
  writeFileSync('/tmp/trace.json',JSON.stringify(request));
  const traced=run(['trace-application-feature','/tmp/trace.json'],'trace');
  const trace=evidence(traced);
  assert.equal(trace.source_evidence_id,packed.evidence_id);
  assert.equal(trace.source_graph_id,a.graph.graph_id);
  assert.ok(trace.seed_matches.length>0 && trace.graph);
  assert.ok(trace.graph.nodes.some(x=>x.kind==='ipc-handler'));
  assert.ok(trace.graph.nodes.some(x=>x.kind==='ipc-channel'));
  assert.ok(trace.summary.inferred_facts>0);
  const tampered=structuredClone(request);
  tampered.application.evidence_id='ev_'+'0'.repeat(64);
  writeFileSync('/tmp/tampered.json',JSON.stringify(tampered));
  const invalid=run(['trace-application-feature','/tmp/tampered.json'],'tampered',false);
  assert.equal(invalid.code,'evidence_integrity_mismatch');
  const selected=run(['analyze-javascript-application',archive,'--source-path','package.json','--source-path','main.js'],'partial');
  const p=evidence(selected);
  assert.equal(p.root_artifact_sha256,digest);
  assert.deepEqual(p.source_selection.requested_paths,['package.json','main.js']);
  assert.ok(p.source_selection.unselected_files>0);
  assert.equal(p.graph.coverage.status,'partial');
  const absent=run(['analyze-javascript-application',archive,'--source-path','missing.js'],'missing-source',false);
  assert.equal(absent.code,'invalid_request');
  mkdirSync('/tmp/ambiguous');
  cpSync(app,'/tmp/ambiguous',{recursive:true});
  const main='/tmp/ambiguous/main.js';
  writeFileSync(main,readFileSync(main,'utf8')+'\nipcMain.handle(process.env.OTHER_CHANNEL,()=>0);\n');
  const ambiguity=evidence(run(['analyze-javascript-application','/tmp/ambiguous'],'ambiguous'));
  assert.equal(ambiguity.summary.ipc.paired_renderer_transmissions,0);
  assert.equal(ambiguity.summary.ipc.ambiguous_renderer_transmissions,1);
  console.log('REA_APPLICATION_STATIC_PASS',JSON.stringify({digest,asar:packed.evidence_id,directory:unpacked.evidence_id,trace:traced.evidence_id,partial:selected.evidence_id,negative_controls:3}));
} else if(process.argv[2]==='ready') {
  assert.ok(process.env.DISPLAY,'Xvfb did not provide DISPLAY');
  console.log('REA_APPLICATION_DISPLAY_READY',process.env.DISPLAY);
} else if(process.argv[2]==='live') {
  assert.ok(process.env.DISPLAY,'Xvfb did not provide DISPLAY');
  console.log('REA_APPLICATION_DISPLAY_READY',process.env.DISPLAY);
  const scenario={executable_path:'/opt/electron/electron',application_path:app+'/main.js',application_root:app,args:['--no-sandbox','--disable-dev-shm-usage','--disable-gpu'],actions:[{step_id:'quote',kind:'click',selector:'#run'},{step_id:'settle',kind:'wait',duration_ms:300}]};
  writeFileSync('/tmp/scenario.json',JSON.stringify(scenario));
  const captured=run(['capture-electron-scenario','/tmp/scenario.json'],'live');
  const result=evidence(captured);
  assert.equal(result.application.cleanup,'terminated-owned-process');
  assert.equal(result.application.electron_version,'44.7.0');
  assert.ok(result.actions.every(x=>x.status==='completed'));
  assert.equal(result.actions.length,2);
  assert.ok(result.windows.some(x=>x.title==='ADF fixture'));
  assert.ok(result.ipc.events.some(x=>x.kind==='main-handler-invocation'&&x.channel==='fixture:quote'));
  assert.equal(result.ipc.dropped,0);
  assert.ok(result.timeline.events.some(x=>x.kind==='window-lifecycle'&&x.event==='created'));
  function checkActiveScope(r) {
    assert.equal(r.coverage.status,'partial_attach');
    assert.equal(r.coverage.pre_capture_activity,'unavailable');
    assert.ok(r.coverage.observed_roles.includes('main'));
    assert.ok(r.coverage.observed_event_families.includes('ipc'));
    assert.ok(!r.coverage.unavailable_event_families.includes('ipc'));
    assert.ok(r.coverage.unavailable_event_families.includes('renderer-ipc'));
    assert.equal(r.retention.dropped_ipc,0);
    assert.equal(r.retention.dropped,0);
    const click=r.actions.find(x=>x.step_id==='quote');
    const window=r.windows.find(x=>x.window_id===click?.target);
    assert.ok(window && window.title==='ADF fixture' && window.visible && !window.destroyed);
    const calls=r.ipc.events.filter(x=>x.kind==='main-handler-invocation'&&x.channel==='fixture:quote');
    assert.equal(calls.length,1);
    assert.equal(calls[0].direction,'renderer-to-main');
    assert.equal(calls[0].sender,window.web_contents_id);
    assert.equal(calls[0].receiver,'main');
    assert.deepEqual(calls[0].argument_shapes,['number']);
    assert.equal(calls[0].result_shape,'number');
    assert.equal(calls[0].error,false);
  }
  checkActiveScope(result);
  for (const mutate of [
    r=>{r.coverage.status='hook_conflict';},
    r=>{r.ipc.events=[];},
    r=>{r.retention.dropped_ipc=1;},
    r=>{r.ipc.events[0].sender='unrelated-window';}
  ]) {
    const bad=structuredClone(result);
    mutate(bad);
    assert.throws(()=>checkActiveScope(bad),assert.AssertionError);
  }
  console.log('REA_APPLICATION_ACTIVE_SCOPE_CONTROLS_PASS',4);
  assert.equal(result.application.process_ownership,'provider-owned');
  assert.equal(result.application.application_path,app+'/main.js');
  assert.deepEqual(result.actions.map(x=>x.step_id),['quote','settle']);
  assert.ok(result.ipc.events.some(x=>x.kind==='main-handler-invocation'&&x.channel==='fixture:quote'&&!x.error));
  console.log('REA_APPLICATION_LIVE_PASS',JSON.stringify({evidence:captured.evidence_id,actions:result.actions.length,coverage:result.coverage.status,cleanup:result.application.cleanup}));
  const analyzed=run(['analyze-javascript-application',app],'live-static');
  const staticResult=evidence(analyzed);
  inspect(staticResult);
  const request={static_layers:[{role:'application',analysis:analyzed}],runtime_observations:[captured]};
  writeFileSync('/tmp/reconcile.json',JSON.stringify(request));
  const joined=run(['reconcile-javascript-runtime','/tmp/reconcile.json'],'reconciliation');
  const j=evidence(joined);
  assert.deepEqual([...j.evidence_links].sort(),[analyzed.evidence_id,captured.evidence_id].sort());
  assert.equal(j.static_layers.length,1);
  assert.equal(j.static_layers[0].graph_id,staticResult.graph.graph_id);
  assert.equal(j.static_layers[0].root_artifact_sha256,staticResult.root_artifact_sha256);
  assert.equal(j.runtime_captures.length,1);
  const cap=j.runtime_captures[0];
  assert.equal(cap.evidence_id,captured.evidence_id);
  assert.equal(cap.kind,'electron-active');
  assert.equal(cap.target_location,app+'/main.js');
  assert.equal(cap.scripts_complete_within_scope,false);
  assert.equal(cap.scripts,0);
  assert.equal(j.coverage.status,'partial');
  assert.equal(j.coverage.truncated,false);
  assert.equal(j.summary.runtime_targets,1);
  assert.equal(j.summary.static_loaded,0);
  assert.equal(j.summary.static_not_observed,0);
  assert.ok(j.summary.static_unknown>0);
  assert.ok(j.reconciliations.some(x=>x.entity_kind==='target'&&x.runtime_evidence_id===captured.evidence_id&&x.runtime_node_id===cap.target_node_id));
  const repeated=run(['reconcile-javascript-runtime','/tmp/reconcile.json'],'reconciliation-repeat');
  assert.equal(repeated.evidence_id,joined.evidence_id);
  assert.equal(evidence(repeated).reconciliation_id,j.reconciliation_id);
  console.log('REA_APPLICATION_RECONCILIATION_PASS',JSON.stringify({static:analyzed.evidence_id,active:captured.evidence_id,reconciliation:joined.evidence_id,coverage:j.coverage.status,unknown:j.summary.static_unknown}));
} else throw new Error('select static or live');
