"""Opt-in isolated Chromium render observations, not a Remotion runtime test."""
import io
import os
import shutil
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory
from test_provider_paths import ff


HTML = '''<!doctype html><style>
*{box-sizing:border-box}body{margin:0;background:#fff}#stage{position:absolute;width:160px;height:100px;transform-origin:0 0;background:white;font:16px sans-serif}#bar{position:absolute;left:8px;bottom:8px;width:20px;background:rgb(255,0,0)}#label{position:absolute;left:40px;top:8px;white-space:nowrap}#highlight{position:absolute;left:40px;top:32px;width:40px;height:8px;background:rgb(0,0,255);transform-origin:left}#asset{position:absolute;left:120px;top:70px;width:8px;height:8px}
</style><div id="stage"><div id="bar"></div><div id="label"></div><div id="highlight"></div><img id="asset"></div><script>
const chars=[...new Intl.Segmenter('ko',{granularity:'grapheme'}).segment('A한👩‍💻é')].map(x=>x.segment);
async function prepare(src){const img=document.querySelector('#asset');img.src=src;await img.decode();await document.fonts.ready;}
function render(frame,scale){
 const progress=Math.max(0,Math.min(1,frame/4));
 const stage=document.querySelector('#stage');stage.style.transform=`scale(${scale})`;
 document.querySelector('#bar').style.height=`${40*progress}px`;
 document.querySelector('#highlight').style.transform=`scaleX(${progress})`;
 document.querySelector('#label').textContent=chars.slice(0,frame).join('');
 return {text:document.querySelector('#label').textContent,bar:document.querySelector('#bar').getBoundingClientRect().height/scale,
 width:stage.getBoundingClientRect().width/scale,asset:document.querySelector('#asset').naturalWidth};
}
</script>'''


@unittest.skipUnless(os.environ.get('ADF_REAL_BROWSER') == '1', 'opt-in isolated real browser')
class MotionRender(unittest.TestCase):
    def test_random_access_visual_and_export(self):
        from PIL import Image
        from playwright.sync_api import sync_playwright
        import base64
        image = Image.new('RGB', (8,8), (0,255,0))
        buf = io.BytesIO(); image.save(buf, format='PNG')
        data = 'data:image/png;base64,' + base64.b64encode(buf.getvalue()).decode()
        with sync_playwright() as p, TemporaryDirectory() as folder:
            root = Path(folder)
            browser = p.chromium.launch(executable_path=os.environ.get('ADF_CHROMIUM') or shutil.which('chromium'), headless=True)
            try:
                ctx = browser.new_context(viewport={'width':320,'height':200},device_scale_factor=1,service_workers='block')
                ctx.route('**/*', lambda r: r.abort())
                page = ctx.new_page()
                page.set_content(HTML)
                with self.assertRaises(Exception):
                    page.evaluate("prepare('data:image/png;base64,not-an-image')")
                page.evaluate('prepare', data)
                rendered = {}
                for frame in (4,0,2,4):
                    obs = page.evaluate('([f,s])=>render(f,s)', [frame,1])
                    self.assertEqual(obs, {'text':{0:'',2:'A한',4:'A한👩‍💻é'}[frame], 'bar':10*frame,'width':160,'asset':8})
                    png = page.locator('#stage').screenshot(animations='disabled')
                    img = Image.open(io.BytesIO(png)).convert('RGB')
                    self.assertEqual(img.size,(160,100))
                    self.assertEqual(img.getpixel((124,74)),(0,255,0))
                    self.assertEqual(img.getpixel((12,70)),(255,0,0) if frame==4 else (255,255,255))
                    self.assertEqual(img.getpixel((70,35)),(0,0,255) if frame==4 else (255,255,255))
                    raw=img.tobytes()
                    if frame in rendered:
                        self.assertEqual(raw,rendered[frame])
                    rendered[frame]=raw
                self.assertEqual(page.evaluate('render(2,0.5)')['bar'],20)
                self.assertEqual(page.evaluate('render(2,2)')['width'],160)
                for i,f in enumerate((0,2,4)):
                    Image.frombytes('RGB',(160,100),rendered[f]).save(root/f'{i:02d}.png')
                out=root/'motion.mkv'
                ff('-framerate','10','-i',root/'%02d.png','-c:v','ffv1','-pix_fmt','bgr0',out)
                actual=ff('-i',out,'-pix_fmt','rgb24','-fps_mode','passthrough','-threads','1','-f','rawvideo','-').stdout
                self.assertEqual(actual,b''.join(rendered[f] for f in (0,2,4)))
            finally:
                browser.close()


if __name__ == '__main__':
    unittest.main()
