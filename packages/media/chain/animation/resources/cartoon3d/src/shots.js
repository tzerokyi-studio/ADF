import * as THREE from 'three';
import {makeHuman} from './human.js';
import {cam,place,range} from './anim.js';
export const DURATION=4;
export const CAPTIONS=[[0,'A heavy box',2],[2,'Use a ramp',4]];
export const FADES=[];
function build({makeStage},ramp){
 const scene=makeStage({shadowSize:4});const camera=cam(36);
 const human=makeHuman('vest');human.root.position.set(-.75,0,0);scene.add(human.root);
 const box=new THREE.Mesh(new THREE.BoxGeometry(.5,.5,.5),new THREE.MeshStandardMaterial({color:0xf2b252}));box.castShadow=true;scene.add(box);
 if(ramp){const board=new THREE.Mesh(new THREE.BoxGeometry(1.5,.1,.65),new THREE.MeshStandardMaterial({color:0x5068b5}));board.position.set(.55,.3,0);board.rotation.z=.36;scene.add(board);}
 return {scene,camera,update(t){
  const q=range(t,0,2);human.setPose({rSh:[0,0,-.8],lSh:[0,0,.8],rEl:[-.35,0,0],lEl:[-.35,0,0]});human.setMouth(0);
  box.position.set(.05+.9*q,.25+(ramp ? .33*q : 0),0);
  place(camera,[3.3-.25*q,1.8,4.8],[.1,1,0]);return {bloom:.15};
 }};
}
export const SHOTS=[{start:0,end:2,build:o=>build(o,false)},{start:2,end:4,build:o=>build(o,true)}];
