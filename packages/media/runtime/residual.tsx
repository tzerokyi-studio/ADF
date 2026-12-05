import React,{useEffect,useState} from 'react';
import {AbsoluteFill,AnimatedImage,Composition,Sequence,Series,Img,staticFile,useCurrentFrame,useDelayRender} from 'remotion';
import {Video} from '@remotion/media';
import {Gif,getGifDurationInSeconds} from '@remotion/gif';
import {Input,ALL_FORMATS,UrlSource,VideoSampleSink} from 'mediabunny';
import './residual.css';

const Local = ()=>{const frame=useCurrentFrame();return <div className="absolute top-2 left-2 h-4 w-4" style={{background:frame===0?'white':frame===1?'lime':'blue'}}/>};
const Nested=()=> <AbsoluteFill style={{background:'black'}}>
  <Sequence from={2} durationInFrames={5} premountFor={2}><Sequence from={1} durationInFrames={4} layout="none"><Local/></Sequence></Sequence>
  <Series><Series.Sequence durationInFrames={4} layout="none"><div style={{position:'absolute',left:48,top:8,width:16,height:16,background:'red'}}/></Series.Sequence><Series.Sequence offset={-1} durationInFrames={4} layout="none"><div style={{position:'absolute',left:56,top:8,width:16,height:16,background:'blue'}}/></Series.Sequence></Series>
</AbsoluteFill>;
const Animate=({format,indices}:{format:string,indices:number[]})=>{
 const f=useCurrentFrame();
 return <AbsoluteFill style={{background:'#202020'}}>
  <AnimatedImage src={staticFile(format==='apng'?'alpha-animated.png':'alpha.'+format)} width={32} height={16} playbackRate={1} fit="contain" style={{position:'absolute',left:0,top:0}}/>
  <Img src={staticFile('decoded-'+indices[f]+'.png')} style={{position:'absolute',left:0,top:32,width:32,height:16}}/>
 </AbsoluteFill>;
};
const Legacy=()=> <AbsoluteFill style={{background:'black'}}><Gif src={staticFile('anim.gif')} width={32} height={32}/></AbsoluteFill>;
const Track=()=> <AbsoluteFill><Video src={staticFile('tracks.mp4')} audioStreamIndex={1} disallowFallbackToOffthreadVideo style={{width:96,height:64}}/></AbsoluteFill>;
const Geometry=()=>{
 const {delayRender,continueRender,cancelRender}=useDelayRender();
 const [handle]=useState(()=>delayRender('VFR display observation'));
 const [done,setDone]=useState(false);
 useEffect(()=>{
  const input=new Input({formats:ALL_FORMATS,source:new UrlSource(staticFile('rot.mp4'))});
  (async()=>{
    const track=await input.getPrimaryVideoTrack();
    if(!track)throw Error('no track');
    const info={width:track.displayWidth,height:track.displayHeight,duration:await input.computeDuration()};
    console.log('ADF_BROWSER_GEOMETRY',info);
    if(info.width!==32||info.height!==128||Math.abs(info.duration-.8)>.001)throw Error('display geometry '+JSON.stringify(info));
    const sink=new VideoSampleSink(track);
    const actual=[];
    for await(const sample of sink.samplesAtTimestamps([.55,.35,.1,.55])){
      if(!sample)throw Error('missing sample');
      try{actual.push(sample.timestamp)}finally{sample.close()}
    }
    if(actual.some((v,i)=>Math.abs(v-[.5,.2,.1,.5][i])>.001)||actual.length!==4)throw Error('VFR '+JSON.stringify(actual));
    setDone(true);continueRender(handle);
  })().catch(cancelRender).finally(()=>input.dispose());
 },[handle,continueRender,cancelRender]);
 return <AbsoluteFill style={{background:done?'white':'black'}}/>;
};
const Slow=()=>{const {delayRender}=useDelayRender();useState(()=>delayRender('intentional pending render'));return <AbsoluteFill style={{background:'white'}}/>};
export const ResidualCompositions=()=> <>
 <Composition id="NestedProof" component={Nested} fps={10} width={96} height={64} durationInFrames={9}/>
 <Composition id="AnimFormats" component={Animate} fps={10} width={96} height={64} durationInFrames={8} defaultProps={{format:'apng',indices:[0,1,1,2,0,1,1,2]}}/>
 <Composition id="LegacyGif" component={Legacy} fps={10} width={96} height={64} durationInFrames={1} calculateMetadata={async()=>({durationInFrames:Math.ceil(10*await getGifDurationInSeconds(staticFile('anim.gif')))})}/>
 <Composition id="TrackProof" component={Track} fps={10} width={96} height={64} durationInFrames={10}/>
 <Composition id="GeometryProof" component={Geometry} fps={10} width={96} height={64} durationInFrames={1}/>
 <Composition id="CancelProof" component={Slow} fps={10} width={96} height={64} durationInFrames={1}/>
</>;
