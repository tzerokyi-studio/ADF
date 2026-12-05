import React,{useEffect,useState} from 'react';
import {AbsoluteFill,Composition,Sequence,Img,staticFile,useCurrentFrame,useVideoConfig,useDelayRender,spring,interpolate} from 'remotion';
import {TransitionSeries,linearTiming,springTiming} from '@remotion/transitions';
import {slide} from '@remotion/transitions/slide';
import {wipe} from '@remotion/transitions/wipe';
import {flip} from '@remotion/transitions/flip';
import {clockWipe} from '@remotion/transitions/clock-wipe';
import {Video} from '@remotion/media';
import {Input,ALL_FORMATS,UrlSource} from 'mediabunny';
type TransitionKind='slide-left'|'slide-right'|'slide-top'|'slide-bottom'|'wipe'|'flip'|'clock';
const timings=(natural:boolean)=>natural?springTiming({config:{damping:20},durationInFrames:4}):linearTiming({durationInFrames:4});
const Transitions=({kind,natural}:{kind:TransitionKind,natural:boolean})=>{
 const p=kind.startsWith('slide-')?slide({direction:('from-'+kind.slice(6)) as 'from-left'|'from-right'|'from-top'|'from-bottom'}):kind==='wipe'?wipe({direction:'from-left'}):kind==='flip'?flip({direction:'from-left'}):clockWipe({width:96,height:64});
 return <TransitionSeries>
  <TransitionSeries.Sequence durationInFrames={6}><AbsoluteFill style={{background:'red'}}/></TransitionSeries.Sequence>
  <TransitionSeries.Transition presentation={p} timing={timings(natural)}/>
  <TransitionSeries.Sequence durationInFrames={6}><AbsoluteFill style={{background:'blue'}}/></TransitionSeries.Sequence>
 </TransitionSeries>;
};
const Local=()=>{const f=useCurrentFrame();return <div style={{position:'absolute',left:8,top:8,width:16,height:16,background:f===2?'lime':f===3?'blue':'white'}}/>};
const Trim=()=> <AbsoluteFill style={{background:'black'}}><Sequence from={2} durationInFrames={3}><Sequence from={-2} durationInFrames={5} layout="none"><Local/></Sequence></Sequence></AbsoluteFill>;
const Highlight=()=>{
 const f=useCurrentFrame(),{fps}=useVideoConfig();
 const p=spring({frame:f,fps,config:{damping:20},durationInFrames:4,delay:1});
 const w=interpolate(p,[0,1],[0,48],{extrapolateLeft:'clamp',extrapolateRight:'clamp'});
 return <AbsoluteFill style={{background:'black'}}>
 <div style={{position:'absolute',top:8,left:8,width:w,height:16,background:'yellow'}}/>
 <span style={{position:'absolute',top:8,left:8,font:'12px sans-serif',color:'white'}}>Hello</span>
 <span style={{position:'absolute',top:32,left:8,font:'12px sans-serif',color:'white'}}>Other words</span>
 </AbsoluteFill>;
};
const VideoLoop=()=> <AbsoluteFill style={{background:'black'}}><Video src={staticFile('tracks.mp4')} audioStreamIndex={1} loop trimAfter={5} loopVolumeCurveBehavior="repeat" volume={f=>f<2?.5:0} disallowFallbackToOffthreadVideo/></AbsoluteFill>;
const BadImage=()=> <AbsoluteFill><Img src={staticFile('bad.png')}/></AbsoluteFill>;
const MetadataScene=()=> <AbsoluteFill style={{background:'lime'}}/>;
export const ScopeCompositions=()=> <>
 <Composition id="TransitionMatrix" component={Transitions} width={96} height={64} fps={10} durationInFrames={8} defaultProps={{kind:'slide-left' as TransitionKind,natural:false}} calculateMetadata={({props})=>({durationInFrames:12-timings(props.natural).getDurationInFrames({fps:10})})}/>
 <Composition id="TrimNegative" component={Trim} width={96} height={64} fps={10} durationInFrames={7}/>
 <Composition id="SpringHighlight" component={Highlight} width={96} height={64} fps={10} durationInFrames={8}/>
 <Composition id="VideoLoop" component={VideoLoop} width={96} height={64} fps={10} durationInFrames={10}/>
 <Composition id="BadImage" component={BadImage} width={96} height={64} fps={10} durationInFrames={1}/>
 <Composition id="SourceMetadata" component={MetadataScene} width={96} height={64} fps={10} durationInFrames={1} calculateMetadata={async()=>{
   const files=['tracks.mp4','clip #&.mp4'];
   const metadata=await Promise.all(files.map(async f=>{
    const input=new Input({formats:ALL_FORMATS,source:new UrlSource(staticFile(f))});
    try{
      const v=await input.getPrimaryVideoTrack();
      if(!v||!(await v.canDecode()))throw Error('video unavailable');
      const a=await input.getPrimaryAudioTrack();
      if(f==='tracks.mp4'&&(!a||!(await a.canDecode())||Math.abs(await a.computeDuration()-2)>.05))throw Error('primary audio unavailable');
      return {duration:await input.computeDuration(),width:v.displayWidth,height:v.displayHeight};
    }finally{input.dispose()}
   }));
   if(metadata.some(m=>m.width!==96||m.height!==64||Math.abs(m.duration-2)>.05))throw Error(JSON.stringify(metadata));
   return {width:metadata[0].width,height:metadata[0].height,durationInFrames:Math.round(metadata.reduce((s,m)=>s+m.duration,0)*10)};
 }}/>
</>;
