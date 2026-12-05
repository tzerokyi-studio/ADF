"""Small Chromium fixture; use pinned Tzaim owners, not a new runtime adapter."""
import io
import json
import sys
from pathlib import Path

from PIL import Image
from playwright.sync_api import sync_playwright

sys.path.insert(0, str(Path(sys.argv[1]).resolve() / 'packages/tzaim/verify'))
from geometry import evaluate, TOKENS
from pixel_contrast import assess, assess_visibility, measure_ink_region

SIZE = (360, 220)
HTML = '''<style>
* {box-sizing:border-box} body {margin:0;background:#171717;font:16px Arial,sans-serif;color:white}
#panel {position:absolute;left:16px;top:16px;width:328px;height:188px;background:#222}
#prev,#heading,#copy,#ink,#cover {position:absolute;margin:0}
#prev {left:32px;top:24px;height:18px;width:260px}
#heading {left:32px;top:60px;height:24px;width:260px;font-size:20px}
#copy {left:32px;top:88px;width:260px;line-height:20px}
#copy span {display:block;width:max-content}
#ink {left:32px;top:152px;font-size:22px;font-weight:bold;white-space:nowrap}
#cover {left:18px;top:150px;width:65px;height:30px;z-index:3;background:#222;display:none}
</style><div id="panel"></div><div id="prev">Project overview</div><h2 id="heading">Export options</h2>
<div id="copy"><span>Choose your video format</span><span id="tail">Keep the original quality</span></div>
<div id="ink">Save project</div><div id="cover"></div>'''


def rgb(page):
    return Image.open(io.BytesIO(page.screenshot(animations='disabled'))).convert('RGB').tobytes()


def css(page, selector, prop, value):
    page.locator(selector).evaluate('(e, [p,v]) => e.style.setProperty(p,v)', [prop,value])


def rect(page, selector):
    b = page.locator(selector).bounding_box()
    return [b[k] for k in ('x','y','width','height')]


def observe(page, bad):
    page.set_content(HTML)
    page.evaluate('document.fonts.ready')
    if bad:
        css(page, '#prev', 'top', '40px')
        css(page, '#ink', 'left', '18px')
        css(page, '#ink', 'color', '#555555')
        page.locator('#tail').evaluate('(e) => e.textContent = "OK"')
    actual_color = page.locator('#ink').evaluate('(e) => getComputedStyle(e).color')
    css(page, '#ink', 'color', 'white')
    reference = rgb(page)
    css(page, '#ink', 'color', 'transparent')
    backdrop = rgb(page)
    required = bytes(255 if reference[k:k+3] == b'\xff'*3 and backdrop[k:k+3] != b'\xff'*3 else 0
                     for k in range(0,len(reference),3))
    css(page, '#ink', 'color', actual_color)
    clean = rgb(page)
    if bad:
        css(page, '#cover', 'display', 'block')
    painted = rgb(page)
    css(page, '#ink', 'color', 'transparent')
    hidden = rgb(page)
    css(page, '#ink', 'color', actual_color)
    visibility = bytes(0 if not need or painted[k:k+3] == hidden[k:k+3] else
                       255 if painted[k:k+3] == clean[k:k+3] else 128
                       for j, need in enumerate(required) for k in [3*j])
    visible = bytes(255 if a and b == 255 else 0 for a,b in zip(required,visibility))
    bounds = measure_ink_region(required,size=SIZE)['bounds']
    assert bounds
    checks = [dict(kind='text_clearance',complete=True,inner_boundary=rect(page,'#panel'),
                   ink_bounds=[list(bounds)],minimum_clearance={'left':8}),
              dict(kind='heading_group',complete=True,previous=rect(page,'#prev'),heading=rect(page,'#heading'),
                   content=rect(page,'#copy'),minimum_gap_difference=8),
              dict(kind='text_line_measure',complete=True,line_widths=[rect(page,s)[2] for s in ('#copy span:first-child','#tail')],
                   maximum_width=260,minimum_tail_ratio=.5)]
    geometry = evaluate({'schema':'adf/tzaim-geometry-observation@1','checks':checks},json.loads(TOKENS.read_text()))
    report = {c['kind']:c['verdict'] for c in geometry['checks']}
    report['crop_retention'] = measure_ink_region(required,size=SIZE,proposed=(24,140,300,50))['verdict']
    report['ink_visibility'] = assess_visibility(required,visibility,size=SIZE,allowed_loss=0,complete=True)['verdict']
    report['contrast'] = assess(painted,hidden,visible,size=SIZE,threshold=4,complete=visible==required)['verdict']
    report['missing_capture'] = assess_visibility(required,bytes([128])*len(required),size=SIZE,allowed_loss=0,complete=False)['verdict']
    return report


with sync_playwright() as p:
    browser=p.chromium.launch(executable_path='/usr/bin/chromium',headless=True,args=['--no-sandbox'])
    page=browser.new_page(viewport={'width':SIZE[0],'height':SIZE[1]},device_scale_factor=1)
    for bad in (False,True):
        result=observe(page,bad)
        print('bad' if bad else 'good',json.dumps(result))
        assert all(v == ('UNKNOWN' if k=='missing_capture' else 'FAIL' if bad else 'PASS') for k,v in result.items()),result
        page.screenshot(path=str(Path(__file__).with_name('bad.png' if bad else 'good.png')))
    print('Chromium',browser.version,'12 positive/negative + 2 unknown verdicts matched')
    browser.close()
