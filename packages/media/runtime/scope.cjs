const assert=require('node:assert/strict');
const path=require('node:path');
const fs=require('node:fs');
const {execFileSync}=require('node:child_process');
const {selectComposition,renderStill,renderMedia}=require('@remotion/renderer');
const {springTiming}=require('@remotion/transitions');
const ff=args=>execFileSync('ffmpeg',['-nostdin','-v','error',...args],{maxBuffer:4*1024*1024});
const raw=f=>ff(['-i',f,'-map','0:v:0','-pix_fmt','rgb24','-fps_mode','passthrough','-threads','1','-f','rawvideo','-']);
const pix=(b,x,y)=>[...b.subarray((y*96+x)*3,(y*96+x)*3+3)];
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
 await run('transition-presentations',async()=>{
   const r=[255,0,0],b=[0,0,255];
   const natural=springTiming({config:{damping:200}}).getDurationInFrames({fps:30});
   assert(Number.isInteger(natural)&&natural>0);
   for(const kind of ['slide-left','slide-right','slide-top','slide-bottom','wipe','flip','clock']){
     const {composition,images}=await stills('TransitionMatrix',[0,4,7,4],{kind,natural:false},kind);
     assert.equal(composition.durationInFrames,8);
     near(pix(images[0],48,32),r);near(pix(images[2],48,32),b);
     assert.notDeepEqual(images[1],images[0]);assert.notDeepEqual(images[1],images[2]);assert.deepEqual(images[1],images[3]);
     if(kind==='slide-left'||kind==='wipe'){near(pix(images[1],12,32),b);near(pix(images[1],84,32),r)}
     if(kind==='slide-right'){near(pix(images[1],12,32),r);near(pix(images[1],84,32),b)}
     if(kind==='slide-top'){near(pix(images[1],48,8),b);near(pix(images[1],48,56),r)}
     if(kind==='slide-bottom'){near(pix(images[1],48,8),r);near(pix(images[1],48,56),b)}
   }
   const {images}=await stills('TransitionMatrix',[0,3,7],{kind:'slide-left',natural:true},'spring');
   near(pix(images[0],48,32),r);near(pix(images[2],48,32),b);assert.notDeepEqual(images[1],images[0]);
 });
 await run('negative-trim-nested-delay',async()=>{
   const {images}=await stills('TrimNegative',[0,1,2,3,4,5,2]);
   const k=[0,0,0],g=[0,255,0],b=[0,0,255],w=[255,255,255];
   [k,k,g,b,w,k,g].forEach((c,i)=>near(pix(images[i],10,10),c));
   assert.deepEqual(images[2],images[6]);
 });
 await run('spring-word-highlight',async()=>{
   const {images}=await stills('SpringHighlight',[0,3,7,3]);
   near(pix(images[0],50,20),[0,0,0]);near(pix(images[2],50,20),[255,255,0]);
   assert.notDeepEqual(images[0],images[1]);assert.deepEqual(images[1],images[3]);
   assert.deepEqual(images[0].subarray(32*96*3),images[2].subarray(32*96*3));
 });
 await run('video-loop-volume',async()=>{
   const composition=await selectComposition({serveUrl,id:'VideoLoop',browserExecutable});
   const outputLocation=path.resolve('video-loop.mkv');
   await renderMedia({serveUrl,composition,browserExecutable,codec:'h264-mkv',audioCodec:'pcm-16',outputLocation,concurrency:1});
   const v=raw(outputLocation);assert.equal(v.length,10*96*64*3);
   const pcm=ff(['-i',outputLocation,'-map','0:a:0','-ac','1','-ar','48000','-f','s16le','-']);
   assert.equal(pcm.length,96000);
   const rms=(a,b)=>{let s=0,n=0;for(let i=Math.floor(a*48000);i<Math.floor(b*48000);i++){s+=pcm.readInt16LE(i*2)**2;n++}return Math.sqrt(s/n)};
   assert(rms(.05,.15)>500&&rms(.55,.65)>500);assert(rms(.25,.35)<150&&rms(.75,.85)<150);
   for(let i=0;i<10;i++){const f=v.subarray(i*96*64*3,(i+1)*96*64*3);near(pix(f,48,32),[255,0,0],30)}
 });
 await run('measured-source-metadata',async()=>{
   const {composition,images}=await stills('SourceMetadata',[0,39]);
   assert.deepEqual([composition.width,composition.height,composition.durationInFrames],[96,64,40]);near(pix(images[1],48,32),[0,255,0]);
 });
 await run('invalid-image-no-output',async()=>{
   const composition=await selectComposition({serveUrl,id:'BadImage',browserExecutable});
   const output=path.resolve('invalid.png');
   await assert.rejects(renderStill({serveUrl,composition,browserExecutable,frame:0,output,timeoutInMilliseconds:5000}));
   assert(!fs.existsSync(output));
 });
 assert.deepEqual(errors,[],'failed scope effects: '+errors.join(','));
};
