export function indexedRGB(indices, palette, overrides = new Map(), protectedIndices = new Set()) {
  if (!(indices instanceof Uint8Array) || !Array.isArray(palette) ||
      palette.length < 1 || palette.length > 256) throw new TypeError("invalid indexed image");
  const valid = c => Array.isArray(c) && c.length === 3 &&
    c.every(v => Number.isInteger(v) && v >= 0 && v <= 255);
  if (!palette.every(valid)) throw new TypeError("invalid RGB palette");
  for (const [i,c] of overrides) {
    if (!Number.isInteger(i) || i < 0 || i >= palette.length || !valid(c)) throw new RangeError("invalid palette override");
  }
  const out = new Uint8ClampedArray(indices.length*4);
  for(let n=0;n<indices.length;n++){
    const i=indices[n];
    if(i>=palette.length) throw new RangeError("undefined palette index");
    const c=protectedIndices.has(i) ? palette[i] : (overrides.get(i) ?? palette[i]);
    out.set([c[0],c[1],c[2],255],n*4);
  }
  return out;
}
const BAYER4=[0,8,2,10,12,4,14,6,3,11,1,9,15,7,13,5];
export function ditherBit(x,y,coverage) {
  if(!Number.isInteger(x)||!Number.isInteger(y)||!(coverage>=0&&coverage<=1)) throw new RangeError("invalid dither input");
  return coverage>(BAYER4[((y%4+4)%4)*4+(x%4+4)%4]+0.5)/16 ? 1 : 0;
}
export function steppedFrame(frame, hold) {
  if(!Number.isSafeInteger(frame)||frame<0||!Number.isSafeInteger(hold)||hold<1) throw new RangeError("invalid pose sampling");
  return Math.floor(frame/hold)*hold;
}
export function isoPoint(x,y,z,scale=1,origin=[0,0]) {
  if(![x,y,z,scale,...origin].every(Number.isFinite)||scale<=0||origin.length!==2) throw new RangeError("invalid projection");
  return [origin[0]+(x-y)*Math.sqrt(3)/2*scale,origin[1]+((x+y)/2-z)*scale];
}
export function meshedGearAngle(driverAngle,driverTeeth,drivenTeeth,phase=0) {
  if(![driverAngle,phase].every(Number.isFinite)||![driverTeeth,drivenTeeth].every(n=>Number.isSafeInteger(n)&&n>0)) throw new RangeError("invalid gear ratio");
  return phase-driverAngle*driverTeeth/drivenTeeth;
}
export function fourierSquare(phase, terms) {
  if(!Number.isFinite(phase)||!Number.isSafeInteger(terms)||terms<1||terms>4096) throw new RangeError("invalid harmonic count");
  let result=0;
  for(let k=0;k<terms;k++){const h=2*k+1; result+=Math.sin(h*phase)/h;}
  return 4*result/Math.PI;
}
export function logZoom(value,start,end) {
  if(![value,start,end].every(v=>Number.isFinite(v)&&v>0)||start===end) throw new RangeError("invalid log scale");
  return (Math.log(value)-Math.log(start))/(Math.log(end)-Math.log(start));
}

export function brushRibbon(points,widths,fraction=1) {
  if(!Array.isArray(points)||points.length<2||points.length!==widths.length||!points.every(p=>p.length===2&&p.every(Number.isFinite))||!widths.every(w=>Number.isFinite(w)&&w>0)||!(fraction>=0&&fraction<=1))throw new RangeError("invalid brush");
  const ds=[0];for(let i=1;i<points.length;i++){const d=Math.hypot(points[i][0]-points[i-1][0],points[i][1]-points[i-1][1]);if(!d)throw new RangeError("duplicate brush point");ds.push(ds[i-1]+d);}
  if(!fraction)return [];
  const end=ds.at(-1)*fraction,ps=[points[0]],ws=[widths[0]];
  for(let i=1;i<points.length;i++){const t=Math.min(1,(end-ds[i-1])/(ds[i]-ds[i-1]));ps.push(points[i-1].map((v,j)=>v+(points[i][j]-v)*t));ws.push(widths[i-1]+(widths[i]-widths[i-1])*t);if(t<1||ds[i]>=end)break;}
  const sides=[[],[]];for(let i=0;i<ps.length;i++){const a=ps[Math.max(0,i-1)],b=ps[Math.min(ps.length-1,i+1)],dx=b[0]-a[0],dy=b[1]-a[1],n=Math.hypot(dx,dy);if(!n)throw new RangeError("undefined tangent");for(let j=0;j<2;j++){const k=(j?1:-1)*ws[i]/(2*n);sides[j].push([ps[i][0]-dy*k,ps[i][1]+dx*k]);}}
  return sides[0].concat(sides[1].reverse());
}
export function inkOverprint(paper,plates) {
  const rgb=c=>Array.isArray(c)&&c.length===3&&c.every(v=>Number.isFinite(v)&&v>=0&&v<=1);
  if(!rgb(paper)||!plates.every(p=>rgb(p.color)&&p.coverage>=0&&p.coverage<=1))throw new RangeError("invalid ink");
  return paper.map((v,i)=>plates.reduce((x,p)=>x*(1-p.coverage+p.color[i]*p.coverage),v));
}
export function halftoneDot(x,y,period,angle,coverage) {
  if(![x,y,period,angle,coverage].every(Number.isFinite)||period<=0||coverage<0||coverage>1)throw new RangeError("invalid screen");
  if(coverage===0||coverage===1)return coverage;
  const c=Math.cos(angle),s=Math.sin(angle),cell=v=>v/period-Math.floor(v/period)-.5;
  return Math.hypot(cell(x*c+y*s),cell(-x*s+y*c))<=Math.sqrt(coverage/Math.PI)?1:0;
}
export function afterglow(age,tau){if(!Number.isFinite(age)||!Number.isFinite(tau)||age<0||tau<=0)throw new RangeError("invalid decay");return Math.exp(-age/tau);}
export function scanlineGain(y,period,luma,amount){if(![y,period,luma,amount].every(Number.isFinite)||period<=0||luma<0||luma>1||amount<0||amount>1)throw new RangeError("invalid scanline");return 1-amount*(1-luma*.5)*(1-Math.cos(2*Math.PI*y/period))/2;}
export function exposureShoulder(x){if(!Number.isFinite(x)||x<0)throw new RangeError("invalid exposure");return -Math.expm1(-x);}
export function streamline(field,seed,t,step,count){
  if(typeof field!=="function"||seed.length!==2||!seed.every(Number.isFinite)||!Number.isFinite(t)||!Number.isFinite(step)||!step||!Number.isSafeInteger(count)||count<0||count>10000)throw new RangeError("invalid streamline");
  let p=[...seed];const out=[p];const v=q=>{const z=field(q[0],q[1],t);if(!Array.isArray(z)||z.length!==2||!z.every(Number.isFinite))throw new RangeError("invalid field");return z;};
  for(let i=0;i<count;i++){const a=v(p),b=v(p.map((x,j)=>x+step*a[j]/2));p=p.map((x,j)=>x+step*b[j]);if(!p.every(Number.isFinite))throw new RangeError("diverged field");out.push(p);}
  return out;
}
export function lodWeights(level){if(!Number.isFinite(level))throw new RangeError("invalid level");const i=Math.floor(level),f=level-i;return [[i,1-f],[i+1,f]];}
export function planeSide(p,n,d){if(p.length!==3||n.length!==3||![...p,...n,d].every(Number.isFinite)||!Math.hypot(...n))throw new RangeError("invalid plane");return p.reduce((a,x,i)=>a+x*n[i],d);}
export function scalarColor(value,lo,hi,colors){if(![value,lo,hi].every(Number.isFinite)||hi<=lo||colors.length<2||!colors.every(c=>c.length===3&&c.every(v=>Number.isFinite(v)&&v>=0&&v<=1)))throw new RangeError("invalid ramp");const x=Math.max(0,Math.min(1,(value-lo)/(hi-lo)))*(colors.length-1),i=Math.min(colors.length-2,Math.floor(x));return colors[i].map((v,j)=>v+(colors[i+1][j]-v)*(x-i));}
export function transmission(lengths,coefficients){if(lengths.length!==coefficients.length||![...lengths,...coefficients].every(x=>Number.isFinite(x)&&x>=0))throw new RangeError("invalid attenuation");return Math.exp(-lengths.reduce((s,x,i)=>s+x*coefficients[i],0));}
export function unitPieces(value,unit){if(!Number.isFinite(value)||!Number.isFinite(unit)||value<0||unit<=0)throw new RangeError("invalid quantity");const x=value/unit;if(!Number.isSafeInteger(Math.floor(x)))throw new RangeError("quantity too large");return {whole:Math.floor(x),partial:x-Math.floor(x)};}
export function cameraPoint(p,center,zoom,origin){if([p,center,origin].some(a=>a.length!==2)||![...p,...center,...origin,zoom].every(Number.isFinite)||zoom<=0)throw new RangeError("invalid camera");return p.map((v,i)=>(v-center[i])*zoom+origin[i]);}
export function pathPoint(points,f){if(points.length<2||!points.every(p=>p.length===2&&p.every(Number.isFinite))||!(f>=0&&f<=1))throw new RangeError("invalid path");const lens=points.slice(1).map((p,i)=>Math.hypot(p[0]-points[i][0],p[1]-points[i][1]));const sum=lens.reduce((a,b)=>a+b,0);if(!sum)throw new RangeError("empty path");let d=sum*f;for(let i=0;i<lens.length;i++){if(lens[i]&&d<=lens[i])return points[i].map((v,j)=>v+(points[i+1][j]-v)*d/lens[i]);d-=lens[i];}return [...points.at(-1)];}
export function hingePoint(p,origin,axis,angle){if([p,origin,axis].some(a=>a.length!==3)||![...p,...origin,...axis,angle].every(Number.isFinite)||!Math.hypot(...axis))throw new RangeError("invalid hinge");const n=axis.map(v=>v/Math.hypot(...axis)),q=p.map((v,i)=>v-origin[i]),dot=q.reduce((s,v,i)=>s+v*n[i],0),cross=[n[1]*q[2]-n[2]*q[1],n[2]*q[0]-n[0]*q[2],n[0]*q[1]-n[1]*q[0]];return q.map((v,i)=>origin[i]+v*Math.cos(angle)+cross[i]*Math.sin(angle)+n[i]*dot*(1-Math.cos(angle)));}
export function circleOfConfusion(depth,focus,aperture){if(![depth,focus,aperture].every(Number.isFinite)||depth<=0||focus<=0||aperture<0)throw new RangeError("invalid lens");return aperture*(1/focus-1/depth);}
export function densityGlyph(tone,ramp){if(!(tone>=0&&tone<=1)||!ramp.length||!ramp.every((r,i)=>typeof r.glyph==="string"&&r.glyph.length&&r.coverage>=0&&r.coverage<=1&&(!i||r.coverage>=ramp[i-1].coverage)))throw new RangeError("invalid measured glyph ramp");return ramp.reduce((best,r)=>Math.abs(tone-r.coverage)<Math.abs(tone-best.coverage)?r:best).glyph;}

export function toothDeposit(pressure,tooth,softness=.1){
  if(![pressure,tooth,softness].every(Number.isFinite)||pressure<0||pressure>1||tooth<0||tooth>1||softness<=0||softness>1)throw new RangeError("invalid deposit");
  if(pressure===0)return 0;if(pressure===1)return 1;
  return Math.max(0,Math.min(1,(tooth+pressure-1)/softness+.5));
}
export function densityTransmission(base,density){
  if(![base,density].every(Number.isFinite)||base<0||base>1||density<0)throw new RangeError("invalid density");
  return density===0?1:Math.pow(base,density);
}
export function revealAmount(time,arrival,transition){
  if(![time,arrival,transition].every(Number.isFinite)||transition<0)throw new RangeError("invalid reveal");
  return transition===0?Number(time>=arrival):Math.max(0,Math.min(1,(time-arrival)/transition));
}
export function penPressure(speed,base,extra,scale){
  if(![speed,base,extra,scale].every(Number.isFinite)||speed<0||base<=0||extra<0||scale<=0)throw new RangeError("invalid pressure");
  return base+extra*Math.exp(-speed/scale);
}
export function radialCopies(points,count,mirror=false){
  if(!Array.isArray(points)||!points.every(p=>p.length===2&&p.every(Number.isFinite))||!Number.isSafeInteger(count)||count<1||count>64)throw new RangeError("invalid copies");
  return Array.from({length:count},(_,i)=>{const theta=2*Math.PI*i/count,c=Math.cos(theta),s=Math.sin(theta);return points.map(([x,y])=>{if(mirror&&i%2)y=-y;return [c*x-s*y,s*x+c*y];});});
}
export function mirrorPoint(point,lineY){
  if(point.length!==2||![...point,lineY].every(Number.isFinite))throw new RangeError("invalid reflection");
  return [point[0],2*lineY-point[1]];
}
export function clipGrade(value,black,white,contrast=0){
  if(![value,black,white,contrast].every(Number.isFinite)||white<=black||contrast<0||contrast>1)throw new RangeError("invalid grade");
  const x=Math.max(0,Math.min(1,(value-black)/(white-black)));
  return x+(3*x*x-2*x*x*x-x)*contrast;
}

export function scaledStroke(width,zoom,exponent,min,max){
  if(![width,zoom,exponent,min,max].every(Number.isFinite)||width<=0||zoom<=0||min<=0||max<min)throw new RangeError("invalid stroke scale");
  return Math.max(min,Math.min(max,width*Math.pow(zoom,exponent)));
}
export function faceTone(base,normal,light,shadow=0.65){
  if([base,normal,light].some(v=>v.length!==3||!v.every(Number.isFinite))||base.some(v=>v<0||v>1)||!Math.hypot(...normal)||!Math.hypot(...light)||!(shadow>=0&&shadow<=1))throw new RangeError("invalid face");
  const dot=normal.reduce((s,v,i)=>s+v*light[i],0)/(Math.hypot(...normal)*Math.hypot(...light));
  const k=shadow+(1-shadow)*Math.max(0,dot);return base.map(v=>v*k);
}
export function edgeClass(depthA,depthB,normalA,normalB,relativeThreshold=.02,cosThreshold=.85){
  const valid=d=>d===null||(Number.isFinite(d)&&d>0);
  if(!valid(depthA)||!valid(depthB)||!(relativeThreshold>0)||!(cosThreshold>=-1&&cosThreshold<=1))throw new RangeError("invalid depth");
  if(depthA===null||depthB===null)return depthA===depthB?"none":"silhouette";
  if(![normalA,normalB].every(n=>n.length===3&&n.every(Number.isFinite)&&Math.hypot(...n)>0))throw new RangeError("invalid normal");
  if(Math.abs(depthA-depthB)/Math.min(depthA,depthB)>relativeThreshold)return "occlusion";
  const dot=normalA.reduce((s,v,i)=>s+v*normalB[i],0)/(Math.hypot(...normalA)*Math.hypot(...normalB));
  return dot<cosThreshold?"crease":"none";
}
export function involutePoint(baseRadius,parameter){
  if(!Number.isFinite(baseRadius)||baseRadius<=0||!Number.isFinite(parameter)||parameter<0)throw new RangeError("invalid involute");
  return [baseRadius*(Math.cos(parameter)+parameter*Math.sin(parameter)),baseRadius*(Math.sin(parameter)-parameter*Math.cos(parameter))];
}
export function trapezoidMove(distance,velocity,acceleration,time){
  if(![distance,velocity,acceleration,time].every(Number.isFinite)||distance<0||velocity<=0||acceleration<=0||time<0)throw new RangeError("invalid travel");
  const peak=Math.min(velocity,Math.sqrt(distance*acceleration)),ramp=peak/acceleration,cruise=peak===0?0:Math.max(0,(distance-peak*ramp)/peak),duration=2*ramp+cruise;
  const t=Math.min(time,duration);let position,v;
  if(t<ramp){position=.5*acceleration*t*t;v=acceleration*t;}
  else if(t<ramp+cruise){position=.5*peak*ramp+peak*(t-ramp);v=peak;}
  else{const remain=duration-t;position=distance-.5*acceleration*remain*remain;v=acceleration*remain;}
  return {position,velocity:v,duration};
}
export function nearestPalette(rgb,palette){
  const valid=c=>Array.isArray(c)&&c.length===3&&c.every(v=>Number.isFinite(v)&&v>=0&&v<=255);
  if(!valid(rgb)||!palette.length||palette.length>256||!palette.every(valid))throw new RangeError("invalid palette");
  const error=c=>c.reduce((s,v,i)=>s+(v-rgb[i])**2,0);let best=0;
  for(let i=1;i<palette.length;i++)if(error(palette[i])<error(palette[best]))best=i;
  return best;
}
export function fresnelWeight(cosine,power){
  if(!Number.isFinite(cosine)||cosine<0||cosine>1||!Number.isFinite(power)||power<=0)throw new RangeError("invalid grazing angle");
  return (1-cosine)**power;
}
export function scanEnvelope(signedDistance,width,trail){
  if(![signedDistance,width,trail].every(Number.isFinite)||width<=0||trail<=0)throw new RangeError("invalid scan");
  return signedDistance<0?{front:0,trail:0}:{front:Math.exp(-((signedDistance/width)**2)),trail:Math.exp(-signedDistance/trail)};
}
export function prefixOffsets(widths){
  if(!Array.isArray(widths)||!widths.every(w=>Number.isFinite(w)&&w>=0))throw new RangeError("invalid widths");
  const out=[0];for(const w of widths){const v=out.at(-1)+w;if(!Number.isFinite(v))throw new RangeError("overflow");out.push(v);}return out;
}
export function shutterTimes(time,fps,angle,samples){
  if(![time,fps,angle].every(Number.isFinite)||time<0||fps<=0||angle<0||angle>360||!Number.isSafeInteger(samples)||samples<1||samples>256)throw new RangeError("invalid shutter");
  const span=angle/360/fps;return Array.from({length:samples},(_,i)=>Math.max(0,time-span/2+span*(i+.5)/samples));
}
export function tubeProfile(normalizedRadius){
  if(!Number.isFinite(normalizedRadius))throw new RangeError("invalid profile");
  return Math.sqrt(Math.max(0,1-normalizedRadius**2));
}
export function focusBand(y,center,halfWidth,amplitude){
  if(![y,center,halfWidth,amplitude].every(Number.isFinite)||halfWidth<0||amplitude<0)throw new RangeError("invalid band");
  return Math.sign(y-center)*Math.min(amplitude,amplitude*Math.max(0,Math.abs(y-center)-halfWidth));
}
export function axialHex(q,r,radius){
  if(!Number.isSafeInteger(q)||!Number.isSafeInteger(r)||!Number.isFinite(radius)||radius<=0)throw new RangeError("invalid hex");
  return [Math.sqrt(3)*(q+r/2)*radius,1.5*r*radius];
}
export function loupePoint(p,center,radius,magnification,distortion=0){
  if([p,center].some(v=>v.length!==2||!v.every(Number.isFinite))||![radius,magnification,distortion].every(Number.isFinite)||radius<=0||magnification<1||Math.abs(distortion)>.5)throw new RangeError("invalid loupe");
  const d=p.map((v,i)=>v-center[i]),r=Math.hypot(...d)/radius;if(r>1)return null;
  return d.map((v,i)=>center[i]+v*(1+distortion*r*r)/magnification);
}
export function dataPoint(x,y,xDomain,yDomain,box){
  if(![x,y,...xDomain,...yDomain,...box].every(Number.isFinite)||xDomain.length!==2||yDomain.length!==2||box.length!==4||xDomain[1]<=xDomain[0]||yDomain[1]<=yDomain[0]||box[2]<=0||box[3]<=0)throw new RangeError("invalid graph");
  return [box[0]+box[2]*(x-xDomain[0])/(xDomain[1]-xDomain[0]),box[1]+box[3]*(1-(y-yDomain[0])/(yDomain[1]-yDomain[0]))];
}
