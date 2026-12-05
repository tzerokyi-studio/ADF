const assert = require('node:assert/strict');
const path = require('node:path');
const {execFileSync} = require('node:child_process');
const {bundle} = require('@remotion/bundler');
const {selectComposition, renderMedia, renderStill, ensureBrowser} = require('@remotion/renderer');
const fs = require('node:fs');

function raw(file) {
  return execFileSync('ffmpeg', ['-nostdin','-v','error','-i',file,'-map','0:v:0','-pix_fmt','rgb24','-fps_mode','passthrough','-threads','1','-f','rawvideo','-'], {maxBuffer: 4*1024*1024});
}
function pixel(buf, frame, x, y) {
  const i = (frame*96*64+y*96+x)*3;
  return [...buf.subarray(i,i+3)];
}
function near(actual, expected) {
  assert(actual.every((v,i)=>Math.abs(v-expected[i]) <= 12), JSON.stringify({actual,expected}));
}

(async () => {
  const version = process.env.REMOTION_VERSION;
  for (const pkg of ['remotion','@remotion/bundler','@remotion/renderer']) {
    const json = JSON.parse(fs.readFileSync(path.join(process.cwd(),'node_modules',pkg,'package.json')));
    assert.equal(json.version,version);
  }
  const status = await ensureBrowser(process.env.ADF_CHROMIUM ? {browserExecutable:process.env.ADF_CHROMIUM} : {});
  assert(status.path, JSON.stringify(status));
  const browserExecutable = status.path;
  console.log('Browser status:',status.type);
  console.log(execFileSync(browserExecutable,['--version'],{encoding:'utf8'}).trim());
  const serveUrl = await bundle({entryPoint:path.resolve('entry.tsx'),onProgress:()=>{}});
  const inputProps = {start:2};
  const composition = await selectComposition({serveUrl,id:'MediaProof',inputProps,browserExecutable});
  assert.deepEqual([composition.width,composition.height,composition.fps,composition.durationInFrames],[96,64,10,12]);
  for(const [i,f] of [5,0,2,5].entries()){
    await renderStill({serveUrl,composition,inputProps,browserExecutable,frame:f,output:path.resolve('still'+i+'.png')});
  }
  assert.deepEqual(raw('still0.png'),raw('still3.png'));
  near(pixel(raw('still1.png'),0,10,10),[255,0,0]);
  near(pixel(raw('still2.png'),0,10,10),[255,255,255]);
  near(pixel(raw('still0.png'),0,10,10),[255,255,255]);
  await renderMedia({serveUrl,composition,inputProps,browserExecutable,codec:'h264',outputLocation:path.resolve('result.mp4'),concurrency:1});
  const data=raw('result.mp4');
  assert.equal(data.length,12*96*64*3);
  for(let f=0;f<12;f++){
    near(pixel(data,f,80,50),f<6?[255,0,0]:[0,0,255]);
    near(pixel(data,f,10,10),f>=2&&f<6?[255,255,255]:f<6?[255,0,0]:[0,0,255]);
  }
  console.log('ADF_REMOTION_EFFECT_PASS=base-render');
  const failures=[];
  for(const script of ['./extensions.cjs','./media.cjs','./detail.cjs','./residual.cjs','./scope.cjs']){
    try{await require(script)({serveUrl,browserExecutable});}catch(e){console.error(e);failures.push(script);}
  }
  assert.deepEqual(failures,[]);
  console.log('Actual Remotion render:',version,'12 decoded frames, metadata override, sequence visibility, repeated still pixels');
})().catch(err=>{console.error(err);process.exitCode=1});
