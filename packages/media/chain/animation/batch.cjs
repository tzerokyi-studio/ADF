const fs=require('node:fs'),path=require('node:path'),http=require('node:http'),cp=require('node:child_process'),crypto=require('node:crypto');
if(![4,5].includes(process.argv.length)&&!(process.argv.length===6&&process.argv[4]==='--job'))throw Error('usage: node batch.cjs DEPS NEW_OUTPUT [PINNED_SOURCE | --job JOB_JSON]');
const deps=path.resolve(process.argv[2]),out=path.resolve(process.argv[3]),here=__dirname,root=path.resolve(here,'../../../..');
const jobPath=process.argv[4]==='--job'?path.resolve(process.argv[5]):null;
const source=!jobPath&&process.argv[4]?path.resolve(process.argv[4]):null;
const job=jobPath?JSON.parse(fs.readFileSync(jobPath,'utf8')):null;
const jobFile=f=>path.resolve(path.dirname(jobPath),f);
if(jobPath){
 if(!job||typeof job!=='object'||Array.isArray(job)||!['steps','branching','route','exploded','science','retro','voxel','cartoon2d','cartoon3d'].includes(job.scene))throw Error('invalid job scene');
 const cartoon=job.scene.startsWith('cartoon');
 const allowed=cartoon?['scene','frames','shots',...(job.scene==='cartoon2d'?['words']:[]),'audio']:['scene','spec','audio'];
 if(Object.keys(job).some(k=>!allowed.includes(k)))throw Error('unsupported job fields');
 if(Object.hasOwn(job,'audio')&&(typeof job.audio!=='string'||!job.audio))throw Error('explicit approved audio path required');
 if(cartoon){
  if(!Number.isSafeInteger(job.frames)||job.frames<2||job.frames>5400||typeof job.shots!=='string'||!job.shots)throw Error('explicit authored shots and frame count required');
  if(job.scene==='cartoon2d'&&(!Array.isArray(job.words)||job.words.some((w,i)=>!w||Object.keys(w).some(k=>!['w','s','e','line'].includes(k))||typeof w.w!=='string'||!w.w||!Number.isFinite(w.s)||!Number.isFinite(w.e)||w.s<0||w.e<=w.s||w.e>job.frames/30||!Number.isSafeInteger(w.line)||w.line<0||(i&&w.s<job.words[i-1].e))))throw Error('accepted word intervals required (empty for no captions)');
 }else{
  if(!job.spec||typeof job.spec!=='object'||Array.isArray(job.spec))throw Error('explicit accepted spec required');
  const required={steps:['lines','steps'],branching:['lines','depth'],route:['destination','minutes','distance','unit','schematic'],exploded:['title','labels','illustrative'],science:['illustrative'],retro:['lines'],voxel:['lines']}[job.scene];
  if(required.some(k=>!Object.hasOwn(job.spec,k)))throw Error('missing accepted scene data');
 }
}
const sourceNames={graph:'graph',steps:'minimalistic-graphics',branching:'dan-koe',route:'map-route',exploded:'breakdown',science:'kurzgesagt',retro:'low-poly',voxel:'minecraft'};
if(fs.existsSync(out))throw Error('output must be new');
fs.mkdirSync(out,{recursive:true});
const results=[];
if(job)fs.writeFileSync(path.join(out,'job.json'),JSON.stringify(job,null,2));
const hash=b=>crypto.createHash('sha256').update(b).digest('hex');
const exec=(cmd,args,cwd=here)=>cp.execFileSync(cmd,args,{cwd,encoding:'utf8',maxBuffer:32*1024*1024});
function record(name,fn){try{const log=fn();results.push({name,status:'PASS',log});}catch(e){results.push({name,status:'FAIL_OR_BLOCKED',reason:String(e),stderr:String(e.stderr||'')});}}
function link(src,dst){if(!fs.existsSync(src))throw Error('missing approved dependency '+src);fs.mkdirSync(path.dirname(dst),{recursive:true});fs.symlinkSync(src,dst);}
function stage(n,baseline=false){
 const dir=path.join(out,baseline?'source-'+n:n);let p;
 if(n.startsWith('cartoon')){
  fs.cpSync(path.join(here,'resources',n),dir,{recursive:true});p={frames:120,active:4,fps:30};
  if(job){
   p={frames:job.frames,active:job.frames/30,fps:30};
   fs.copyFileSync(jobFile(job.shots),path.join(dir,n==='cartoon2d'?'shots.js':'src/shots.js'));
   if(n==='cartoon2d')fs.writeFileSync(path.join(dir,'words.js'),'const WORDS='+JSON.stringify(job.words)+';\n');
  }
  if(baseline){
   const upstream=path.join(source,'skills',n==='cartoon2d'?'stick-figure/engine/template/web':'zach-d-films/engine');
   const original=n==='cartoon2d'?['lib.js','chars.js','env.js','main.js','index.html']:['src/human.js','src/anim.js','src/materials.js','src/textures.js','src/props.js','src/main.js','index.html'];
   for(const file of original)fs.copyFileSync(path.join(upstream,file),path.join(dir,file));
  }
  if(n==='cartoon3d')link(path.join(deps,'node_modules'),path.join(dir,'node_modules'));
 }else{
  if(n==='graph'){
   fs.mkdirSync(dir);
   const spec={label:'Followers',values:[1.2,2.1,3.4,5,9,24,51,78,100],labels:'Jan Feb Mar Apr May Jun Jul Aug Sep'.split(' '),final:100000,prefix:'',suffix:'',decimals:0,dark:false};
   const html=fs.readFileSync(path.join(source,'skills/graph/template.html'),'utf8').replace('__SPEC__',JSON.stringify(spec)).replaceAll('__DURATION__','4');
   fs.writeFileSync(path.join(dir,'index.html'),html);p={frames:120,active:4,fps:30};
  }else{
  p=JSON.parse(exec('python3',['-c','import json,sys; from spec import prepare; print(json.dumps(prepare(sys.argv[1],json.loads(sys.argv[3]),sys.argv[2])))',n,dir,JSON.stringify(job?job.spec:{})]));
  if(baseline){
   const spec=JSON.parse(exec('python3',['-c','import json,sys; from spec import resolve; print(json.dumps(resolve(sys.argv[1],{})[0]))',n]));
   const html=fs.readFileSync(path.join(source,'skills',sourceNames[n],'template.html'),'utf8').replace('__SPEC__',JSON.stringify(spec)).replaceAll('__DURATION__',String(p.active));
   fs.writeFileSync(path.join(dir,'index.html'),html);
  }
  }
  if(['graph','steps','branching','science'].includes(n))link(path.join(deps,'vendor','gsap.min.js'),path.join(dir,'vendor','gsap.min.js'));
  else{
   const build=path.join(deps,'node_modules','three','build');
   for(const f of fs.readdirSync(build))if(f.endsWith('.js'))link(path.join(build,f),path.join(dir,'vendor','three',f));
   link(path.join(deps,'node_modules','three','examples','jsm'),path.join(dir,'vendor','three','addons'));
  }
 }
 link(path.join(deps,'fonts'),path.join(dir,'fonts'));
 return {dir,...p};
}
const types={'.html':'text/html','.js':'text/javascript','.woff2':'font/woff2','.ttf':'font/ttf'};
const allNames=['steps','branching','route','exploded','science','retro','voxel','cartoon2d','cartoon3d'];
const only=job?[job.scene]:process.env.ADF_ANIMATION_ONLY?.split(',').filter(Boolean);
if(only?.some(n=>!allNames.includes(n)&&n!=='graph'))throw Error('unknown scene selection');
const names=only?allNames.filter(n=>only.includes(n)):allNames;
const graphSelected=!only||only.includes('graph');
const replayScenes=new Set(['steps','science']);
function persist(){fs.writeFileSync(path.join(out,'receipt.json'),JSON.stringify(results,null,2));console.log(results);if(results.some(r=>r.status!=='PASS'))process.exitCode=1;}
async function run(){
 if(!job){
 record('source-preflight',()=>exec('python3',['tools/analyze/source_intake.py','https://github.com/artemnovitckii/claude-animation-skills','--revision','86f70106c9aeae1334184467da5776c533ada3bc','--adf-revision',exec('git',['rev-parse','HEAD'],root).trim()],root));
 if(results[0].status!=='PASS'){persist();return;}
 if(source){
  record('source-pin',()=>{const sha=exec('git',['rev-parse','HEAD'],source).trim();if(sha!=='86f70106c9aeae1334184467da5776c533ada3bc'||exec('git',['status','--porcelain','--untracked-files=no'],source).trim())throw Error('source mismatch');return sha;});
  if(results.at(-1).status!=='PASS'){persist();return;}
 }
 record('candidate-unit',()=>exec('python3',['-m','unittest','discover','-s',here,'-p','test_*.py','-v']));
 if(graphSelected)record('graph',()=>exec('python3',[path.join(here,'../graph/proof.py'),path.join(out,'graph')]));
 }
 let browser,server;
 try{
 const {chromium}=require(path.join(deps,'node_modules','playwright'));
 server=http.createServer((req,res)=>{
  try{const url=new URL(req.url,'http://localhost'),rel=decodeURIComponent(url.pathname).replace(/^\/+/,''),f=path.resolve(out,rel);
   if(!f.startsWith(out+path.sep)||!fs.statSync(f).isFile())throw Error();
   const ext=path.extname(f);if(!types[ext])throw Error();
   const real=fs.realpathSync(f),allow=[fs.realpathSync(out),fs.realpathSync(deps)];
   if(!allow.some(x=>real.startsWith(x+path.sep)))throw Error();
   res.setHeader('Content-Type',types[ext]);fs.createReadStream(f).pipe(res);
  }catch{res.statusCode=404;res.end();}
 });
 await new Promise(r=>server.listen(0,'127.0.0.1',r));
 browser=await chromium.launch({headless:true,chromiumSandbox:true});
 for(const [n,baseline] of [...names.map(n=>[n,false]),...(source?[...(graphSelected?['graph']:[]),...names].map(n=>[n,true]):[])]){
  const key=baseline?'source-'+n:n;
  let page;
  try{
   const p=stage(n,baseline),native=n==='cartoon3d'?[720,1280]:[1080,1920],port=server.address().port;
   page=await browser.newPage({viewport:{width:native[0],height:native[1]},deviceScaleFactor:1});
   const errors=[];
   page.on('pageerror',e=>errors.push(String(e)));page.on('requestfailed',r=>errors.push(r.url()));page.on('response',r=>{if(r.status()>=400)errors.push(r.url());});
   await page.route('**/*',route=>{const u=new URL(route.request().url());return u.hostname==='127.0.0.1'&&Number(u.port)===port?route.continue():route.abort();});
   const url='http://127.0.0.1:'+port+'/'+key+'/index.html?render';
   async function load(){
    await page.goto(url,{waitUntil:'domcontentloaded'});
    await page.evaluate(async()=>{await document.fonts.ready;if(window.ready)await window.ready;for(const font of document.fonts)if(font.status==='error')throw Error('font failed '+font.family);});
   }
   await load();
   if(job&&n.startsWith('cartoon')){
    const actual=await page.evaluate(n=>n==='cartoon2d'?{duration:window.DUR,frames:window.TOTAL_FRAMES}:{duration:window.DURATION},n);
    if(!Number.isFinite(actual.duration)||Math.abs(actual.duration-p.active)>1e-7||(n==='cartoon2d'&&actual.frames!==p.frames))throw Error('authored duration mismatch');
   }
   const seek=async f=>{
    await page.evaluate(({n,f,t})=>{
     if(n==='cartoon2d'){if(typeof window.renderFrame!=='function')throw Error('missing renderer');window.renderFrame(f);}
     else if(n==='cartoon3d'){if(typeof window.renderAt!=='function')throw Error('missing renderer');window.renderAt(t);}
     else if(window.__timelines?.main){window.__timelines.main.pause().seek(t,false);}
     else{if(!document.querySelector('canvas'))throw Error('missing 3D scene');window.dispatchEvent(new CustomEvent('hf-seek',{detail:{time:t}}));}
    },{n,f,t:Math.min(f/30,p.active-1e-6)});
   };
   const snap=()=>page.screenshot({animations:'allow',type:'png'});
   const mid=Math.floor(p.frames/2);
   const direct=async f=>{await seek(f);return snap();};
   const d0=await direct(0),dm=await direct(mid),de=await direct(p.frames-1),dr=await direct(mid);
   const nativeSeek={repeat_equal:hash(dm)===hash(dr),end_changed:hash(d0)!==hash(de),asset_errors:[...errors],hashes:[d0,dm,de,dr].map(hash)};
   if(replayScenes.has(n)){
    console.log(JSON.stringify({scene:key,native_seek:nativeSeek}));
    if(errors.length)throw Error('native asset errors: '+errors.join('; '));
    await load();
   }
   let last=-1;
   const draw=async f=>{
    if(!replayScenes.has(n))return direct(f);
    if(f<last){await load();last=-1;}
    for(let i=last+1;i<=f;i++)await seek(i);
    last=f;
    return snap();
   };
   const first=await draw(0),m=await draw(mid),end=await draw(p.frames-1),again=await draw(mid);
   const observed={repeat_equal:hash(m)===hash(again),end_changed:hash(first)!==hash(end),asset_errors:[...errors],hashes:[first,m,end,again].map(hash)};
   fs.writeFileSync(path.join(p.dir,'seek-diagnostic.json'),JSON.stringify({nativeSeek,observed,policy:replayScenes.has(n)?'canonical-forward-replay':'direct'},null,2));
   for(const [label,buf] of Object.entries({first,mid:m,end,repeat:again}))fs.writeFileSync(path.join(p.dir,label+'.png'),buf);
   if(errors.length||!observed.repeat_equal||!observed.end_changed)throw Error('frame/asset check '+JSON.stringify(observed));
   fs.writeFileSync(path.join(p.dir,'preview.png'),end);
   const frames=path.join(p.dir,'frames');fs.mkdirSync(frames);
   for(let i=0;i<p.frames;i++)fs.writeFileSync(path.join(frames,String(i).padStart(5,'0')+'.png'),await draw(i));
   if(errors.length)throw Error(errors.join('; '));
   const video=path.join(p.dir,'out.mp4');
   exec('ffmpeg',['-v','error','-framerate','30','-i',path.join(frames,'%05d.png'),'-vf','scale=1080:1920:flags=lanczos','-c:v','libx264','-pix_fmt','yuv420p','-threads','4',video]);
   exec('python3',[path.join(here,'../../frame_observation.py'),video,String(p.frames),'30','--geometry','1080','1920']);
   exec('ffmpeg',['-v','error','-xerror','-i',video,'-f','null','-']);
   const audio=job?.audio?JSON.parse(exec('python3',[path.join(here,'mux.py'),video,jobFile(job.audio),path.join(p.dir,'with-audio.mp4'),String(p.frames)])):null;
   results.push({name:key,status:'PASS',frames:p.frames,random_access:'PASS',native_seek:nativeSeek,seek_policy:replayScenes.has(n)?'canonical-forward-replay':'direct',audio:audio??'silent picture',semantic_parity:'UNKNOWN'});
  }catch(e){results.push({name:key,status:'FAIL_OR_BLOCKED',reason:String(e),semantic_parity:'UNKNOWN'});}
  finally{if(page)await page.close();}
 }
 }catch(e){results.push({name:'browser-provider',status:'FAIL_OR_BLOCKED',reason:String(e)});}
 finally{if(browser)await browser.close();if(server?.listening)await new Promise(r=>server.close(r));persist();}
}
run().catch(e=>{results.push({name:'batch',status:'FAIL_OR_BLOCKED',reason:String(e)});persist();});
