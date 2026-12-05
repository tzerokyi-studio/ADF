const assert=require('node:assert/strict');
const path=require('node:path');
const fs=require('node:fs');
const {execFileSync}=require('node:child_process');
const {selectComposition,renderStill,renderMedia}=require('@remotion/renderer');
function raw(file){return execFileSync('ffmpeg',['-nostdin','-v','error','-i',file,'-map','0:v:0','-pix_fmt','rgb24','-fps_mode','passthrough','-threads','1','-f','rawvideo','-'],{maxBuffer:4*1024*1024});}
function pixel(b,x,y){const i=(y*96+x)*3;return [...b.subarray(i,i+3)];}
function near(actual,expected){assert(actual.every((v,i)=>Math.abs(v-expected[i])<20),JSON.stringify({actual,expected}))}
module.exports=async({serveUrl,browserExecutable})=>{
 const errors=[];
 async function run(name,fn){try{await fn();console.log('ADF_REMOTION_EFFECT_PASS='+name)}catch(e){errors.push(name);console.error('ADF_REMOTION_EFFECT_FAIL='+name,e.stack||e)}}
 async function stills(id,frames){
   const composition=await selectComposition({serveUrl,id,browserExecutable});
   const images=[];
   for(const [i,frame] of frames.entries()){
     const output=path.resolve(id+i+'.png');
     await renderStill({serveUrl,composition,browserExecutable,frame,output,imageFormat:'png'});
     images.push(raw(output));
   }
   return images;
 }
 await run('browser-video-trim-speed',async()=>{
   const imgs=await stills('VideoProof',[0,2,4,5,7,2]);
   const source=raw('public/clip #&.mp4'),stride=96*64*3;
   assert.equal(source.length,20*stride);
   const indices=[null,5,9,11,null,5];
   imgs.forEach((b,i)=>{const j=indices[i];const expected=j===null?[0,0,0]:pixel(source.subarray(j*stride,(j+1)*stride),48,32);const actual=pixel(b,48,32);console.log('video source identity/pixel',i,j,actual,expected);near(actual,expected)});
   assert.deepEqual(imgs[1],imgs[5]);
 });
 await run('animated-gif-end-policies',async()=>{
   const imgs=await stills('GifProof',[0,1,3,4,5,4]);
   const r=[255,0,0],g=[0,255,0],b=[0,0,255],k=[0,0,0];
   const expected=[[r,r,r],[g,g,g],[b,b,b],[r,b,b],[g,b,k],[r,b,b]];
   imgs.forEach((img,i)=>[16,48,80].forEach((x,j)=>near(pixel(img,x,16),expected[i][j])));
   const strictExpected=[r,g,b,k,k,k];
   imgs.forEach((img,i)=>near(pixel(img,16,48),strictExpected[i]));
   assert.deepEqual(imgs[3],imgs[5]);
 });
 await run('mediabunny-sparse',async()=>{const [b]=await stills('SparseProof',[0]);near(pixel(b,48,32),[255,255,255])});
 await run('audio-sequence-volume',async()=>{
   const composition=await selectComposition({serveUrl,id:'AudioProof',browserExecutable});
   const outputLocation=path.resolve('audio.mp4');
   await renderMedia({serveUrl,composition,browserExecutable,codec:'h264',outputLocation,concurrency:1});
   const pcm=execFileSync('ffmpeg',['-nostdin','-v','error','-i',outputLocation,'-map','0:a:0','-ac','1','-ar','48000','-f','s16le','-'],{maxBuffer:1024*1024});
   const rms=(start,end)=>{let sum=0,n=0;for(let i=Math.floor(start*48000);i<Math.floor(end*48000);i++){sum+=pcm.readInt16LE(i*2)**2;n++}return Math.sqrt(sum/n)};
   assert(pcm.length>=48000*2);
   assert(rms(.05,.15)<100);
   assert(rms(.35,.55)>500&&rms(.35,.55)<2200);
   assert(rms(.85,.95)<100);
 });
 await run('shared-keep-plan-handoff',async()=>{
   const inputProps=JSON.parse(fs.readFileSync('handoff.json','utf8'));
   assert.deepEqual(inputProps,{frames:15,intervals:[[3,5],[5,7]]});
   const composition=await selectComposition({serveUrl,id:'HandoffProof',browserExecutable,inputProps});
   assert.deepEqual([composition.width,composition.height,composition.fps,composition.durationInFrames],[96,64,10,15]);
   const outputLocation=path.resolve('handoff.mp4');
   await renderMedia({serveUrl,composition,browserExecutable,inputProps,codec:'h264',outputLocation,concurrency:1});
   const data=raw(outputLocation),source=raw('public/kept.mp4'),stride=96*64*3;
   assert.equal(data.length,15*stride);
   assert.equal(source.length,data.length);
   for(let i=0;i<15;i++){
     const a=data.subarray(i*stride,(i+1)*stride),b=source.subarray(i*stride,(i+1)*stride);
     near(pixel(a,48,32),pixel(b,48,32));
     near(pixel(a,10,10),i>=3&&i<7?[255,255,255]:pixel(b,10,10));
   }
   const pcm=execFileSync('ffmpeg',['-nostdin','-v','error','-i',outputLocation,'-map','0:a:0','-ac','1','-ar','48000','-f','s16le','-'],{maxBuffer:1024*1024});
   assert(pcm.length/2>=72000&&pcm.length/2<=73024,JSON.stringify({samples:pcm.length/2}));
   for(const [start,end,frequency] of [[.1,.4,220],[.6,.9,660],[1.1,1.4,880]]){
     let n=0;for(let i=Math.ceil(start*48000)+1;i<Math.floor(end*48000);i++)if(pcm.readInt16LE((i-1)*2)<=0&&pcm.readInt16LE(i*2)>0)n++;
     assert(Math.abs(n/(end-start)-frequency)<10,JSON.stringify({start,n,frequency}));
   }
 });
 assert.deepEqual(errors,[],'failed media effects: '+errors.join(','));
};
