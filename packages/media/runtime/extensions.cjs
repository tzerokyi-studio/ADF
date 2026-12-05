const assert=require('node:assert/strict');
const path=require('node:path');
const {execFileSync}=require('node:child_process');
const {selectComposition,renderStill,renderMedia}=require('@remotion/renderer');
const {parseSrt,createTikTokStyleCaptions}=require('@remotion/captions');
function raw(file){return execFileSync('ffmpeg',['-nostdin','-v','error','-i',file,'-map','0:v:0','-pix_fmt','rgb24','-fps_mode','passthrough','-threads','1','-f','rawvideo','-'],{maxBuffer:4*1024*1024});}
function pixel(b,x,y,f=0){const i=(f*96*64+y*96+x)*3;return [...b.subarray(i,i+3)];}
function bright(b,x,y){return pixel(b,x,y).every(v=>v>180)}
function dark(b,x,y){return pixel(b,x,y).every(v=>v<30)}
module.exports=async function({serveUrl,browserExecutable}){
 const errors=[];
 async function run(name,fn){try{await fn();console.log('ADF_REMOTION_EFFECT_PASS='+name)}catch(e){errors.push(name);console.error('ADF_REMOTION_EFFECT_FAIL='+name,e.stack||e)}}
 async function stills(id,frames,options={}){
   const composition=await selectComposition({serveUrl,id,browserExecutable,...options});
   const images=[];
   for(const [i,frame] of frames.entries()){
     const output=path.resolve(id+i+'.png');
     await renderStill({serveUrl,composition,browserExecutable,frame,output,imageFormat:'png',...options});
     images.push(raw(output));
   }
   return images;
 }
 await run('caption-parser-page',async()=>{
  const {captions}=parseSrt({input:'1\n00:00:00,000 --> 00:00:00,200\nA\n\n2\n00:00:00,300 --> 00:00:00,500\nB\n',strict:true});
  assert.deepEqual(captions.map(x=>[x.text,x.startMs,x.endMs]),[['A',0,200],['B',300,500]]);
  assert.throws(()=>parseSrt({input:'1\n00:00:00,400 --> 00:00:00,200\nA\n',strict:true}));
  const {pages}=createTikTokStyleCaptions({captions:[{...captions[0],pageBreakAfter:true},{...captions[1],text:' B'}],combineTokensWithinMilliseconds:1000});
  assert.deepEqual(pages.map(x=>[x.text,x.startMs,x.durationMs]),[['A',0,300],['B',300,200]]);
 });
 await run('layout',async()=>{const [b]=await stills('LayoutProof',[0]);assert(bright(b,10,10));assert(dark(b,80,10))});
 await run('caption-active-token',async()=>{
   const imgs=await stills('CaptionProof',[3,0,2,5,3]);
   for(const [i,active] of [1,0,-1,-1,1].entries()){
     assert.equal(bright(imgs[i],35,25),active===0);
     assert.equal(bright(imgs[i],75,25),active===1);
   }
   assert.deepEqual(imgs[0],imgs[4]);
 });
 await run('transition',async()=>{
   const imgs=await stills('FadeProof',[0,5,9]);
   assert.deepEqual(pixel(imgs[0],40,30),[255,0,0]);
   const mid=pixel(imgs[1],40,30);assert(mid[0]>0&&mid[2]>0,JSON.stringify(mid));
   assert.deepEqual(pixel(imgs[2],40,30),[0,0,255]);
 });
 await run('lottie',async()=>{
   const imgs=await stills('LottieProof',[4,0,2,4]);
   assert(bright(imgs[0],80,32)&&dark(imgs[0],16,32));
   assert(bright(imgs[1],16,32)&&dark(imgs[1],80,32));
   assert(bright(imgs[2],48,32));
   assert.deepEqual(imgs[0],imgs[3]);
 });
 await run('three',async()=>{
   const imgs=await stills('ThreeProof',[4,0,2,4],{chromiumOptions:{gl:'swangle'}});
   assert(bright(imgs[0],68,32)&&dark(imgs[0],28,32));
   assert(bright(imgs[1],28,32)&&dark(imgs[1],68,32));
   assert(bright(imgs[2],48,32));
   assert.deepEqual(imgs[0],imgs[3]);
 });
 assert.deepEqual(errors,[],'failed independent effects: '+errors.join(','));
};
