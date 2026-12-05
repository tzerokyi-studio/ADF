"""Scoped physical spring and real browser layout/token rendering trials."""
import base64
import io
import os
import shutil
import unittest
from fractions import Fraction
from pathlib import Path
from retime import project_interval
from timebase import keep_plan


class SpringProvider(unittest.TestCase):
    def test_physical_spring_random_access(self):
        import numpy as np
        from scipy.linalg import expm
        from scipy.integrate import solve_ivp
        for damping in (5, 20, 35):
            with self.subTest(damping=damping):
                a = np.array([[0., 1.], [-100., -float(damping)]])
                def sample(frame):
                    t = float(Fraction(max(0, frame-3), 30))
                    return 1 + (expm(a*t) @ [-1., 0.])[0]
                oracle = solve_ivp(lambda t, y: [y[1], -100*y[0]-damping*y[1]],
                                   (0, 3), [-1., 0.], dense_output=True, rtol=1e-10, atol=1e-12)
                for f in (30, 0, 3, 8, 90, 30):
                    self.assertAlmostEqual(sample(f), 1+oracle.sol(max(0,f-3)/30)[0], places=8)
                self.assertEqual(sample(0), 0)
                self.assertLess(abs(sample(90)-1), .002)
                self.assertGreater(sample(13), 1) if damping == 5 else self.assertLess(sample(13), 1)


@unittest.skipUnless(os.environ.get('ADF_REAL_BROWSER') == '1', 'opt-in isolated real browser')
class BrowserDetails(unittest.TestCase):
    def test_loaded_face_fit_overflow_and_timed_tokens(self):
        from PIL import Image
        from playwright.sync_api import sync_playwright
        font_dir = Path(os.environ.get('ADF_TEST_FONT_DIR', '/usr/share/fonts/truetype/lato'))
        fonts = [base64.b64encode((font_dir/f'Lato-{style}.ttf').read_bytes()).decode() for style in ('Regular','Bold')]
        plan = keep_plan('10', 48000, 30, [[0,10],[20,30]])
        words = [('A', '1/2','9/10'), ('CUT','1','2'), ('B','2','12/5')]
        tokens = [{'text': text, 'start': float(c), 'end': float(d)} for text,s,e in words
                  for _,_,c,d in project_interval(plan,s,e)]
        self.assertEqual(tokens, [{'text':'A','start':.5,'end':.9},{'text':'B','start':1.,'end':1.4}])
        with sync_playwright() as p:
            browser = p.chromium.launch(executable_path=os.environ.get('ADF_CHROMIUM') or shutil.which('chromium'), headless=True)
            try:
                ctx = browser.new_context(viewport={'width':360,'height':180}, device_scale_factor=1,service_workers='block')
                ctx.route('**/*', lambda r: r.abort())
                page = ctx.new_page()
                page.set_content('<style>body{margin:0}#fit{display:inline-block;white-space:nowrap;letter-spacing:2px}#box{width:100px;height:40px;overflow:hidden;font:20px/20px sans-serif}#words{display:flex;gap:8px}#words span{width:50px;height:24px;background:white;color:black}</style><span id="fit">Width matters 123</span><div id="box"></div><div id="words"></div>')
                loaded = page.evaluate('''async fonts=>{
                    for(let i=0;i<2;i++){
                        const f=new FontFace('FixtureFace','url(data:font/ttf;base64,'+fonts[i]+')',{weight:i?'700':'400'});
                        await f.load();document.fonts.add(f);
                    }
                    await document.fonts.ready;
                    return [...document.fonts].filter(f=>f.family==='FixtureFace').map(f=>[f.weight,f.status]);
                }''', fonts)
                self.assertEqual(loaded, [['400','loaded'],['700','loaded']])
                with self.assertRaises(Exception):
                    page.evaluate("async()=>await new FontFace('BrokenFace','url(data:font/ttf;base64,AAAA)').load()")
                result = page.evaluate('''()=>{
                    const e=document.querySelector('#fit');e.style.fontFamily='FixtureFace';
                    const width=(n,w)=>{e.style.fontSize=n+'px';e.style.fontWeight=w;return e.getBoundingClientRect().width};
                    const regular=width(24,400),bold=width(24,700);
                    let lo=1,hi=64;while(hi-lo>1){const mid=Math.floor((hi+lo)/2);if(width(mid,700)<=180)lo=mid;else hi=mid;}
                    const next=width(lo+1,700),fit=width(lo,700);
                    const box=document.querySelector('#box');box.textContent='one two three four five six seven eight nine ten';
                    return {regular,bold,fit,next,overflow:box.scrollHeight>box.clientHeight};
                }''')
                self.assertNotEqual(result['regular'],result['bold'])
                self.assertLessEqual(result['fit'],180); self.assertGreater(result['next'],180)
                self.assertTrue(result['overflow'])
                page.evaluate('''tokens=>{window.tokens=tokens;for(const t of tokens){const s=document.createElement('span');s.textContent=t.text;document.querySelector('#words').append(s)}}''',tokens)
                saved = {}
                for frame,active in [(10,1),(5,0),(9,-1),(14,-1),(10,1)]:
                    page.evaluate('''f=>{[...document.querySelectorAll('#words span')].forEach((s,i)=>{const t=tokens[i];s.style.background=f/10>=t.start&&f/10<t.end?'rgb(0,255,0)':'white'})}''',frame)
                    shot=Image.open(io.BytesIO(page.locator('#words').screenshot())).convert('RGB')
                    for i in range(2):
                        self.assertEqual(shot.getpixel((i*58+45,20)),(0,255,0) if i==active else (255,255,255))
                    if frame in saved: self.assertEqual(saved[frame],shot.tobytes())
                    saved[frame]=shot.tobytes()
                self.assertEqual(page.locator('#words').inner_text().replace('\n',''),'AB')
            finally:
                browser.close()


if __name__ == '__main__':
    unittest.main()
