import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {mkdirSync,readFileSync,writeFileSync,copyFileSync,unlinkSync,existsSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {deflateSync,inflateSync} from 'node:zlib';
const rea='/opt/provider/node_modules/.bin/rea', root='/tmp/adf-rust-metadata';
mkdirSync(root);
const path=n=>root+'/'+n;
const save=(n,v)=>{const p=path(n);writeFileSync(p,JSON.stringify(v));return p;};
const sha=p=>createHash('sha256').update(readFileSync(p)).digest('hex');
function run(args,label,ok=true){
  const p=spawnSync(rea,[...args,'--json'],{encoding:'utf8',timeout:30000,maxBuffer:16*1024*1024});
  if(p.error||p.signal||(p.status===0)!==ok){
    console.error('REA_RUST_METADATA_FAILURE',label,JSON.stringify({args,status:p.status,signal:p.signal,error:String(p.error||''),stdout:p.stdout?.slice(0,4000),stderr:p.stderr?.slice(0,4000)}));throw Error(label);
  }
  const e=JSON.parse(p.stdout);
  console.log('REA_RUST_METADATA_RECORD',label,JSON.stringify({id:e.evidence_id??e.summary?.evidence_id,code:e.code,keys:Object.keys(e),result:e.normalized_result??e.summary?.normalized_result}).slice(0,8000));
  return e;
}
assert.equal(run(['--version'],'version').version,'6.10.1');
const packages=[
  {name:'adf-dep',version:'1',source:'crates.io',features:[]},
  {name:'adf-dep',version:'2',source:'crates.io',dependencies:[0]},
  {name:'adf-app',version:'1',source:'local',dependencies:[0,1],root:true}
];
const edges=[{from_index:1,to_index:0},{from_index:2,to_index:0},{from_index:2,to_index:1}];
function leb(n){const b=[];do{let x=n&127;n>>>=7;b.push(x|(n?128:0));}while(n);return Buffer.from(b);}
function wasm(n,document){
  const name=Buffer.from('.dep-v0'),payload=deflateSync(Buffer.from(JSON.stringify(document)));
  const section=Buffer.concat([leb(name.length),name,payload]);
  const p=path(n);writeFileSync(p,Buffer.concat([Buffer.from('0061736d01000000','hex'),Buffer.from([0]),leb(section.length),section]));return p;
}
const elf=path('audited.elf');copyFileSync('/opt/artifacts/audited.elf',elf);
const core=wasm('audited.wasm',{packages});
const plain='/opt/artifacts/plain.elf';
const malformed=wasm('bad.wasm',{packages:[{name:'bad',version:'1',source:'local',dependencies:[99]}]});
const inputDigests=[elf,core,plain,malformed].map(sha);
function observe(p,format){
  const e=run(['inspect-rust-binary',p],format);
  assert.match(e.evidence_id,/^ev_[0-9a-f]{64}$/);
  const r=e.normalized_result,m=r.auditable_metadata;
  assert.equal(r.artifact.sha256,sha(p));assert.equal(r.artifact.bytes,readFileSync(p).length);
  assert.equal(r.format,format);assert.equal(r.bits,format==='wasm'?null:64);
  assert.equal(m.section_name,'.dep-v0');assert.equal(m.root_package_index,2);
  assert.deepEqual(m.dependency_edges,edges);assert.deepEqual(m.cyclic_dependency_indices,[]);
  assert.deepEqual(m.packages,packages.map(x=>({name:x.name,version:x.version,source:x.source,kind:null,dependencies:x.dependencies??[],features:x.features??null,root:x.root??false})));
  const bytes=readFileSync(p).subarray(m.file_offset,m.file_offset+m.section_bytes);
  assert.deepEqual(JSON.parse(inflateSync(bytes)),{packages});
  return e;
}
const full=observe(elf,'elf');observe(core,'wasm');
const absent=run(['inspect-rust-binary',plain],'absent').normalized_result;
assert.equal(absent.auditable_metadata,null);assert.match(absent.limitations.join('\n'),/does not mean the binary has no dependencies/i);
const invalid=run(['inspect-rust-binary',malformed],'invalid',false);
assert.equal(invalid.code,'invalid_request');assert.ok(!invalid.normalized_result);
assert.deepEqual([elf,core,plain,malformed].map(sha),inputDigests);
console.log('REA_RUST_METADATA_GRAPH_PASS',JSON.stringify({elf:full.evidence_id,packages:3,edges:3,controls:2,wasm_bits:null}));
const bundle=path('bundle.json'),selection={collection:'packages',names:['adf-dep'],fields:['name','version','dependencies','features']};
const compact=run(['inspect-rust-binary',elf,'--view',JSON.stringify(selection),'--evidence_output',bundle],'compact');
assert.ok(compact.summary&&compact.evidence_bundle);
const direct=compact.summary.normalized_result,parent=direct.parent_evidence_id;
assert.equal(parent,full.evidence_id);
assert.deepEqual(direct.page.rows.map(x=>x.index),[0,1]);
const record=JSON.parse(readFileSync(bundle,'utf8')).records.find(x=>x.evidence_id===parent);assert.ok(record);
const digest=sha(bundle);
unlinkSync(elf);assert.ok(!existsSync(elf));
const file={kind:'evidence-file',path:bundle,evidence_id:parent},inline={kind:'inline',evidence:record};
const view=(source,v,label)=>run(['inspect-analysis-view',save('view.json',{source,view:v})],label).normalized_result;
const selected={kind:'rust',...selection};
assert.deepEqual(view(file,selected,'file-selected'),direct);
assert.deepEqual(view(inline,selected,'inline-selected'),direct);
const page=view(file,{kind:'rust',collection:'packages',names:['adf-dep'],offset:1,limit:1,fields:[]},'page');
assert.deepEqual(page.page.rows,[{index:1}]);assert.equal(page.coverage.total,2);assert.equal(page.coverage.exhausted,true);
const edge=view(file,{kind:'rust',collection:'edges',from_indices:[2],to_indices:[0],fields:['from_index','to_index']},'edge');
assert.deepEqual(edge.page.rows,[{index:1,from_index:2,to_index:0}]);
const empty=view(file,{kind:'rust',collection:'packages',names:[],fields:[]},'empty');
assert.deepEqual(empty.page.rows,[]);assert.equal(empty.coverage.total,0);
const summary=view(file,{kind:'summary'},'summary');
assert.equal(summary.source_coverage.embedded_records,'complete');assert.equal(summary.source_coverage.runtime_dependencies,'unknown');
const sbom=view(file,{kind:'cyclonedx'},'cyclonedx');
assert.equal(sbom.document.bomFormat,'CycloneDX');assert.equal(sbom.document.specVersion,'1.6');
assert.deepEqual(sbom.document.compositions,[{
  aggregate:'unknown',
  assemblies:['sha256:'+inputDigests[0]],
  dependencies:['pkg:cargo/adf-dep@1','pkg:cargo/adf-dep@2','rust-package:2']
}]);
assert.equal(sbom.source_coverage.aggregate,'unknown');
assert.deepEqual(sbom.document.components.map(x=>x['bom-ref']),['pkg:cargo/adf-dep@1','pkg:cargo/adf-dep@2','rust-package:2']);
assert.equal(sha(bundle),digest);assert.equal(sha(core),inputDigests[1]);assert.equal(sha(plain),inputDigests[2]);
console.log('REA_RUST_METADATA_PORTABLE_PASS',JSON.stringify({parent,bundle_sha256:digest,source_removed:true,runtime_dependencies:'unknown',cyclonedx:'1.6'}));
