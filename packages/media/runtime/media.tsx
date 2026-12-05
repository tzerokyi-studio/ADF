import React,{useEffect,useState} from 'react';
import {AbsoluteFill,AnimatedImage,Composition,Sequence,staticFile,useDelayRender,useCurrentFrame,Img} from 'remotion';
import {Video,Audio} from '@remotion/media';
import {ALL_FORMATS,Input,UrlSource,VideoSampleSink} from 'mediabunny';

const clip=()=>staticFile('clip #&.mp4');
const VideoScene=()=> <AbsoluteFill style={{background:'black'}}>
  <Sequence from={2} durationInFrames={5}><Video src={clip()} trimBefore={5} trimAfter={15} playbackRate={2} muted disallowFallbackToOffthreadVideo style={{width:96,height:64}}/></Sequence>
</AbsoluteFill>;
const AudioScene=()=> <AbsoluteFill style={{background:'black'}}>
  <Sequence from={2} durationInFrames={6}><Audio src={staticFile('tone.wav')} trimBefore={2} volume={0.5}/></Sequence>
</AbsoluteFill>;
const GifScene=()=> <AbsoluteFill style={{background:'black'}}>
  {(['loop','pause-after-finish','clear-after-finish'] as const).map((loopBehavior,i)=><AnimatedImage key={i} src={staticFile('anim.gif')} width={32} height={32} loopBehavior={loopBehavior} style={{position:'absolute',left:32*i,top:0}}/>)}
  <Sequence durationInFrames={4} layout="none"><AnimatedImage src={staticFile('anim.gif')} width={32} height={32} loopBehavior="clear-after-finish" style={{position:'absolute',left:0,top:32}}/></Sequence>
</AbsoluteFill>;
const HandoffScene=({intervals}:{frames:number,intervals:number[][]})=>{
 const frame=useCurrentFrame();
 return <AbsoluteFill style={{background:'black'}}>
  <Video src={staticFile('kept.mp4')} muted disallowFallbackToOffthreadVideo style={{width:96,height:64}}/>
  <Audio src={staticFile('kept.wav')}/>
  {intervals.some(([a,b])=>a<=frame&&frame<b)&&<div style={{position:'absolute',left:8,top:8,width:16,height:16,background:'white'}}/>}
 </AbsoluteFill>;
};
const SparseScene=()=>{
 const {delayRender,continueRender,cancelRender}=useDelayRender();
 const [handle]=useState(()=>delayRender('Observe synthetic source frames'));
 const [done,setDone]=useState(false);
 useEffect(()=>{
   const input=new Input({formats:ALL_FORMATS,source:new UrlSource(clip())});
   (async()=>{
     const track=await input.getPrimaryVideoTrack();
     if(!track||!(await track.canDecode()))throw Error('browser video track unavailable');
     const duration=await input.computeDuration();
     if(Math.abs(duration-2)>.001||track.displayWidth!==96||track.displayHeight!==64)throw Error('source metadata mismatch');
     const sink=new VideoSampleSink(track);
     const expected=[null,.6,.2,.6],actual:(number|null)[]=[];
     for await(const sample of sink.samplesAtTimestamps([-.1,.65,.2,.65])){
       if(!sample){actual.push(null);continue;}
       try{
         const canvas=document.createElement('canvas');canvas.width=96;canvas.height=64;
         const ctx=canvas.getContext('2d')!;sample.draw(ctx,0,0);
         const p=ctx.getImageData(48,32,1,1).data;
         if(sample.timestamp<.5 ? !(p[0]>200&&p[1]<30) : !(p[1]>200&&p[0]<30))throw Error('sparse frame pixel mismatch');
         actual.push(sample.timestamp);
       }finally{sample.close()}
     }
     if(actual.length!==expected.length||actual.some((x,i)=>x===null||expected[i]===null?x!==expected[i]:Math.abs(x-expected[i]!)>.001))throw Error('sparse timestamps '+JSON.stringify(actual));
     setDone(true);continueRender(handle);
   })().catch(cancelRender).finally(()=>input.dispose());
 },[handle,continueRender,cancelRender]);
 return <AbsoluteFill style={{background:done?'white':'black'}}/>;
};
export const MediaCompositions=()=> <>
 {[[ 'VideoProof', VideoScene, 9],['AudioProof',AudioScene,10],['GifProof',GifScene,8],['SparseProof',SparseScene,1]].map(([id,component,durationInFrames])=><Composition key={id as string} id={id as string} component={component as React.FC} durationInFrames={durationInFrames as number} fps={10} width={96} height={64}/>)}
 <Composition id="HandoffProof" component={HandoffScene} durationInFrames={1} fps={10} width={96} height={64} defaultProps={{frames:1,intervals:[]}} calculateMetadata={({props})=>({durationInFrames:props.frames,props})}/>
</>;
