const assert=require('node:assert/strict');
const fs=require('node:fs');
const path=require('node:path');
const http=require('node:http');
const {createHash}=require('node:crypto');
const {chromium}=require('playwright-core');
const {ensureBrowser}=require('@remotion/renderer');
const root=path.resolve('node_modules/@remotion/whisper-web');
const model=path.resolve('models/ggml-tiny.en.bin');
const speech=path.resolve('speech.wav');
const preview=path.resolve('preview.js');
const mediaTypes={'.mjs':'text/javascript','.js':'text/javascript','.wasm':'application/wasm','.wav':'audio/wav','.bin':'application/octet-stream'};
const server=http.createServer((req,res)=>{
 const url=new URL(req.url,'http://127.0.0.1');
 res.setHeader('Cross-Origin-Opener-Policy','same-origin');
 res.setHeader('Cross-Origin-Embedder-Policy','credentialless');
 res.setHeader('Cross-Origin-Resource-Policy','same-origin');
 if(url.pathname==='/'){
   res.setHeader('Content-Type','text/html');
   res.end('<!doctype html><div id="root"></div><script src="/preview.js"></script>');return;
 }
 let file;
 if(url.pathname==='/model.bin')file=model;
 else if(url.pathname==='/speech.wav')file=speech;
 else if(url.pathname==='/preview.js')file=preview;
 else if(url.pathname.startsWith('/wasm/')){
   const local=path.resolve(root,decodeURIComponent(url.pathname.slice(6)));
   if(local.startsWith(root+path.sep))file=local;
 }
 if(!file||!fs.existsSync(file)||!fs.statSync(file).isFile()){res.statusCode=404;res.end();return}
 const actual=fs.realpathSync(file);
 if(file.startsWith(root+path.sep)&&!actual.startsWith(fs.realpathSync(root)+path.sep)){res.statusCode=403;res.end();return}
 res.setHeader('Content-Type',mediaTypes[path.extname(file)]||'application/octet-stream');
 res.setHeader('Content-Length',fs.statSync(file).size);
 fs.createReadStream(file).pipe(res);
});
(async()=>{
 await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));
 const origin='http://127.0.0.1:'+server.address().port;
 const status=await ensureBrowser(process.env.ADF_CHROMIUM?{browserExecutable:process.env.ADF_CHROMIUM}:{});
 const browser=await chromium.launch({executablePath:status.path,headless:true});
 const errors=[];
 async function run(name,fn){try{await fn();console.log('ADF_BROWSER_EFFECT_PASS='+name)}catch(e){errors.push(name);console.error('ADF_BROWSER_EFFECT_FAIL='+name,e.stack||e)}}
 try{
   const context=await browser.newContext({viewport:{width:320,height:180},deviceScaleFactor:1});
   await context.route('**/*',route=>{const u=new URL(route.request().url());return u.origin===origin||u.hostname==='fonts.gstatic.com'?route.continue():route.abort()});
   const page=await context.newPage();page.on('console',msg=>{if(msg.type()==='error')console.log('browser:',msg.text())});
   await page.goto(origin);
   await page.waitForFunction(()=>typeof window.seek==='function');
   await run('player-premount-postmount',async()=>{
     async function inspect(frame,local,opacity){
       await page.evaluate(f=>window.seek(f),frame);
       await page.waitForFunction(({local,opacity})=>{
         const e=document.querySelector('#preview-child');
         if(local===null)return e===null;
         if(!e||Number(e.dataset.frame)!==local)return false;
         let o=1;for(let a=e;a;a=a.parentElement)o*=Number(getComputedStyle(a).opacity);
         return Math.abs(o-opacity)<.001;
       },{local,opacity},{timeout:5000});
     }
     await inspect(0,null,0);await inspect(2,0,0);await inspect(4,0,1);await inspect(5,1,1);await inspect(7,2,0);await inspect(8,null,0);await inspect(4,0,1);
   });
   await run('google-font-subset-weights',async()=>{
     const result=await page.evaluate(()=>window.loadPublicFont());
     console.log('ADF_GOOGLE_FONT='+JSON.stringify(result));
     assert(result.check&&result.width>0&&result.faces.includes('400')&&result.faces.includes('700'));
   });
   await run('actual-wasm-asr',async()=>{
     assert.equal(createHash('sha256').update(fs.readFileSync(model)).digest('hex'),'921e4cf8686fdd993dcd081a5da5b6c365bfde1162e72b08d75ac75289920b1f');
     const result=await page.evaluate(async()=>{
       const p=await import('/wasm/dist/esm/index.mjs');
       const check=await p.canUseWhisperWeb('tiny.en');
       if(!check.supported)throw Error(JSON.stringify(check));
       const realFetch=window.fetch.bind(window);
       window.fetch=(input,init)=>realFetch(String(input)==='https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-tiny.en.bin'?'/model.bin':input,init);
       try{
         const first=await p.downloadWhisperModel({model:'tiny.en',onProgress:()=>{}});
         const second=await p.downloadWhisperModel({model:'tiny.en',onProgress:()=>{}});
         if(first.alreadyDownloaded||!second.alreadyDownloaded)throw Error('model cache mismatch');
         const channelWaveform=await p.resampleTo16Khz({file:await (await fetch('/speech.wav')).blob(),logLevel:'error'});
         const out=await p.transcribe({channelWaveform,model:'tiny.en',language:'en',threads:4,logLevel:'error'});
         const {captions}=p.toCaptions({whisperWebOutput:out});
         await p.deleteModel('tiny.en');
         return {isolated:crossOriginIsolated,samples:channelWaveform.length,text:out.transcription.map(x=>x.text).join(' '),captions,loaded:await p.getLoadedModels()};
       }finally{window.fetch=realFetch}
     });
     const words=result.text.toLowerCase().replace(/[^a-z ]/g,'').replace(/\s+/g,' ');
     console.log('ADF_WASM_TRANSCRIPT='+words);
     assert(result.isolated&&result.samples>100000&&result.samples<200000);
     assert(words.includes('fellow americans')&&words.includes('your country'));
     assert(result.captions.length>4);
     for(const c of result.captions)assert(Number.isFinite(c.startMs)&&Number.isFinite(c.endMs)&&c.startMs>=0&&c.endMs>=c.startMs&&c.endMs<=12000);
     assert(!result.loaded.includes('tiny.en'));
   });
   await context.close();
 }finally{await browser.close();await new Promise(resolve=>server.close(resolve))}
 assert.deepEqual(errors,[],'failed browser effects: '+errors.join(','));
})().catch(e=>{console.error(e);server.close();process.exitCode=1});
