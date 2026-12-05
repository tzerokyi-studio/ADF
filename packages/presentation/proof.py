"""Reproduce bounded deck creation, import, browser interaction and vector PDF."""
from pathlib import Path
import json
import os
import tempfile
from deck import render, extract_pptx
from themes import THEMES
from playwright.sync_api import sync_playwright
from pptx import Presentation
from pptx.util import Inches
from PIL import Image
import fitz

SLIDES = [
    {'title':'조립의 비용을 줄인다.', 'label':'ADF / 실행 구조', 'body':['원리를 외우는 것에서 끝나지 않고, 검증된 실행 경로를 다시 쓴다.']},
    {'title':'원자에서 결과물까지', 'label':'ADF / 구조', 'body':['01  독립된 기능을 분리한다.','02  필요한 기능을 연결한다.','03  실제 결과를 검증한다.']},
    {'title':'중복은 줄이고, 능력은 남긴다.', 'label':'ADF / 증류', 'body':['기존 원자 재사용','유효한 조합 보존','실패와 미확인 구분']},
    {'title':'다시 쓸 수 있어야 한다.', 'label':'ADF / 완료', 'body':['재현 가능한 기능. 반복 가치가 있는 프리셋. 실제 증거.']},
]
SIZES = [(1920,1080),(1280,720),(768,1024),(375,667),(667,375)]


def fit(page):
    return page.evaluate('''() => {const s=document.querySelector('.slide:not([hidden])'),n=document.querySelector('nav').getBoundingClientRect();const r=s.getBoundingClientRect();return Math.abs(r.height-innerHeight)<1 && Math.abs(r.width-innerWidth)<1 && s.scrollWidth<=s.clientWidth && s.scrollHeight<=s.clientHeight && [...s.querySelectorAll('h1,.kicker,.card,.media')].every(x=>{const b=x.getBoundingClientRect();return b.top>=0 && b.bottom<=n.top && b.left>=0 && b.right<=innerWidth && x.scrollWidth<=x.clientWidth+1 && x.scrollHeight<=x.clientHeight+1})}''')


def main(out):
    out.mkdir(parents=True,exist_ok=True)
    deck = out/'ADF_slides.html'
    deck.write_text(render(SLIDES,'swiss-modern',title='ADF',lang='ko'),encoding='utf-8')
    checks=0
    with tempfile.TemporaryDirectory() as td, sync_playwright() as pw:
        temp=Path(td)
        image=temp/'pic.png';Image.new('RGB',(120,80),'#ac4035').save(image)
        prs=Presentation();s=prs.slides.add_slide(prs.slide_layouts[1]);s.shapes.title.text='Imported title';s.placeholders[1].text='Body & <literal>';s.notes_slide.notes_text_frame.text='Private speaker note';s.shapes.add_picture(str(image), Inches(1), Inches(3),width=Inches(2))
        p=temp/'source.pptx';prs.save(p);items=extract_pptx(p)
        assert items[0]['title']=='Imported title' and items[0]['body']==['Body & <literal>'] and items[0]['notes']=='Private speaker note' and items[0]['images'][0][1]==image.read_bytes()
        browser=pw.chromium.launch(executable_path=os.environ.get('CHROMIUM','/usr/bin/chromium'),args=['--no-sandbox'])
        page=browser.new_page(viewport={'width':1280,'height':720},reduced_motion='reduce',has_touch=True,offline=True)
        errors=[];page.on('pageerror',lambda e:errors.append(str(e)))
        for theme in THEMES:
            html=temp/'test.html';html.write_text(render(SLIDES,theme,title='ADF',lang='ko'),encoding='utf-8')
            for w,h in SIZES:
                page.set_viewport_size({'width':w,'height':h});page.set_content(render(SLIDES,theme,title='ADF',lang='ko'))
                for i in range(len(SLIDES)):
                    assert fit(page),(theme,w,h,i)
                    assert page.locator('#count').inner_text()==f'{i+1} / {len(SLIDES)}'
                    assert page.locator('.slide:not([hidden])').evaluate('(s)=>getComputedStyle(s).animationName')=='none'
                    checks+=1;page.keyboard.press('ArrowRight')
                assert page.locator('#next').is_disabled()
                page.keyboard.press('Home');assert page.locator('#prev').is_disabled()
        page.set_viewport_size({'width':1280,'height':720});page.set_content(render(SLIDES,'swiss-modern',title='ADF',lang='ko'));page.locator('#next').click();assert page.locator('#count').inner_text()=='2 / 4';page.locator('#prev').click();assert page.locator('#count').inner_text()=='1 / 4'
        page.wait_for_timeout(400);page.mouse.wheel(0,150);page.wait_for_function("document.querySelector('#count').textContent==='2 / 4'")
        cdp=page.context.new_cdp_session(page);cdp.send('Input.dispatchTouchEvent',{'type':'touchStart','touchPoints':[{'x':300,'y':200}]});cdp.send('Input.dispatchTouchEvent',{'type':'touchMove','touchPoints':[{'x':100,'y':200}]});cdp.send('Input.dispatchTouchEvent',{'type':'touchEnd','touchPoints':[]});page.wait_for_function("document.querySelector('#count').textContent==='3 / 4'")
        page.emulate_media(reduced_motion='no-preference');page.keyboard.press('Home');assert page.locator('.slide:not([hidden])').evaluate('(s)=>getComputedStyle(s).animationName')=='enter';page.emulate_media(reduced_motion='reduce');page.screenshot(path=str(out/'ADF_slides_preview.png'))
        page.emulate_media(media='print');page.pdf(path=str(out/'ADF_slides.pdf'),prefer_css_page_size=True,print_background=True)
        imported=temp/'import.html';imported.write_text(render(items,title='Imported'),encoding='utf-8');page.emulate_media(media='screen');page.set_content(render(items,title='Imported'));assert fit(page) and page.locator('.card').inner_text()=='Body & <literal>' and page.locator('img').evaluate('(i)=>i.complete && i.naturalWidth===120');assert page.locator('template.notes').evaluate('(t)=>t.content.textContent')=='Private speaker note'
        assert not errors,errors
        browser_version=browser.version;browser.close()
    with fitz.open(out/'ADF_slides.pdf') as pdf:
        assert len(pdf)==4
        for idx,p in enumerate(pdf):
            assert abs(p.rect.width/p.rect.height-16/9)<.001
            assert f'/ {idx+1:02}' in p.get_text(),p.get_text()
    for invalid in [[],[{'title':'Overflow','body':['x']*7}]]:
        try: render(invalid)
        except ValueError: pass
        else: raise AssertionError('accepted invalid deck')
    print(json.dumps({'browser':browser_version,'theme_viewport_slide_checks':checks,'interaction':'PASS','pptx':'PASS','pdf_pages':4,'negative':'PASS'}))


if __name__=='__main__':
    import sys
    main(Path(sys.argv[1]))
