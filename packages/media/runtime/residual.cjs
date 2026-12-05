const assert=require('node:assert/strict');
const path=require('node:path');
const fs=require('node:fs');
const {execFileSync}=require('node:child_process');
const {selectComposition,renderStill,renderMedia,makeCancelSignal}=require('@remotion/renderer');
const {openAiWhisperApiToCaptions}=require('@remotion/openai-whisper');
const ff=args=>execFileSync('ffmpeg',['-nostdin','-v','error',...args],{maxBuffer:4*1024*1024});
const raw=file=>ff(['-i',file,'-map','0:v:0','-pix_fmt','rgb24','-fps_mode','passthrough','-threads','1','-f','rawvideo','-']);
const pixel=(b,x,y)=>[...b.subarray((y*96+x)*3,(y*96+x)*3+3)];
const near=(a,b,t=20)=>assert(a.every((v,i)=>Math.abs(v-b[i])<t),JSON.stringify({a,b,t}));
module.exports=async({serveUrl,browserExecutable})=>{
 const errors=[];
 async function run(name,fn){try{await fn();console.log('ADF_REMOTION_EFFECT_PASS='+name)}catch(e){errors.push(name);console.error('ADF_REMOTION_EFFECT_FAIL='+name,e.stack||e)}}
 async function stills(id,frames,inputProps={},tag=''){
   const composition=await selectComposition({serveUrl,id,browserExecutable,inputProps});
   const images=[];
   for(const [i,frame] of frames.entries()){
     const output=path.resolve(id+tag+i+'.png');
     await renderStill({serveUrl,composition,browserExecutable,inputProps,frame,output,imageFormat:'png'});
     images.push(raw(output));
   }
   return {composition,images};
 }
 await run('nested-series-tailwind',async()=>{
   const {images}=await stills('NestedProof',[0,2,3,4,6,7,3]);
   const k=[0,0,0],w=[255,255,255],g=[0,255,0],b=[0,0,255],r=[255,0,0];
   [k,k,w,g,b,k,w].forEach((c,i)=>near(pixel(images[i],10,10),c));
   [r,r,r,k,k,k,r].forEach((c,i)=>near(pixel(images[i],50,10),c));
   [r,r,b,b,b,k,b].forEach((c,i)=>near(pixel(images[i],60,10),c));
   assert.deepEqual(images[2],images[6]);
 });
 await run('gif-legacy-duration',async()=>{
   const {composition,images}=await stills('LegacyGif',[0,1,3]);
   assert.equal(composition.durationInFrames,4);
   [[255,0,0],[0,255,0],[0,0,255]].forEach((c,i)=>near(pixel(images[i],16,16),c));
 });
 await run('apng-variable-alpha',async()=>{
   const indices=JSON.parse(fs.readFileSync('animation-indices.json','utf8'));
   const {images}=await stills('AnimFormats',[0,1,2,3,4,2],{format:'apng',indices},'apng');
   const r=[255,0,0],g=[16,144,16],b=[0,0,255],k=[32,32,32];
   [r,g,g,b,r,g].forEach((c,i)=>{near(pixel(images[i],8,40),c);near(pixel(images[i],24,40),k)});
   assert.deepEqual(images[2],images[5]);
   for(const [i,c] of [[0,r],[1,g],[3,b],[4,r]]){near(pixel(images[i],8,8),c);near(pixel(images[i],24,8),k)}
   const direct=pixel(images[2],8,8);
   console.log('ADF_APNG_DIRECT_FRACTIONAL='+JSON.stringify(direct));
   assert(direct[1]>100||direct[2]>200,JSON.stringify(direct));
 });
 for(const format of ['webp','avif'])await run('animated-'+format,async()=>{
   const indices=[0,1,1,2,0,1,1,2];
   const {images}=await stills('AnimFormats',[0,1,2,0],{format,indices},format);
   const r=pixel(images[0],8,8),g=pixel(images[1],8,8),b=pixel(images[2],8,8);
   assert(r[0]>200&&r[1]<50&&r[2]<50,JSON.stringify(r));
   assert(g[1]>g[0]+60&&g[1]>g[2]+60,JSON.stringify(g));
   assert(b[2]>200&&b[0]<50&&b[1]<50,JSON.stringify(b));
   if(format==='webp')for(const image of images)near(pixel(image,24,8),[32,32,32]);
   assert.deepEqual(images[0],images[3]);
 });
 await run('browser-vfr-display',async()=>{const {images}=await stills('GeometryProof',[0]);near(pixel(images[0],48,32),[255,255,255])});
 await run('browser-audio-track-selection',async()=>{
   const composition=await selectComposition({serveUrl,id:'TrackProof',browserExecutable});
   const outputLocation=path.resolve('track.wav');
   await renderMedia({serveUrl,composition,browserExecutable,codec:'wav',audioCodec:'pcm-16',outputLocation,concurrency:1});
   const pcm=ff(['-i',outputLocation,'-ac','1','-ar','48000','-f','s16le','-']);
   assert.equal(pcm.length,96000);
   let n=0;for(let i=9601;i<38400;i++)if(pcm.readInt16LE((i-1)*2)<=0&&pcm.readInt16LE(i*2)>0)n++;
   assert(Math.abs(n/.6-660)<12,JSON.stringify({hz:n/.6}));
 });
 await run('cancel-pending-render',async()=>{
   const composition=await selectComposition({serveUrl,id:'CancelProof',browserExecutable});
   const {cancelSignal,cancel}=makeCancelSignal();
   const output=path.resolve('cancelled.png');
   const timer=setTimeout(cancel,1200);
   try{await assert.rejects(renderStill({serveUrl,composition,browserExecutable,frame:0,output,cancelSignal,timeoutInMilliseconds:8000}),/cancel/i)}
   finally{clearTimeout(timer)}
   assert(!fs.existsSync(output),'cancelled output unexpectedly committed');
   const {images}=await stills('NestedProof',[3],{},'after-cancel');
   near(pixel(images[0],10,10),[255,255,255]);
 });
 await run('cloud-transcript-conversion-offline',async()=>{
   const {captions}=openAiWhisperApiToCaptions({transcription:{text:'Hello, world!',words:[{word:'Hello',start:0,end:.2},{word:'world',start:.3,end:.6}]}});
   assert.equal(captions.map(x=>x.text).join(''),'Hello, world!');
   assert.deepEqual(captions.map(x=>[x.startMs,x.endMs]),[[0,200],[300,600]]);
   assert.throws(()=>openAiWhisperApiToCaptions({transcription:{text:'bad',words:[{word:'bad',start:2,end:1}]}}));
   assert.throws(()=>openAiWhisperApiToCaptions({transcription:{text:'untimed'}}));
   const {captions:segments}=openAiWhisperApiToCaptions({transcription:{text:'Hello',segments:[{text:'Hello',start:0,end:.5}]}});
   assert.deepEqual(segments.map(x=>[x.text,x.startMs,x.endMs]),[['Hello',0,500]]);
 });
 await run('wasm-host-preflight',async()=>{
   const {canUseWhisperWeb}=await import('@remotion/whisper-web');
   const result=await canUseWhisperWeb('tiny.en');
   assert.equal(result.supported,false);
   assert.equal(result.reason,'window-undefined');
   console.log('ADF_WASM_NODE_REFUSAL='+result.reason);
 });
 assert.deepEqual(errors,[],'failed residual effects: '+errors.join(','));
};
