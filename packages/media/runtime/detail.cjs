const assert=require('node:assert/strict');
const path=require('node:path');
const fs=require('node:fs');
const {execFileSync}=require('node:child_process');
const {selectComposition,renderStill,renderMedia}=require('@remotion/renderer');
const {spring,interpolate,Easing}=require('remotion');
const ff=(args)=>execFileSync('ffmpeg',['-nostdin','-v','error',...args],{maxBuffer:4*1024*1024});
const raw=file=>ff(['-i',file,'-map','0:v:0','-pix_fmt','rgb24','-fps_mode','passthrough','-threads','1','-f','rawvideo','-']);
const pixel=(b,x,y,width=96)=>[...b.subarray((y*width+x)*3,(y*width+x)*3+3)];
const near=(a,b)=>assert(a.every((v,i)=>Math.abs(v-b[i])<20),JSON.stringify({a,b}));
const audio=file=>ff(['-i',file,'-map','0:a:0','-ac','1','-ar','48000','-f','s16le','-']);
const rms=(pcm,a,b)=>{let s=0,n=0;for(let i=Math.floor(a*48000);i<Math.floor(b*48000);i++){s+=pcm.readInt16LE(i*2)**2;n++}return Math.sqrt(s/n)};
module.exports=async({serveUrl,browserExecutable})=>{
 const errors=[];
 async function run(name,fn){try{await fn();console.log('ADF_REMOTION_EFFECT_PASS='+name)}catch(e){errors.push(name);console.error('ADF_REMOTION_EFFECT_FAIL='+name,e.stack||e)}}
 async function still(id,frame,inputProps={},tag=''){
   const composition=await selectComposition({serveUrl,id,browserExecutable,inputProps});
   const output=path.resolve(id+frame+tag+'.png');
   await renderStill({serveUrl,composition,browserExecutable,inputProps,frame,output,imageFormat:'png'});
   return {composition,data:raw(output)};
 }
 async function sound(id,inputProps={},tag=''){
   const composition=await selectComposition({serveUrl,id,browserExecutable,inputProps});
   const outputLocation=path.resolve(id+tag+'.mp4');
   await renderMedia({serveUrl,composition,browserExecutable,inputProps,codec:'h264',outputLocation,concurrency:1});
   return audio(outputLocation);
 }
 await run('spring-interpolation',async()=>{
   const cfg={fps:30,durationInFrames:20,delay:3,config:{damping:10,overshootClamping:true}};
   const v=f=>spring({...cfg,frame:f});
   assert.equal(v(0),0);assert.equal(v(3),0);assert.equal(v(24),1);
   const before=v(8);v(15);assert(before>0&&before<=1);assert.equal(before,v(8));
   assert.equal(interpolate(-1,[0,10],[0,100],{extrapolateLeft:'clamp'}),0);
   assert.equal(interpolate(11,[0,10],[0,100],{extrapolateRight:'clamp'}),100);
   assert.equal(interpolate(2.5,[0,10],[0,100],{easing:Easing.in(Easing.quad)}),6.25);
 });
 await run('actual-font-image-still',async()=>{
   const fontFile=fs.readFileSync('font-file.txt','utf8').trim();
   const {composition,data}=await still('AssetProof',0,{fontFile});
   assert.deepEqual([composition.width,composition.height],[96,64]);
   near(pixel(data,12,12),[0,255,0]);near(pixel(data,36,12),[255,255,255]);
   let ink=0;for(let y=32;y<57;y++)for(let x=8;x<90;x++)if(pixel(data,x,y).some(v=>v>80))ink++;
   assert(ink>20);
 });
 await run('chart-typewriter-frame-sampling',async()=>{
   const a=(await still('ChartProof',0)).data,b=(await still('ChartProof',8)).data,c=(await still('ChartProof',3)).data,d=(await still('ChartProof',8,{},'again')).data;
   near(pixel(a,12,35),[0,0,0]);near(pixel(b,12,35),[255,255,255]);near(pixel(b,28,35),[255,255,255]);
   near(pixel(a,68,8),[0,0,0]);near(pixel(b,68,8),[255,255,255]);
   assert.notDeepEqual(a,c);assert.deepEqual(b,d);
 });
 await run('resolved-dynamic-props',async()=>{
   const {composition,data}=await still('DynamicProof',0,{blue:false});
   assert.deepEqual([composition.width,composition.height,composition.fps,composition.durationInFrames],[80,48,12,3]);
   assert.equal(composition.defaultOutName,'fixture.mp4');assert.equal(data.length,80*48*3);
   near(pixel(data,40,24,80),[0,0,255]);
 });
 await run('audio-loop-volume-curves',async()=>{
   const repeat=await sound('LoopProof',{behavior:'repeat'},'repeat'),extend=await sound('LoopProof',{behavior:'extend'},'extend');
   for(const [a,b] of [[.05,.15],[.45,.55],[.85,.95]])assert(rms(repeat,a,b)>500,JSON.stringify({a,b,rms:rms(repeat,a,b)}));
   for(const [a,b] of [[.25,.35],[.65,.75],[1.05,1.15]])assert(rms(repeat,a,b)<150,JSON.stringify({a,b,rms:rms(repeat,a,b)}));
   assert(rms(extend,.05,.15)>500);assert(rms(extend,.45,.55)<150);assert(rms(extend,.85,.95)<150);
 });
 await run('actual-audio-pitch',async()=>{
   async function observe(tone,src,tag){
     const inputProps={tone,src};
     const composition=await selectComposition({serveUrl,id:'PitchProof',browserExecutable,inputProps});
     const outputLocation=path.resolve('pitch-'+tag+'.wav');
     await renderMedia({serveUrl,composition,browserExecutable,inputProps,codec:'wav',audioCodec:'pcm-16',outputLocation,concurrency:1});
     const pcm=audio(outputLocation);
     const meta=JSON.parse(execFileSync('ffprobe',['-v','error','-show_streams','-show_format','-of','json',outputLocation],{encoding:'utf8'}));
     assert.equal(meta.streams[0].codec_name,'pcm_s16le');
     assert(pcm.length/2>=38400,'insufficient signal for central frequency observation');
     let n=0;for(let i=9601;i<38400;i++)if(pcm.readInt16LE((i-1)*2)<=0&&pcm.readInt16LE(i*2)>0)n++;
     const hz=n/.6;
     assert(rms(pcm,.2,.8)>500);
     const result={tag,tone,src,samples:pcm.length/2,duration:meta.format.duration,hz};
     console.log('ADF_PITCH_PCM='+JSON.stringify(result));
     return result;
   }
   const baseline=await observe(1,'tone.wav','baseline');
   assert.equal(baseline.samples,48000);
   assert(Math.abs(baseline.hz-440)<15);
   const direct=await observe(2,'tone.wav','direct');
   assert(Math.abs(direct.hz-880)<15,JSON.stringify(direct));
   console.log('ADF_PITCH_DIRECT_EXACT_DURATION='+ (direct.samples===48000?'PASS':'FAIL')+' samples='+direct.samples);
   const pre=audio('public/pitch-exact.wav');
   assert.equal(pre.length/2,48000);
   let crossings=0;for(let i=9601;i<38400;i++)if(pre.readInt16LE((i-1)*2)<=0&&pre.readInt16LE(i*2)>0)crossings++;
   assert(Math.abs(crossings/.6-880)<15);
   const composed=await observe(1,'pitch-exact.wav','composed');
   assert.equal(composed.samples,48000,'composed exact-duration obligation');
   assert(Math.abs(composed.hz-880)<15,JSON.stringify(composed));
   console.log('ADF_PITCH_COMPOSED_EXACT_DURATION=PASS');
 });
 assert.deepEqual(errors,[],'failed detail effects: '+errors.join(','));
};
