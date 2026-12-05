import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {mkdirSync,writeFileSync,readFileSync,rmSync} from 'node:fs';
import {createHash} from 'node:crypto';

const rea='/opt/provider/node_modules/.bin/rea';
const work='/tmp/rea-evidence';
mkdirSync(work);
const path=n=>work+'/'+n;
const save=(n,v)=>{const p=path(n);writeFileSync(p,JSON.stringify(v));return p;};
const sha=p=>createHash('sha256').update(readFileSync(p)).digest('hex');
function run(args,label,success=true){
  const p=spawnSync(rea,[...args,'--json'],{encoding:'utf8',timeout:30000,maxBuffer:32*1024*1024});
  if(p.error||p.signal||(p.status===0)!==success){
    console.error('REA_EVIDENCE_FAILURE',JSON.stringify({args,status:p.status,signal:p.signal,error:String(p.error||''),stdout:p.stdout,stderr:p.stderr}));
    throw new Error(label);
  }
  const raw=JSON.parse(p.stdout);
  console.log('REA_EVIDENCE_DELIVERY',label,JSON.stringify({keys:Object.keys(raw),bundle:raw.evidence_bundle??null}));
  let e=raw;
  if(success && args.includes('--detail') && args[args.indexOf('--detail')+1]==='summary'){
    assert.ok(raw.summary && raw.evidence_bundle);
    assert.equal(raw.evidence_bundle.path,args[args.indexOf('--evidence_output')+1]);
    assert.ok(raw.evidence_bundle.bytes>0);
    e=raw.summary;
    assert.equal(e.operation,'inspect_analysis_view');
  }
  if(success)assert.match(e.evidence_id,/^ev_[0-9a-f]{64}$/);
  const record=success?{id:e.evidence_id,operation:e.operation,result:e.normalized_result}:e;
  const encoded=JSON.stringify(record);
  console.log('REA_EVIDENCE_RECORD',label,encoded.length<=12000?encoded:JSON.stringify({id:e.evidence_id,operation:e.operation,summary:e.normalized_result?.summary,coverage:e.normalized_result?.coverage,record_chars:encoded.length}));

  return e;
}
const dirs=['left','right'].map(path);
for(const d of dirs)mkdirSync(d);
writeFileSync(dirs[0]+'/parser.mjs','export default () => ({kind:"result",total:1,legacy:true});');
writeFileSync(dirs[0]+'/extra.mjs','export const legacyMarker = "old-only";');
writeFileSync(dirs[1]+'/parser.mjs','export default () => ({kind:"result",total:2,current:true});');
writeFileSync(dirs[1]+'/spare.mjs','export function spare(x){return x*3;}');
const bundle=path('left-bundle.json');
const summary=run(['analyze-javascript-application',dirs[0],'--detail','summary','--evidence_output',bundle],'summary');
const parent=summary.normalized_result.parent_evidence_id;
assert.notEqual(parent,summary.evidence_id);
const left=JSON.parse(readFileSync(bundle,'utf8')).records.find(x=>x.evidence_id===parent);
assert.ok(left);
assert.equal(left.operation,'analyze_javascript_application');
assert.equal(left.normalized_result.graph.coverage.status,'complete');
assert.equal(left.normalized_result.root_artifact_sha256,summary.normalized_result.summary.root_artifact_sha256);
const right=run(['analyze-javascript-application',dirs[1]],'right');
const partial=run(['analyze-javascript-application',dirs[1],'--source-path','parser.mjs'],'right-partial');
assert.equal(partial.normalized_result.graph.coverage.status,'partial');
assert.equal(partial.normalized_result.root_artifact_sha256,right.normalized_result.root_artifact_sha256);
const bundleHash=sha(bundle);
for(const d of dirs)rmSync(d,{recursive:true});
const file={kind:'evidence-file',path:bundle,evidence_id:parent};
const inline={kind:'inline',evidence:left};
const retained={kind:'retained-evidence',evidence_id:parent};
const view=(source,v,label,ok=true)=>run(['inspect-analysis-view',save('view.json',{source,view:v})],label,ok);
const simple={kind:'summary'};
const portable=view(file,simple,'portable-summary');
const direct=view(inline,simple,'inline-summary');
assert.deepEqual(portable.normalized_result,direct.normalized_result);
assert.equal(portable.normalized_result.parent_evidence_id,parent);
assert.equal(portable.normalized_result.artifact.sha256,left.normalized_result.root_artifact_sha256);
const ids=[];
let offset=0;
for(let i=0;i<20;i++){
  const v=view(file,{kind:'page',collection:'modules',offset,limit:1},'page-'+offset).normalized_result;
  assert.equal(v.parent_evidence_id,parent);
  ids.push(...v.items.map(x=>x.node_id));
  if(v.coverage.exhausted){assert.equal(v.coverage.next_offset,null);assert.equal(ids.length,v.coverage.total);break;}
  assert.equal(v.coverage.next_offset,offset+1);
  offset=v.coverage.next_offset;
  assert.ok(i<19,'page budget exceeded');
}
assert.ok(ids.length>=2);
assert.equal(new Set(ids).size,ids.length);
const item=view(file,{kind:'item',collection:'modules',selector:{node_id:ids[0]}},'item').normalized_result;
assert.equal(item.item.node_id,ids[0]);
assert.equal(item.parent_evidence_id,parent);
const empty=view(file,{kind:'page',collection:'modules',offset:ids.length,limit:1},'empty').normalized_result;
assert.equal(empty.coverage.status,'empty');
assert.equal(empty.coverage.exhausted,true);
const partialView=view({kind:'inline',evidence:partial},simple,'partial-summary').normalized_result;
assert.equal(partialView.summary.coverage.application.status,'partial');
assert.equal(partialView.coverage.exhausted,true);
const missing=view({...file,evidence_id:'ev_'+'f'.repeat(64)},simple,'missing-id',false);
assert.equal(missing.code,'invalid_request');
const corrupt=JSON.parse(readFileSync(bundle,'utf8'));
corrupt.records.find(x=>x.evidence_id===parent).normalized_result.root_artifact_sha256='0'.repeat(64);
const bad=view({...file,path:save('corrupt-bundle.json',corrupt)},simple,'tampered-bundle',false);
assert.equal(bad.code,'evidence_integrity_mismatch');
assert.equal(sha(bundle),bundleHash);
console.log('REA_PORTABLE_EVIDENCE_PASS',JSON.stringify({parent,view:portable.evidence_id,pages:ids.length,bundle_sha256:bundleHash,controls:2,source_removed:true}));

const compare=(name,request,label,withBundle=false,ok=true)=>run([name,save('compare.json',request),...(withBundle?['--evidence-bundle',bundle]:[])],label,ok);
const versions=compare('compare-application-versions',{left,right},'version-inline');
const reused=compare('compare-application-versions',{left:retained,right},'version-reused',true);
assert.deepEqual(reused.normalized_result,versions.normalized_result);
assert.equal(reused.evidence_id,versions.evidence_id);
const v=versions.normalized_result;
assert.equal(v.left.evidence_id,parent);
assert.equal(v.right.evidence_id,right.evidence_id);
assert.equal(v.coverage.status,'complete-within-inputs');
assert.ok(v.summary.changed>0);
assert.ok(v.summary.removed>0);
const pv=compare('compare-application-versions',{left,right:partial},'version-partial').normalized_result;
assert.equal(pv.coverage.right_graph_status,'partial');
const absent=pv.items.filter(x=>x.left_node_id!==null&&x.right_node_id===null);
assert.ok(absent.length>0);
assert.ok(absent.every(x=>x.status==='unknown'));
const shapeRequest={left,right,left_module_path:'parser.mjs',right_module_path:'parser.mjs',left_export_name:'default',right_export_name:'default'};
const shape=compare('compare-javascript-export-shapes',shapeRequest,'shape-inline');
const shapeReuse=compare('compare-javascript-export-shapes',{...shapeRequest,left:retained},'shape-reused',true);
assert.deepEqual(shapeReuse.normalized_result,shape.normalized_result);
const sr=shape.normalized_result;
assert.deepEqual(sr.summary,{added:1,removed:1,changed:1,unknown:0});
for(const [p,status] of [['/legacy','removed'],['/current','added'],['/total','changed']])assert.equal(sr.changes.find(x=>x.path===p)?.status,status);
const wrong=compare('compare-application-versions',{left:{kind:'retained-evidence',evidence_id:'ev_'+'f'.repeat(64)},right},'missing-reference',true,false);
assert.equal(wrong.code,'evidence_integrity_mismatch');
assert.equal(wrong.details.reason,'missing');
assert.equal(wrong.details.evidence_id,'ev_'+'f'.repeat(64));
assert.equal(wrong.details.actual,null);
assert.equal(sha(bundle),bundleHash);
console.log('REA_VERSION_COMPARISON_PASS',JSON.stringify({versions:versions.evidence_id,shape:shape.evidence_id,partial_unknown:absent.length,summary:sr.summary}));
