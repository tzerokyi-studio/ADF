const SHOTS=[
 {start:0,end:2,tr:'whip',draw(ctx,lt,t){
  drawSky(ctx,'#3ea6ee','#e1f8fb');ctx.fillStyle='#8bcf8b';ctx.fillRect(0,1070,W,H);
  drawStick(ctx,{x:310,y:1120,s:480,cols:PAL.blue,face:{mouth:'smile'},arms:{L:[.35,-.15],R:[1.3,-.4]}});
  const x=600+100*Math.min(1,lt/2);
  ctx.fillStyle='#eab75b';ctx.strokeStyle=INK;ctx.lineWidth=8;ctx.fillRect(x,930,180,170);ctx.strokeRect(x,930,180,170);
 }},
 {start:2,end:4,tr:'cut',draw(ctx,lt,t){
  drawSky(ctx,'#56a9e5','#e5f8ff');ctx.fillStyle='#8bcf8b';ctx.fillRect(0,1070,W,H);
  const x=720+95*Math.min(1,lt/1.6);
  ctx.strokeStyle=INK;ctx.lineWidth=10;ctx.beginPath();ctx.moveTo(450,1100);ctx.lineTo(930,870);ctx.stroke();
  ctx.fillStyle='#eab75b';ctx.fillRect(x,820-(x-720)*.48,120,100);
  drawStick(ctx,{x:300,y:1120,s:470,cols:PAL.green,face:{mouth:'smile'},arms:{L:[.25,-.1],R:[1.65,-.5]}});
 }}];
