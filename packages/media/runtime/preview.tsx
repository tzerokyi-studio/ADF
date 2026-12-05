import React,{useRef,useEffect} from 'react';
import {createRoot} from 'react-dom/client';
import {Player,PlayerRef} from '@remotion/player';
import {AbsoluteFill,Sequence,useCurrentFrame} from 'remotion';
import {loadFont} from '@remotion/google-fonts/Roboto';
const Local=()=>{const f=useCurrentFrame();return <div id="preview-child" data-frame={f} style={{position:'absolute',left:8,top:8,width:16,height:16,background:'white'}}/>};
const Scene=()=> <AbsoluteFill style={{background:'black'}}><Sequence from={4} durationInFrames={3} premountFor={2} postmountFor={1}><Local/></Sequence></AbsoluteFill>;
const App=()=>{
 const ref=useRef<PlayerRef>(null);
 useEffect(()=>{
  (window as any).seek=(frame:number)=>ref.current!.seekTo(frame);
  (window as any).loadPublicFont=async()=>{
   const {fontFamily,waitUntilDone}=loadFont('normal',{weights:['400','700'],subsets:['latin']});
   await waitUntilDone();
   await document.fonts.ready;
   const faces=[...document.fonts].filter(f=>f.family.replace(/['"]/g,'')===fontFamily&&f.status==='loaded');
   const div=document.createElement('div');div.style.fontFamily=fontFamily;div.style.fontSize='24px';div.style.fontWeight='700';div.textContent='ADF font';document.body.appendChild(div);
   return {family:fontFamily,faces:faces.map(f=>f.weight),width:div.getBoundingClientRect().width,check:document.fonts.check('700 24px '+fontFamily,'ADF font')};
  };
 },[]);
 return <Player ref={ref} component={Scene} durationInFrames={10} fps={10} compositionWidth={96} compositionHeight={64} style={{width:96,height:64}} controls={false}/>;
};
createRoot(document.getElementById('root')!).render(<App/>);
