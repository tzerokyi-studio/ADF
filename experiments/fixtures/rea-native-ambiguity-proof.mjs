import assert from 'node:assert/strict';
import {readFileSync,mkdirSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {spawnSync} from 'node:child_process';
import {Client} from '@modelcontextprotocol/client';
import {StdioClientTransport} from '@modelcontextprotocol/client/stdio';
const rea='/opt/provider/node_modules/.bin/rea';
const root='/tmp/adf-native-ambiguity';
mkdirSync(root);
const paths={left:'/opt/matching/ambiguity-1',right:'/opt/matching/ambiguity-2',stripped:'/opt/matching/ambiguity-stripped'};
const sha=p=>createHash('sha256').update(readFileSync(p)).digest('hex');
const digests=Object.fromEntries(Object.entries(paths).map(([k,p])=>[k,sha(p)]));
assert.equal(new Set(Object.values(digests)).size,3);
const version=spawnSync(rea,['--version','--json'],{encoding:'utf8',timeout:10000});
assert.equal(version.status,0);assert.equal(JSON.parse(version.stdout).version,'6.10.1');
const ref=e=>({kind:'retained-evidence',evidence_id:e.evidence_id});
const transport=new StdioClientTransport({command:rea,args:['mcp'],env:{...process.env,REA_LOG_LEVEL:'silent'},stderr:'pipe'});
const client=new Client({name:'adf-native-ambiguity',version:'1'});
async function call(name,args){
  const r=await client.callTool({name,arguments:args},{signal:AbortSignal.timeout(180000)});
  assert.ok(!r.isError,name+' '+JSON.stringify(r).slice(0,5000));
  assert.ok(r.structuredContent,name);
  return r.structuredContent;
}
const imageAddress=v=>typeof v==='string'&&/^(?:ram:)?0x[0-9a-f]+$/i.test(v);
const address=v=>{assert.ok(imageAddress(v),'expected image address: '+v);return BigInt(v.replace(/^ram:/,''));};
const atImageAddress=(v,entry)=>imageAddress(v)&&address(v)===entry;
assert.equal(atImageAddress('EXTERNAL:0x1',1n),false);
assert.equal(atImageAddress('ram:0x1',1n),true);
assert.equal(atImageAddress('0x1',1n),true);
assert.throws(()=>address('EXTERNAL:0x1'),assert.AssertionError);
const failures=[];
async function check(label,work){
  try{await work();}catch(error){failures.push(label);console.error('REA_AMBIGUITY_CHECK_FAIL',label,error);}
}
const bind=(e,side,op)=>{
  assert.equal(e.operation,op);assert.equal(e.subject.identity.sha256,digests[side]);
  assert.match(e.evidence_id,/^ev_[0-9a-f]{64}$/);
  return e;
};
async function collect(side,selectors,behavior){
  await call('open_binary',{path:paths[side],provider_id:'ghidra'});
  const inventory=bind(await call('list_procedures',{detail:'complete'}),side,'list_procedures');
  const rows=inventory.normalized_result;
  assert.ok(Array.isArray(rows));
  const selected={};
  const observations=[];
  for(const [key,select] of Object.entries(selectors)){
    const hits=rows.filter(select);
    assert.equal(hits.length,1,side+' '+key+' '+JSON.stringify(hits));
    const row=hits[0];
    const info=bind(await call('procedure_info',{procedure:row.address}),side,'procedure_info');
    const body=info.normalized_result.body;
    assert.equal(body.available,true);assert.ok(body.ranges.length);
    const evidence=[info],chunks=[];
    let count=0;
    for(const range of body.ranges){
      const n=Number(address(range.end)-address(range.start)+1n);
      assert.ok(n>0&&n<=4096);
      const read=bind(await call('read_bytes',{address:range.start,length:n}),side,'read_bytes');
      assert.equal(read.normalized_result.returned_bytes,n);
      assert.equal(read.normalized_result.complete,true);
      chunks.push(Buffer.from(read.normalized_result.bytes_hex,'hex'));
      count+=n;evidence.push(read);
    }
    assert.equal(count,body.total_bytes);assert.equal(Buffer.concat(chunks).length,count);
    selected[key]={row,evidence,chunks:chunks.map(chunk=>chunk.toString('hex')),hash:createHash('sha256').update(Buffer.concat(chunks)).digest('hex')};
    observations.push(...evidence);
  }
  const dossiers={};
  if(behavior)for(const key of ['behavior','external']){
    const dossier=bind(await call('analyze_function',{procedure:selected[key].row.address,detail:'complete'}),side,'analyze_function');
    dossiers[key]=dossier;
    const d=dossier.normalized_result;
    console.log('REA_AMBIGUITY_DOSSIER',side,key,JSON.stringify({id:dossier.evidence_id,profile:dossier.analysis_profile,coverage:dossier.relationship_coverage,facets:d.facet_availability,blocks:d.basic_blocks,callees:d.callees?.map(x=>({name:x.name,symbol:x.symbol})),strings:d.referenced_strings,unresolved:d.unresolved_calls}).slice(0,5000));
    observations.push(dossier);
  }
  const bundle=root+'/'+side+'.json';
  await call('export_evidence_bundle',{path:bundle});
  const ids=new Set(JSON.parse(readFileSync(bundle,'utf8')).records.map(x=>x.evidence_id));
  for(const e of [inventory,...observations])assert.ok(ids.has(e.evidence_id));
  await call('close_binary',{});await call('reset_investigation',{});
  return {side,inventory,selected,observations,dossier:dossiers.behavior,externalDossier:dossiers.external,bundle,digest:sha(bundle)};
}
const selectors=prefix=>Object.fromEntries(Object.entries({alias1:prefix+'alias1',alias2:prefix+'alias2',rename:prefix+'rename',behavior:prefix+'behavior',external:prefix+'external'}).map(([k,n])=>[k,row=>row.value===n]));
const relation=(report,side,name)=>report.matches.find(x=>x[side].some(m=>m.name===name));
const match=async(left,right,lo,ro)=>{
  const e=await call('match_native_functions',{left:ref(left.inventory),right:ref(right.inventory),left_observations:lo.map(ref),right_observations:ro.map(ref),detail:'complete'});
  const r=e.normalized_result;
  assert.equal(r.left.evidence_id,left.inventory.evidence_id);assert.equal(r.right.evidence_id,right.inventory.evidence_id);
  for(const side of ['left','right']){
    const members=r.matches.flatMap(m=>m[side]);
    assert.equal(members.length,r[side].functions);
    assert.equal(new Set(members.map(m=>m.function_id)).size,members.length);
    assert.equal(r.source_coverage[side+'_inventory_completeness'],'unknown');
  }
  return e;
};
function pairedCase(id,left,right,keys,observed,original){
  const input={};
  const selectedNames={};
  for(const [side,item] of [['left',left],['right',right]]){
    const header=readFileSync(paths[item.side]);
    assert.equal(header.subarray(0,4).toString('hex'),'7f454c46');
    assert.equal(header[4],2);assert.equal(header[5],1);assert.equal(header.readUInt16LE(18),62);
    input[side]=keys.map(key=>{
      const s=item.selected[key];
      return {identity:s.row.value,architecture:'x86_64',
        range_lengths:observed?s.chunks.map(hex=>hex.length/2):null,
        observed:observed?s.chunks:null};
    });
    selectedNames[side]=new Set(input[side].map(row=>row.identity));
    assert.equal(selectedNames[side].size,input[side].length);
  }
  for(const row of left.inventory.normalized_result)assert.ok(!selectedNames.right.has(row.value));
  for(const row of right.inventory.normalized_result)assert.ok(!selectedNames.left.has(row.value));
  const expected=[];
  for(const row of original.normalized_result.matches){
    const hits=['left','right'].some(side=>row[side].some(m=>selectedNames[side].has(m.name)));
    if(!hits)continue;
    for(const side of ['left','right'])assert.ok(row[side].every(m=>selectedNames[side].has(m.name)),'projection must preserve whole relation');
    expected.push({state:row.state,left:row.left.map(m=>m.name).sort(),right:row.right.map(m=>m.name).sort()});
  }
  for(const side of ['left','right']){
    const names=expected.flatMap(row=>row[side]);
    assert.equal(names.length,selectedNames[side].size);
    assert.deepEqual(new Set(names),selectedNames[side]);
  }
  console.log('ADF_BODY_PARITY_INPUT '+JSON.stringify({id,source_evidence:original.evidence_id,input,expected}));
}
try{
  await client.connect(transport);
  const left=await collect('left',selectors('adf_l'),true);
  const right=await collect('right',selectors('adf_r'),true);
  for(const item of [left,right])await call('import_evidence_bundle',{path:item.bundle});
  await check('D1 duplicates',async()=>{
  const full=await match(left,right,left.observations.filter(e=>e.operation!=='analyze_function'),right.observations.filter(e=>e.operation!=='analyze_function')),r=full.normalized_result;
  const aliases=relation(r,'left','adf_lalias1');
  assert.equal(aliases.state,'unresolved');assert.equal(aliases.basis,null);assert.equal(aliases.compare_functions_input,null);
  assert.deepEqual(aliases.left.map(x=>x.name).sort(),['adf_lalias1','adf_lalias2']);
  assert.deepEqual(aliases.right.map(x=>x.name).sort(),['adf_ralias1','adf_ralias2']);
  const hash=left.selected.alias1.hash;
  assert.equal(left.selected.alias2.hash,hash);assert.equal(right.selected.alias1.hash,hash);assert.equal(right.selected.alias2.hash,hash);
  assert.ok([...aliases.left,...aliases.right].every(m=>m.body_sha256===hash));
  pairedCase('complete-duplicates-and-differences',left,right,['alias1','alias2','rename','behavior','external'],true,full);
  console.log('REA_AMBIGUITY_DUPLICATES_PASS',JSON.stringify({id:full.evidence_id,match:aliases.match_id,hash,left:2,right:2}));
  });
  await check('D2 structure',async()=>{
  const plain=await match(left,right,left.observations.filter(e=>e.operation!=='analyze_function'),right.observations.filter(e=>e.operation!=='analyze_function'));
  const lBehavior=left.selected.behavior.row.value,rBehavior=right.selected.behavior.row.value;
  assert.notEqual(left.selected.behavior.hash,right.selected.behavior.hash);
  assert.equal(relation(plain.normalized_result,'left',lBehavior).state,'only_left');
  assert.equal(relation(plain.normalized_result,'right',rBehavior).state,'only_right');
  const full=await match(left,right,left.observations,right.observations),r=full.normalized_result;
  const noDossier=plain.normalized_result;
  for(const [side,item] of [['left',left],['right',right]]){
    const d=item.dossier.normalized_result;
    assert.ok(d.callees.some(c=>c.name==='adf_marker'&&c.symbol&&c.symbol.source!=='default'&&!c.symbol.dynamic),side+' stable internal callee');
    assert.ok(d.referenced_strings.some(x=>x.value==='ADF structural fixture marker'),side+' actual string');
    assert.ok(item.externalDossier.normalized_result.callees.some(c=>c.name.includes('puts')&&(!c.symbol||c.symbol.dynamic||c.symbol.source==='default')),side+' unstable external callee');
    const external=relation(r,side,item.selected.external.row.value);
    assert.equal(external.state,side==='left'?'only_left':'only_right');
    assert.equal(external[side][0].structural_candidate_sha256,null);
    assert.equal(external[side][0].dossier_evidence_id,item.externalDossier.evidence_id);
  }
  console.log('REA_AMBIGUITY_UNSTABLE_CALLEE_REFUSED',left.externalDossier.evidence_id,right.externalDossier.evidence_id);
  const structural=relation(r,'left',lBehavior);
  console.log('REA_AMBIGUITY_STRUCTURAL_OBSERVED',JSON.stringify({row:structural,coverage:r.source_coverage}).slice(0,6000));
  assert.equal(structural.state,'unresolved');assert.equal(structural.basis,null);
  assert.deepEqual(structural.left.map(x=>x.name),[lBehavior]);
  assert.deepEqual(structural.right.map(x=>x.name),[rBehavior]);
  assert.equal(structural.compare_functions_input,null);
  assert.match(structural.left[0].structural_candidate_sha256,/^[a-f0-9]{64}$/);
  assert.equal(structural.left[0].structural_candidate_sha256,structural.right[0].structural_candidate_sha256);
  assert.equal(structural.left[0].dossier_evidence_id,left.dossier.evidence_id);
  assert.equal(structural.right[0].dossier_evidence_id,right.dossier.evidence_id);
  assert.equal(relation(noDossier,'left',lBehavior).left[0].structural_candidate_sha256,null);
  console.log('REA_AMBIGUITY_STRUCTURAL_PASS',JSON.stringify({match:structural.match_id,hash:structural.left[0].structural_candidate_sha256}));
  });
  await check('D0/D3 stripped',async()=>{
  await call('reset_investigation',{});
  const entry=address(readFileSync('/opt/matching/stripped-entry.txt','utf8').trim());
  const stripped=await collect('stripped',{rename:row=>atImageAddress(row.address,entry)},false);
  assert.notEqual(stripped.selected.rename.row.value,'adf_rrename');
  assert.equal(address(right.selected.rename.row.address),entry);
  assert.equal(stripped.selected.rename.hash,right.selected.rename.hash);
  console.log('REA_AMBIGUITY_DISCOVERY_PASS',JSON.stringify({digests,entry:'0x'+entry.toString(16),stripped_label:stripped.selected.rename.row.value}));
  for(const item of [left,stripped])await call('import_evidence_bundle',{path:item.bundle});
  const before=await match(left,stripped,[],[]);
  assert.equal(relation(before.normalized_result,'left','adf_lrename').state,'only_left');
  const after=await match(left,stripped,left.selected.rename.evidence,stripped.selected.rename.evidence);
  const rename=relation(after.normalized_result,'left','adf_lrename');
  assert.equal(rename.state,'matched');assert.equal(rename.basis,'identical-bytes');
  assert.equal(address(rename.right[0].address),entry);
  assert.equal(rename.right[0].name,stripped.selected.rename.row.value);
  assert.equal(rename.left[0].body_sha256,left.selected.rename.hash);
  assert.equal(rename.left[0].body_sha256,rename.right[0].body_sha256);
  for(const item of [left,right,stripped])assert.equal(sha(item.bundle),item.digest);
  for(const side of Object.keys(paths))assert.equal(sha(paths[side]),digests[side]);
  pairedCase('missing-observations',left,stripped,['rename'],false,before);
  pairedCase('stripped-complete-rename',left,stripped,['rename'],true,after);
  console.log('REA_AMBIGUITY_STRIPPED_PASS',JSON.stringify({id:after.evidence_id,match:rename.match_id,name:rename.right[0].name}));
  });
  for(const item of [left,right])assert.equal(sha(item.bundle),item.digest);
  for(const side of Object.keys(paths))assert.equal(sha(paths[side]),digests[side]);
  assert.deepEqual(failures,[],'independent 4D checks failed');
}finally{try{await client.close();}finally{await transport.close();}}
