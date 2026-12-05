import assert from 'node:assert/strict';
import {readFileSync,writeFileSync,mkdirSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {spawnSync} from 'node:child_process';
import {Client} from '@modelcontextprotocol/client';
import {StdioClientTransport} from '@modelcontextprotocol/client/stdio';

const rea='/opt/provider/node_modules/.bin/rea';
const root='/tmp/adf-native-match';
mkdirSync(root);
const sha=p=>createHash('sha256').update(readFileSync(p)).digest('hex');
const paths={left:'/opt/matching/left',right:'/opt/matching/right'};
const digests={left:sha(paths.left),right:sha(paths.right)};
assert.notEqual(digests.left,digests.right);
const version=spawnSync(rea,['--version','--json'],{encoding:'utf8',timeout:10000});
assert.equal(version.status,0);assert.equal(JSON.parse(version.stdout).version,'6.10.1');
const transport=new StdioClientTransport({command:rea,args:['mcp'],env:{...process.env,REA_LOG_LEVEL:'silent'},stderr:'pipe'});
const client=new Client({name:'adf-native-match',version:'1'});
const ref=e=>({kind:'retained-evidence',evidence_id:e.evidence_id});
const call=async(name,args,ok=true)=>{
  const r=await client.callTool({name,arguments:args},{signal:AbortSignal.timeout(180000)});
  const v=r.structuredContent;
  if(ok){assert.ok(!r.isError, name+' '+JSON.stringify(r));assert.ok(v,name+' no structured result');}
  else assert.equal(r.isError,true,JSON.stringify(r));
  console.log('REA_NATIVE_MATCH_CALL',name,JSON.stringify({id:v?.evidence_id,keys:Object.keys(v??{}),error:ok?undefined:r}).slice(0,3000));
  return ok?v:r;
};
const bind=(e,side,op)=>{assert.equal(e.operation,op);assert.equal(e.subject.identity.sha256,digests[side]);assert.match(e.evidence_id,/^ev_[0-9a-f]{64}$/);return e;};
async function collect(side,renamed){
  await call('open_binary',{path:paths[side],provider_id:'ghidra'});
  const inventory=bind(await call('list_procedures',{detail:'complete'}),side,'list_procedures');
  const rows=inventory.normalized_result;
  assert.ok(Array.isArray(rows));
  const observations=[];
  for(const name of ['adf_changed',renamed]){
    const rowsForName=rows.filter(x=>x.value===name);
    assert.equal(rowsForName.length,1,name);
    const row=rowsForName[0];
    const info=bind(await call('procedure_info',{procedure:row.address}),side,'procedure_info');
    const body=info.normalized_result.body;
    assert.equal(body.available,true);assert.ok(body.ranges.length>0);
    observations.push(info);
    let count=0;
    for(const range of body.ranges){
      const n=Number(BigInt(range.end)-BigInt(range.start)+1n);
      assert.ok(n>0&&n<=4096);
      const bytes=bind(await call('read_bytes',{address:range.start,length:n}),side,'read_bytes');
      assert.equal(bytes.normalized_result.returned_bytes,n);
      assert.equal(bytes.normalized_result.complete,true);
      count+=n;observations.push(bytes);
    }
    assert.equal(count,body.total_bytes);
  }
  const bundle=root+'/'+side+'.json';
  await call('export_evidence_bundle',{path:bundle});
  const records=JSON.parse(readFileSync(bundle,'utf8')).records;
  for(const e of [inventory,...observations])assert.ok(records.some(x=>x.evidence_id===e.evidence_id));
  await call('close_binary',{});
  await call('reset_investigation',{});
  return {inventory,observations,bundle,digest:sha(bundle)};
}
try{
  await client.connect(transport);
  const left=await collect('left','adf_old');
  const right=await collect('right','adf_new');
  for(const item of [left,right])await call('import_evidence_bundle',{path:item.bundle});
  const input={left:ref(left.inventory),right:ref(right.inventory),detail:'complete'};
  const plain=await call('match_native_functions',input);
  const relation=(r,side,name)=>r.matches.find(m=>m[side].some(x=>x.name===name));
  const initial=plain.normalized_result;
  assert.equal(relation(initial,'left','adf_old').state,'only_left');
  assert.equal(relation(initial,'right','adf_new').state,'only_right');
  const request={...input,left_observations:left.observations.map(ref),right_observations:right.observations.map(ref)};
  const full=await call('match_native_functions',request),r=full.normalized_result;
  for(const [side,item] of Object.entries({left,right})){
    assert.equal(r[side].sha256,digests[side]);assert.equal(r[side].evidence_id,item.inventory.evidence_id);
    assert.equal(r.source_coverage[side+'_inventory_completeness'],'unknown');
  }
  assert.equal(r.scope,'provider-observed-inputs');assert.equal(r.source_coverage.status,'partial');
  for(const name of ['adf_stable','adf_changed']){
    const m=relation(r,'left',name);
    assert.equal(m.state,'matched');assert.equal(m.basis,'exact-symbol');assert.equal(m.right[0].name,name);
  }
  const changed=relation(r,'left','adf_changed');
  assert.ok(changed.left[0].body_sha256&&changed.right[0].body_sha256);
  assert.notEqual(changed.left[0].body_sha256,changed.right[0].body_sha256);
  const m=relation(r,'left','adf_old');
  assert.equal(m.state,'matched');assert.equal(m.basis,'identical-bytes');assert.equal(m.right[0].name,'adf_new');
  assert.equal(m.left[0].body_sha256,m.right[0].body_sha256);assert.ok(m.left[0].body_bytes>0);
  assert.equal(m.left[0].body_bytes,m.right[0].body_bytes);
  for(const side of ['left','right'])assert.ok(r.byte_sources.some(s=>s.side===side&&m[side][0].evidence_links.includes(s.evidence_id)));
  assert.equal(relation(r,'left','adf_removed').state,'only_left');
  assert.equal(relation(r,'right','adf_added').state,'only_right');
  const denied=await call('match_native_functions',{...request,left_observations:[ref(right.observations[0])]},false);
  assert.match(JSON.stringify(denied),/invalid_request/);
  console.log('REA_NATIVE_MATCH_RELATIONS_PASS',JSON.stringify({id:full.evidence_id,summary:r.summary,renamed:m.match_id,changed:changed.match_id}));
  const req=root+'/request.json';writeFileSync(req,JSON.stringify(request));
  const cli=spawnSync(rea,['match-native-functions',req,'--source_bundle',left.bundle,'--source_bundle',right.bundle,'--json'],{encoding:'utf8',timeout:60000,maxBuffer:32*1024*1024});
  assert.equal(cli.status,0,cli.stderr+' '+cli.stdout?.slice(0,3000));
  const e=JSON.parse(cli.stdout);
  assert.equal(e.evidence_id,full.evidence_id);
  assert.deepEqual(e.normalized_result,r);
  assert.equal(sha(left.bundle),left.digest);assert.equal(sha(right.bundle),right.digest);
  for(const side of ['left','right'])assert.equal(sha(paths[side]),digests[side]);
  console.log('REA_NATIVE_MATCH_PORTABLE_PASS',JSON.stringify({id:e.evidence_id,source_digests:[left.digest,right.digest]}));
}finally{
  try{await client.close();}finally{await transport.close();}
}
