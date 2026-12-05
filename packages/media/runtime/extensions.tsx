import React from 'react';
import {AbsoluteFill, Composition, useCurrentFrame} from 'remotion';
import {ThreeCanvas} from '@remotion/three';
import {Lottie} from '@remotion/lottie';
import {measureText,fitText,fillTextBox} from '@remotion/layout-utils';
import {TransitionSeries,linearTiming} from '@remotion/transitions';
import {fade} from '@remotion/transitions/fade';
import {createTikTokStyleCaptions} from '@remotion/captions';

const Shape = () => {
  const f=useCurrentFrame();
  return <mesh position={[-1+f/2,0,0]}><boxGeometry args={[0.8,0.8,0.8]}/><meshStandardMaterial color="#ffffff"/></mesh>;
};
const ThreeScene = () => <AbsoluteFill style={{backgroundColor:'black'}}>
  <ThreeCanvas width={96} height={64} orthographic camera={{position:[0,0,5],zoom:20}}><ambientLight intensity={3}/><Shape/></ThreeCanvas>
</AbsoluteFill>;
const vector = {v:'5.13.0',fr:10,ip:0,op:6,w:96,h:64,nm:'fixture',ddd:0,assets:[],layers:[
 {ddd:0,ind:1,ty:1,nm:'square',sw:16,sh:16,sc:'#ffffff',ip:0,op:6,st:0,sr:1,
  ks:{o:{a:0,k:100},r:{a:0,k:0},a:{a:0,k:[8,8,0]},s:{a:0,k:[100,100,100]},
    p:{a:1,k:[{t:0,s:[16,32,0],e:[80,32,0],o:{x:.333,y:.333},i:{x:.667,y:.667}},{t:4,s:[80,32,0]}]}}}
]};
const VectorScene=()=> <AbsoluteFill style={{backgroundColor:'black'}}><Lottie animationData={vector} style={{width:96,height:64}}/></AbsoluteFill>;
const LayoutScene=()=>{
 const word={text:'WWWW',fontFamily:'sans-serif',fontSize:20};
 const w=measureText(word).width;
 const {fontSize}=fitText({text:word.text,fontFamily:word.fontFamily,withinWidth:80});
 const fit=measureText({...word,fontSize}).width;
 if(!(w>0&&Math.abs(fit-80)<1)) throw new Error('layout fit mismatch: '+JSON.stringify({w,fit}));
 const box=fillTextBox({maxBoxWidth:Math.ceil(w),maxLines:1});
 if(box.add(word).exceedsBox||!box.add(word).exceedsBox) throw new Error('overflow mismatch');
 return <AbsoluteFill style={{backgroundColor:'black',color:'white',fontFamily:word.fontFamily,fontSize}}><div style={{position:'absolute',left:8,top:8,width:16,height:16,background:'white'}}/><span style={{position:'absolute',top:32,left:0}}>{word.text}</span></AbsoluteFill>;
};
const CaptionScene=()=>{
 const f=useCurrentFrame(),t=f*100;
 const {pages}=createTikTokStyleCaptions({captions:[
 {text:'A',startMs:0,endMs:200,timestampMs:100,confidence:1,pageBreakAfter:false},
 {text:' B',startMs:300,endMs:500,timestampMs:400,confidence:1,pageBreakAfter:true}
 ],combineTokensWithinMilliseconds:1000});
 return <AbsoluteFill style={{background:'black'}}>{pages[0].tokens.map((x,i)=><span key={i} style={{position:'absolute',left:8+i*40,top:8,width:32,height:24,color:'black',background:t>=x.fromMs&&t<x.toMs?'white':'#333333'}}>{x.text}</span>)}</AbsoluteFill>;
};
const FadeScene=()=> <TransitionSeries><TransitionSeries.Sequence durationInFrames={6}><AbsoluteFill style={{background:'red'}}/></TransitionSeries.Sequence><TransitionSeries.Transition presentation={fade()} timing={linearTiming({durationInFrames:2})}/><TransitionSeries.Sequence durationInFrames={6}><AbsoluteFill style={{background:'blue'}}/></TransitionSeries.Sequence></TransitionSeries>;

export const ExtraCompositions=()=> <>
 {[[ 'ThreeProof', ThreeScene, 5],['LottieProof',VectorScene,5],['LayoutProof',LayoutScene,1],['CaptionProof',CaptionScene,6],['FadeProof',FadeScene,10]].map(([id,component,durationInFrames])=><Composition key={id as string} id={id as string} component={component as React.FC} durationInFrames={durationInFrames as number} fps={10} width={96} height={64}/>)}
</>;
