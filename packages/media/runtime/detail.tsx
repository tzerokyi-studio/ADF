import React,{useState,useEffect} from 'react';
import {AbsoluteFill,Composition,Still,Img,staticFile,useDelayRender,useCurrentFrame,useVideoConfig,spring,interpolate,Easing} from 'remotion';
import {loadFont} from '@remotion/fonts';
import {Audio} from '@remotion/media';

const AssetScene=({fontFile}:{fontFile:string})=>{
 const {delayRender,continueRender,cancelRender}=useDelayRender();
 const [handle]=useState(()=>delayRender('Fixture local face'));
 const [ready,setReady]=useState(false);
 useEffect(()=>{
   (async()=>{
     await loadFont({family:'ADFProofFace',url:staticFile(fontFile)});
     await document.fonts.ready;
     if(![...document.fonts].some(f=>f.family==='ADFProofFace'&&f.status==='loaded'))throw Error('Actual font face not loaded');
     setReady(true);continueRender(handle);
   })().catch(cancelRender);
 },[handle,fontFile,continueRender,cancelRender]);
 return <AbsoluteFill style={{background:'black',color:'white',fontFamily:'ADFProofFace',fontSize:18}}>
  <Img src={staticFile('logo #&.png')} style={{position:'absolute',left:8,top:8,width:16,height:16}}/>
  {ready&&<><div style={{position:'absolute',left:32,top:8,width:16,height:16,background:'white'}}/><div style={{position:'absolute',left:8,top:32}}>ADF face</div></>}
 </AbsoluteFill>;
};
const ChartScene=()=>{
 const f=useCurrentFrame(),{fps}=useVideoConfig();
 const progress=interpolate(f,[0,6],[0,1],{extrapolateLeft:'clamp',extrapolateRight:'clamp',easing:Easing.inOut(Easing.quad)});
 const count=f<3?f:f<5?2:Math.min(4,f-2);
 const text='ABCD'.slice(0,count);
 return <AbsoluteFill style={{background:'black'}}>
  {[0,2].map((delay,i)=><div key={i} style={{position:'absolute',left:8+i*16,bottom:8,width:10,height:Math.round(32*spring({frame:f,fps,delay,durationInFrames:4,config:{damping:20,overshootClamping:true}})),background:'white'}}/>)}
  <svg width="40" height="40" style={{position:'absolute',left:48,top:0}} viewBox="0 0 40 40">
   <circle cx="20" cy="20" r="12" fill="none" stroke="white" strokeWidth="6" pathLength="100" strokeDasharray="100" strokeDashoffset={100*(1-progress)} transform="rotate(-90 20 20)"/>
  </svg>
  <div style={{position:'absolute',left:2,top:0,font:'12px sans-serif',color:'white'}}>{text}<span style={{opacity:f%4<2?1:0}}>|</span></div>
 </AbsoluteFill>;
};
const LoopScene=({behavior}:{behavior:'repeat'|'extend'})=><AbsoluteFill style={{background:'black'}}>
 <Audio src={staticFile('tone.wav')} loop trimAfter={4} loopVolumeCurveBehavior={behavior} volume={f=>f<2?0.5:0} disallowFallbackToHtml5Audio/>
</AbsoluteFill>;
const PitchScene=({tone,src}:{tone:number;src:string})=> <AbsoluteFill style={{background:'black'}}><Audio src={staticFile(src)} toneFrequency={tone} disallowFallbackToHtml5Audio/></AbsoluteFill>;
const DynamicScene=({blue}:{blue:boolean})=><AbsoluteFill style={{background:blue?'blue':'red'}}/>;
export const DetailCompositions=()=> <>
 <Still id="AssetProof" component={AssetScene} width={96} height={64} defaultProps={{fontFile:'fixture-font.ttf'}}/>
 <Composition id="ChartProof" component={ChartScene} fps={10} durationInFrames={9} width={96} height={64}/>
 <Composition id="LoopProof" component={LoopScene} fps={10} durationInFrames={12} width={96} height={64} defaultProps={{behavior:'repeat'}}/>
 <Composition id="PitchProof" component={PitchScene} fps={10} durationInFrames={10} width={96} height={64} defaultProps={{tone:2,src:'tone.wav'}}/>
 <Composition id="DynamicProof" component={DynamicScene} fps={10} durationInFrames={1} width={96} height={64} defaultProps={{blue:false}} calculateMetadata={async({props})=>({props:{blue:!props.blue},width:80,height:48,fps:12,durationInFrames:3,defaultOutName:'fixture.mp4'})}/>
</>;
