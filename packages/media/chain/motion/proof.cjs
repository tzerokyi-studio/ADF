const assert=require('node:assert/strict');
const fs=require('node:fs');
const path=require('node:path');
const http=require('node:http');
const {execFileSync}=require('node:child_process');
const {chromium}=require('playwright-core');
const {ensureBrowser}=require('@remotion/renderer');
const React=require('react');
const {renderToString}=require('react-dom/server');
const {App}=require('./ssr.cjs');
const html='<!doctype html><style>body{margin:0;background:#222;color:white}button{height:28px}dialog{color:black}</style><div id="root">'+renderToString(React.createElement(App))+'</div><script>window.ssrErrors=[]</script><script src="/app.js"></script>';
const server=http.createServer((req,res)=>{if(req.url==='/'){res.setHeader('Content-Type','text/html');res.end(html)}else if(req.url==='/app.js'){res.setHeader('Content-Type','text/javascript');res.end(fs.readFileSync('app.js'))}else{res.statusCode=404;res.end()}});
(async()=>{
 await new Promise(r=>server.listen(0,'127.0.0.1',r));
 const origin='http://127.0.0.1:'+server.address().port;
 const executable=await ensureBrowser();
 const browser=await chromium.launch({executablePath:executable.path,headless:true});
 const failures=[];
 const run=async(name,fn)=>{try{await fn();console.log('ADF_MOTION_PASS='+name)}catch(e){failures.push(name);console.error('ADF_MOTION_FAIL='+name,e.stack||e)}};
 async function open(opts={}){
   const ctx=await browser.newContext({viewport:{width:400,height:650},deviceScaleFactor:1,...opts});
   await ctx.route('**/*',r=>new URL(r.request().url()).origin===origin?r.continue():r.abort());
   const p=await ctx.newPage();await p.goto(origin);await p.waitForFunction(()=>!!window.fixture);return [ctx,p];
 }
 const [ctx,p]=await open();
 try{
  await run('ssr-reduced-motion-press',async()=>{
   assert.deepEqual(await p.evaluate(()=>window.ssrErrors),[]);
   await p.locator('#press').click();
   await p.waitForFunction(()=>Math.abs(new DOMMatrix(getComputedStyle(document.querySelector('#target')).transform).m41-40)<.1);
   const [c,q]=await open({reducedMotion:'reduce'});
   try{
    assert.equal(await q.evaluate(()=>window.fixture.reduce()),true);
    await q.locator('#press').click();
    await q.waitForFunction(()=>Number(getComputedStyle(document.querySelector('#target')).opacity)===.5);
    assert.equal(await q.locator('#target').evaluate(e=>new DOMMatrix(getComputedStyle(e).transform==='none'?'':getComputedStyle(e).transform).m41),0);
    assert.deepEqual(await q.evaluate(()=>window.ssrErrors),[]);
   }finally{await c.close()}
  });
  await run('presence-and-modal-ownership',async()=>{
    await p.evaluate(()=>window.fixture.page('b'));
    await p.waitForFunction(()=>document.querySelector('#presence [data-key="a"]')!==null);
    assert.equal(await p.locator('[data-key="b"]').count(),0);
    await p.waitForFunction(()=>document.querySelector('#presence [data-key="b"]')!==null);
    assert.equal(await p.locator('[data-key="a"]').count(),0);
    await p.locator('#trigger').click();await p.waitForFunction(()=>document.querySelector('dialog').open);
    assert.equal(await p.evaluate(()=>document.activeElement.textContent),'First');
    await p.keyboard.press('Tab');assert.equal(await p.evaluate(()=>document.activeElement.textContent),'Close');
    await p.keyboard.press('Escape');await p.waitForFunction(()=>!document.querySelector('dialog').open&&document.body.style.overflow==='');
    assert.equal(await p.evaluate(()=>document.activeElement.id),'trigger');
    assert.equal(await p.evaluate(()=>document.body.style.overflow),'');
  });
  await run('drag-derived-value-mouse-touch',async()=>{
   async function drag(page,touch,context){
    const box=await page.locator('#drag').boundingBox();const x=box.x+10,y=box.y+10;
    if(touch){
      const client=await context.newCDPSession(page);
      await client.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{x,y}]});
      for(let i=1;i<=5;i++){await client.send('Input.dispatchTouchEvent',{type:'touchMove',touchPoints:[{x:x+i*12,y}]});await page.waitForTimeout(25)}
      await client.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});
    }else{
      await page.mouse.move(x,y);await page.mouse.down();await page.mouse.move(x+60,y,{steps:8});await page.mouse.up();
    }
    await page.waitForFunction(()=>window.fixture.dragEnd()>40);
    const o=await page.locator('#drag').evaluate(e=>({x:new DOMMatrix(getComputedStyle(e).transform).m41,opacity:Number(getComputedStyle(e).opacity)}));
    assert(o.x>40&&o.x<=100&&Math.abs(o.opacity-(1-o.x/100))<.03,JSON.stringify(o));
   }
   await drag(p,false,ctx);
   const [c,q]=await open({hasTouch:true,isMobile:true});
   try{await drag(q,true,c)}finally{await c.close()}
  });
  await run('reorder-and-scroll',async()=>{
   const a=await p.getByText('A',{exact:true}).boundingBox();
   await p.mouse.move(a.x+10,a.y+10);await p.mouse.down();await p.mouse.move(a.x+10,a.y+68,{steps:12});await p.waitForTimeout(120);await p.mouse.up();
   await p.waitForFunction(()=>window.fixture.items()[0]!=='A');
   assert.deepEqual([...await p.evaluate(()=>window.fixture.items())].sort(),['A','B','C']);
   await p.locator('#scroller').evaluate(e=>e.scrollTop=100);
   await p.waitForFunction(()=>Math.abs(new DOMMatrix(getComputedStyle(document.querySelector('#progress')).transform).m11-.5)<.03);
  });
  await run('interrupted-sequence-and-svg',async()=>{
   await p.evaluate(()=>{window.fixture.sequence(100);});
   await p.waitForTimeout(70);await p.evaluate(()=>{window.fixture.sequence(20);});
   await p.waitForFunction(()=>window.fixture.committed()===20);
   assert(Math.abs(await p.locator('.step').evaluate(e=>new DOMMatrix(getComputedStyle(e).transform).m41)-20)<.1);
   await p.evaluate(()=>window.fixture.counter(50));
   await p.waitForFunction(()=>document.querySelector('#counter').textContent==='50'&&Math.abs(parseFloat(document.querySelector('#path').getAttribute('stroke-dasharray'))-.5)<.03);
  });
  await run('loader-stop',async()=>{
   await p.evaluate(()=>window.fixture.loader(true));
   await p.waitForFunction(()=>window.fixture.loaderValue()>.05);
   await p.evaluate(()=>window.fixture.loader(false));await p.waitForTimeout(80);
   const v=await p.evaluate(()=>window.fixture.loaderValue());await p.waitForTimeout(150);
   assert.equal(await p.evaluate(()=>window.fixture.loaderValue()),v);
  });
  await run('explicit-time-to-lossless-video',async()=>{
   const seen={};
   for(const f of [10,0,5,10]){
    const value=await p.evaluate(f=>window.fixture.sample(f/10),f);
    assert(Math.abs(value-8*f)<.01,JSON.stringify({f,value}));
    const shot=await p.locator('#stage').screenshot();
    const file=path.resolve('sample-'+f+'.png');
    if(seen[f])assert.deepEqual(shot,seen[f]);
    fs.writeFileSync(file,shot);seen[f]=shot;
   }
   for(const [i,f] of [0,5,10].entries())fs.copyFileSync('sample-'+f+'.png','frame-'+i+'.png');
   execFileSync('ffmpeg',['-nostdin','-v','error','-y','-framerate','2','-i','frame-%d.png','-c:v','ffv1','-pix_fmt','bgr0','out.mkv']);
   const raw=f=>execFileSync('ffmpeg',['-nostdin','-v','error','-i',f,'-pix_fmt','rgb24','-fps_mode','passthrough','-threads','1','-f','rawvideo','-']);
   assert.deepEqual(raw('out.mkv'),Buffer.concat([0,1,2].map(i=>raw('frame-'+i+'.png'))));
   const data=raw('out.mkv'),stride=120*40*3;assert.equal(data.length,stride*3);
   for(let i=0;i<3;i++){const index=i*stride+(16*120+16+40*i)*3;assert.deepEqual([...data.subarray(index,index+3)],[255,0,0])}
  });
 }finally{await ctx.close();await browser.close();await new Promise(r=>server.close(r))}
 assert.deepEqual(failures,[]);
})().catch(e=>{console.error(e);server.close();process.exitCode=1});
