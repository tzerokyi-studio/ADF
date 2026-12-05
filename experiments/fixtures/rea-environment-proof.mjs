import assert from 'node:assert/strict';
import {spawnSync,spawn} from 'node:child_process';
import {Client,StreamableHTTPClientTransport} from '@modelcontextprotocol/client';
import {mkdirSync,writeFileSync,readFileSync,readdirSync,existsSync} from 'node:fs';
import {createHash} from 'node:crypto';
const rea='/opt/provider/node_modules/.bin/rea';
const root='/tmp/rea-env-proof';
mkdirSync(root);
const path=n=>root+'/'+n;
const save=(n,v)=>{const p=path(n);writeFileSync(p,JSON.stringify(v));return p;};
const sha=p=>createHash('sha256').update(readFileSync(p)).digest('hex');
function run(args,label,ok=true,outputPath){
  const p=spawnSync(rea,[...args,'--json'],{encoding:'utf8',timeout:30000,maxBuffer:32*1024*1024});
  if(p.error||p.signal||(p.status===0)!==ok){
    console.error('REA_ENVIRONMENT_FAILURE',label,JSON.stringify({args,status:p.status,signal:p.signal,error:String(p.error||''),stdout:p.stdout,stderr:p.stderr}));throw Error(label);
  }
  const e=JSON.parse(p.stdout);
  if(outputPath!==undefined){assert.ok(ok);writeFileSync(outputPath,p.stdout);}
  const r=e.normalized_result??e;
  console.log('REA_ENVIRONMENT_RECORD',label,JSON.stringify({id:e.evidence_id,code:e.code,status:r.status,kind:r.kind,coverage:r.coverage,reads:r.reads,writes:r.writes,state:r.state,details:ok?undefined:e.details}).slice(0,10000));
  return e;
}
const clock=i=>new Date(Date.UTC(2026,9,17,18,0,i)).toISOString().replace('.000Z','Z');
const book=(id,name,created,updated=created)=>({id,name,slug:name.toLowerCase().replace(/[^a-z0-9]+/g,'-'),created_at:created,updated_at:updated});
const first=book(1,'Alpha Book','2026-10-01T09:00:00Z'),second=book(2,'Beta Book','2026-10-01T10:00:00Z');
const third=book(3,'Gamma Book',clock(3)),renamed=book(1,'Changed Book',first.created_at,clock(5));
const rows=[
 ['GET','/api/books',[first,second]],['GET','/api/books/1',first],['GET','/api/books/2',second],
 ['POST','/api/books',third,201,{name:'Gamma Book'}],['GET','/api/books/3',third],
 ['PATCH','/api/books/1',renamed,200,{name:'Changed Book'}],['GET','/api/books/1',renamed],
 ['DELETE','/api/books/3','',204],['GET','/api/books/3',{detail:'Not found.'},404],
 ['GET','/api/books',[renamed,second]],['DELETE','/api/books/9',{detail:'No match.'},404],
 ['POST','/api/exports',{queued:true},202,{format:'csv'}]
];
const har=save('capture.har',{log:{version:'1.2',creator:{name:'ADF synthetic fixture',version:'1'},entries:rows.map(([method,p,body,status=200,request],i)=>{
  const text=body===''?'':JSON.stringify(body),post=request===undefined?undefined:JSON.stringify(request),mime='application/json';
  return {startedDateTime:clock(i),time:7.5,request:{method,url:'http://adf-fixture.test'+p,httpVersion:'HTTP/1.1',cookies:[],headers:post===undefined?[]:[{name:'content-type',value:mime}],queryString:[],headersSize:-1,bodySize:post===undefined?0:Buffer.byteLength(post),...(post===undefined?{}:{postData:{mimeType:mime,text:post}})},response:{status,statusText:status===204?'No Content':status===404?'Not Found':'OK',httpVersion:'HTTP/1.1',cookies:[],headers:[{name:'content-type',value:mime}],content:{size:Buffer.byteLength(text),mimeType:mime,text},redirectURL:'',headersSize:-1,bodySize:Buffer.byteLength(text)},cache:{},timings:{send:0.5,wait:5,receive:2}};
})}});
const digest=sha(har),rules=['after-uid-literal','opaque-token','sibling-variance','prefix-variance'];
const cp=path('capture.json');
const capture=run(['inspect-web-network-capture',har,'har'],'capture',true,cp);
assert.match(capture.evidence_id,/^ev_[0-9a-f]{64}$/);
const project=kind=>run(['inspect-analysis-view',save('view.json',{source:{kind:'evidence-file',path:cp},view:{kind,template_rules:rules}})],kind,true,kind==='environment-manifest'?path('manifest.json'):undefined);
const manifest=project('environment-manifest'),state=project('environment-state'),coverage=project('environment-coverage');
for(const e of [manifest,state,coverage])assert.equal(e.normalized_result.parent_evidence_id,capture.evidence_id);
const cv=coverage.normalized_result,st=state.normalized_result;
assert.ok(cv.reads.state>=2);
assert.ok(st.entities.some(x=>x.id==='1'&&x.fields.name==='Alpha Book'));
assert.ok(st.entities.some(x=>x.id==='2'&&x.fields.name==='Beta Book'));
assert.ok(!st.entities.some(x=>x.id==='3'));
for(const effect of ['create','update','delete'])assert.ok(cv.writes.served.some(x=>x.effect===effect),effect);
assert.ok(cv.writes.withheld.some(x=>x.tool==='post_exports'&&x.reason&&x.hint));
console.log('REA_ENVIRONMENT_COVERAGE_PASS',JSON.stringify({capture:capture.evidence_id,manifest:manifest.evidence_id,state:state.evidence_id,coverage:coverage.evidence_id,reads:cv.reads,writes:cv.writes}));
const mp=path('manifest.json'),planned=path('planned'),direct=path('direct'),composed=path('composed');
const inputDigests=[sha(cp),sha(mp)];
const plan=run(['environment-build',har,planned,'--name','adf-fixture','--dry-run'],'dry-run');
assert.equal(plan.status,'planned');assert.ok(!existsSync(planned));
const build=run(['environment-build',har,direct,'--name','adf-fixture'],'build');
assert.equal(build.status,'built');assert.equal(build.state.served,true);
assert.deepEqual(build.coverage.reads,cv.reads);assert.deepEqual(build.coverage.writes,cv.writes);
const exported=run(['environment-export',mp,'--evidence',cp,composed,'--name','adf-fixture'],'export');
assert.equal(exported.state.served,true);assert.equal(exported.tool_count,build.tool_count);
const files=dir=>readdirSync(dir,{recursive:true,withFileTypes:true}).filter(x=>x.isFile()).map(x=>(x.parentPath+'/'+x.name).slice(dir.length+1)).sort();
const names=files(direct);assert.equal(names.length,7);assert.deepEqual(files(composed),names);
for(const f of names){
  const a=sha(direct+'/'+f),b=sha(composed+'/'+f);
  console.log('REA_ENVIRONMENT_FILE_COMPARE',f,a,b);
  assert.equal(a,b,f);
}
assert.equal(sha(composed+'/envs/adf-fixture/evidence.json'),inputDigests[0]);
assert.equal(sha(composed+'/envs/adf-fixture/manifest.json'),inputDigests[1]);
const before=names.map(f=>sha(direct+'/'+f));
const denied=run(['environment-build',har,direct,'--name','adf-fixture'],'occupied-output',false);
assert.equal(denied.code,'invalid_request');assert.deepEqual(names.map(f=>sha(direct+'/'+f)),before);
assert.equal(sha(har),digest);
assert.deepEqual([sha(cp),sha(mp)],inputDigests);
console.log('REA_ENVIRONMENT_EXPORT_PASS',JSON.stringify({files:names.length,tools:build.tool_count,har_sha256:digest,controls:2,source_unchanged:true}));

const published=direct+'/envs/adf-fixture/';
const child=spawn(rea,['environment-serve',published+'manifest.json','--evidence',published+'evidence.json','--host','127.0.0.1','--port','0','--json'],{stdio:['ignore','pipe','pipe'],env:{...process.env,REA_LOG_LEVEL:'info',ENVIRONMENT_NAME:'adf-fixture'}});
let stdout='',stderr='',closed=false,client,url;
child.stdout.on('data',x=>{stdout+=x.toString();});
child.stderr.on('data',x=>{stderr+=x.toString();});
const exit=new Promise((resolve,reject)=>{child.once('error',reject);child.once('close',(code,signal)=>{closed=true;resolve({code,signal});});});
const delay=ms=>new Promise(r=>setTimeout(r,ms));
async function bounded(p,ms,label){
  let timer;try{return await Promise.race([p,new Promise((_,reject)=>{timer=setTimeout(()=>reject(Error(label+' timeout')),ms);})]);}finally{clearTimeout(timer);}
}
let witness;
try{
  const deadline=Date.now()+30000;
  while(Date.now()<deadline&&!closed){
    for(const line of stderr.split('\n')){
      try{const e=JSON.parse(line);if(e.msg==='MCP transport listening'&&typeof e.url==='string')url=new URL(e.url);}catch{}
    }
    if(url)break;
    await delay(100);
  }
  assert.ok(url,'no listening receipt: '+stderr.slice(-4000));
  assert.equal(url.hostname,'127.0.0.1');
  const request=async(method,params)=>{const r=await fetch(new URL('/agentenv',url.origin),{method:'POST',headers:{'content-type':'application/json'},body:JSON.stringify({jsonrpc:'2.0',id:1,method,params}),signal:AbortSignal.timeout(5000)});assert.equal(r.status,200);return await r.json();};
  const getState=async()=>{const r=await request('data/get');assert.ok(!r.error);const state=r.result?.parts?.[0]?.data;assert.ok(state?.rea_state);return state;};
  client=new Client({name:'adf-environment-proof',version:'1'});
  await bounded(client.connect(new StreamableHTTPClientTransport(url)),15000,'connect');
  const listed=await bounded(client.listTools(),10000,'listTools');
  assert.deepEqual(listed.tools.map(x=>x.name).sort(),['delete_books_by_id','get_books','get_books_by_id','patch_books_by_id','post_books']);
  assert.equal(listed.tools.length,build.tool_count);
  const call=async(name,args,status)=>{const r=await bounded(client.callTool({name,arguments:args}),10000,name);assert.ok(!r.isError,JSON.stringify(r));assert.equal(r.structuredContent?.status,status);assert.equal(r.structuredContent?.state?.source,'state');return r.structuredContent;};
  const read=id=>call('get_books_by_id',{id},200);
  const initial=await getState();
  assert.deepEqual((await call('get_books',{},200)).body,[first,second]);
  const made=await call('post_books',{body:{name:'New Witness Book'}},201);
  assert.equal(made.body.id,3);
  assert.equal(made.body.name,'New Witness Book');
  assert.equal(made.body.slug,'new-witness-book');
  assert.deepEqual((await read('3')).body,made.body);
  const edit=await call('patch_books_by_id',{id:'1',body:{name:'Updated Witness'}},200);
  assert.equal(edit.body.id,1);assert.equal(edit.body.name,'Updated Witness');assert.equal(edit.body.slug,'updated-witness');
  assert.deepEqual((await read('1')).body,edit.body);
  assert.deepEqual((await call('get_books',{},200)).body,[edit.body,second,made.body]);
  await call('delete_books_by_id',{id:'3'},204);
  assert.equal((await call('get_books_by_id',{id:'3'},404)).state.view,'missing');
  assert.deepEqual((await call('get_books',{},200)).body,[edit.body,second]);
  const beforeDenied=await getState();
  let refused=false;
  try{const r=await bounded(client.callTool({name:'post_exports',arguments:{body:{format:'csv'}}}),10000,'withheld call');refused=r.isError===true;console.log('REA_ENVIRONMENT_WITHHELD_REFUSAL',JSON.stringify(r).slice(0,2000));}
  catch(e){if(/timeout/i.test(String(e)))throw e;console.log('REA_ENVIRONMENT_WITHHELD_REFUSAL',String(e));refused=/unknown|not found|not available|invalid|not registered/i.test(String(e));}
  assert.ok(refused,'withheld tool must reject');assert.deepEqual(await getState(),beforeDenied);
  const reset=await request('data/reset');assert.deepEqual(reset.result,{});
  assert.deepEqual(await getState(),initial);
  assert.deepEqual((await call('get_books',{},200)).body,[first,second]);
  assert.equal((await call('get_books_by_id',{id:'3'},404)).state.view,'missing');
  witness={state:state.evidence_id,tools:listed.tools.length,create:true,update:true,delete:true,reset:true,withheld:true};
}finally{
  try{if(client)await bounded(client.close(),5000,'client close');}
  finally{
    if(!closed)child.kill('SIGTERM');
    let stop;
    try{stop=await bounded(exit,10000,'listener stop');}
    catch(e){child.kill('SIGKILL');await bounded(exit,5000,'forced stop');throw e;}
    console.log('REA_ENVIRONMENT_SERVER_STOP',JSON.stringify({stop,stdout:stdout.slice(-4000),stderr:stderr.slice(-4000)}));
    if(witness){
      assert.deepEqual(stop,{code:143,signal:null});
      const report=JSON.parse(stdout);
      assert.equal(report.status,'stopped');assert.equal(report.state.served,true);
      assert.equal(report.state.evidence_id,state.evidence_id);
      assert.equal(report.tools,5);
      let gone=false;try{await fetch(url,{signal:AbortSignal.timeout(3000)});}catch(e){gone=e.cause?.code==='ECONNREFUSED';}
      assert.ok(gone,'listener must be absent after graceful exit');
    }
  }
}
assert.ok(witness);
assert.equal(sha(har),digest);assert.deepEqual([sha(cp),sha(mp)],inputDigests);
assert.deepEqual(names.map(f=>sha(direct+'/'+f)),before);
console.log('REA_ENVIRONMENT_RUNTIME_PASS',JSON.stringify(witness));
