"""Compose trusted text and bounded PNG/JPEG resources into offline HTML slides."""
from base64 import b64encode
from html import escape
from pathlib import Path
from themes import THEMES

CSS = '''*{box-sizing:border-box}html,body{margin:0;width:100%;height:100%;overflow:hidden}
body{background:var(--bg);color:var(--ink);font-family:Arial,"NanumSquare",sans-serif}
.slide{position:relative;width:100%;height:100vh;height:100dvh;overflow:hidden;isolation:isolate;padding:clamp(20px,5vmin,80px);padding-bottom:clamp(56px,9vmin,100px);display:flex;flex-direction:column;justify-content:center;gap:clamp(8px,2vmin,24px)}
.slide[hidden]{display:none}.slide:before{content:"";position:absolute;inset:0;z-index:-1;pointer-events:none;opacity:.13}
.signal:before{background:linear-gradient(120deg,transparent 67%,var(--accent) 67%)}.split:before{background:linear-gradient(90deg,transparent 58%,var(--accent) 58%)}
.dots:before{background-image:radial-gradient(var(--accent) 1px,transparent 1px);background-size:18px 18px}.orb:before{background:radial-gradient(ellipse at 85% 20%,var(--accent),transparent 48%)}
.tabs:before{border-right:18px solid var(--accent)}.pills:before{background:radial-gradient(ellipse at 95% 10%,var(--accent) 0 18%,transparent 19%)}
.rule:before{border-top:10px solid var(--accent);border-bottom:1px solid var(--accent)}.grid:before{background-image:linear-gradient(var(--accent) 1px,transparent 1px),linear-gradient(90deg,var(--accent) 1px,transparent 1px);background-size:52px 52px}
.kicker{font:700 clamp(12px,1.4vmin,18px)/1.2 Arial,sans-serif;color:var(--accent);letter-spacing:.12em;text-transform:uppercase}
h1{font:700 clamp(26px,6.8vmin,90px)/1.22 var(--heading);letter-spacing:-.035em;margin:0;overflow-wrap:anywhere;max-width:24ch}
.body{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,240px),1fr));gap:clamp(8px,1.5vmin,20px);align-items:start;width:100%;max-width:1200px}
.card{background:var(--panel);border-left:4px solid var(--accent);padding:clamp(10px,2vmin,25px);font-size:clamp(16px,2.5vmin,30px);line-height:1.35;margin:0;overflow-wrap:anywhere}
.hero .card{background:none;border:none;padding:0;max-width:43ch;font-size:clamp(18px,3.3vmin,40px)}
.media{display:block;max-width:100%;max-height:36dvh;object-fit:contain;align-self:flex-start}
nav{position:fixed;z-index:3;bottom:0;left:0;right:0;height:48px;padding:0 14px;display:flex;align-items:center;justify-content:space-between;background:var(--bg);border-top:1px solid var(--accent)}
button{font:inherit;color:var(--ink);background:transparent;border:1px solid var(--accent);border-radius:4px;min-width:44px;min-height:36px;cursor:pointer}button:disabled{opacity:.35;cursor:default}button:focus-visible{outline:3px solid var(--accent);outline-offset:2px}
.reveal{animation:enter var(--duration) cubic-bezier(.2,.75,.25,1) both}@keyframes enter{from{opacity:0;transform:translateY(10px)}to{opacity:1;transform:none}}
@media(max-width:600px){.body{grid-template-columns:1fr}}
@media(max-height:450px){.slide{gap:7px;padding-top:12px;padding-bottom:53px}h1{font-size:clamp(24px,6.5vmin,42px)}.card{padding:7px;font-size:16px}.media{max-height:27dvh}}
@media(prefers-reduced-motion:reduce){.reveal{animation:none!important}}
@page{size:16in 9in;margin:0}
@media print{html,body{overflow:visible;height:auto}.slide,.slide[hidden]{display:flex!important;width:16in;height:9in;padding:0.65in;break-after:page;print-color-adjust:exact;-webkit-print-color-adjust:exact}.slide:last-child{break-after:auto}nav{display:none}.reveal{animation:none!important}.media{max-height:3in}}
'''
JS = '''(()=>{const slides=[...document.querySelectorAll('.slide')],prev=document.querySelector('#prev'),next=document.querySelector('#next'),count=document.querySelector('#count');let i=0,lock=0,start=null;
function show(n){i=Math.max(0,Math.min(slides.length-1,n));slides.forEach((s,k)=>{s.hidden=k!==i;s.classList.toggle('reveal',k===i)});prev.disabled=i===0;next.disabled=i===slides.length-1;count.textContent=`${i+1} / ${slides.length}`}
prev.onclick=()=>show(i-1);next.onclick=()=>show(i+1);
addEventListener('keydown',e=>{if(e.altKey||e.ctrlKey||e.metaKey||e.target.matches('button')&&e.key===' ')return;let n={'ArrowRight':i+1,'ArrowDown':i+1,'PageDown':i+1,' ':i+1,'ArrowLeft':i-1,'ArrowUp':i-1,'PageUp':i-1,'Home':0,'End':slides.length-1}[e.key];if(n!==undefined){e.preventDefault();show(n)}});
addEventListener('wheel',e=>{if(e.ctrlKey||Math.abs(e.deltaY)<10)return;e.preventDefault();let t=performance.now();if(t-lock>350){show(i+Math.sign(e.deltaY));lock=t}},{passive:false});
addEventListener('touchstart',e=>{if(e.touches.length===1)start=[e.touches[0].clientX,e.touches[0].clientY];else start=null},{passive:true});
addEventListener('touchcancel',()=>start=null);addEventListener('touchend',e=>{if(!start||!e.changedTouches.length)return;let x=e.changedTouches[0].clientX-start[0],y=e.changedTouches[0].clientY-start[1];start=null;let d=Math.abs(x)>Math.abs(y)?x:y;if(Math.abs(d)>45)show(i-Math.sign(d))},{passive:true});show(0);})();'''


def extract_pptx(path):
    """Read bounded trusted PPTX text, images and notes with existing provider."""
    from pptx import Presentation
    from pptx.enum.shapes import MSO_SHAPE_TYPE
    result = []
    for slide in Presentation(path).slides:
        title = slide.shapes.title
        item = {'title': title.text if title is not None else '', 'body': [], 'notes': '', 'images': []}
        for shape in slide.shapes:
            if shape.shape_type == MSO_SHAPE_TYPE.PICTURE:
                if shape.image.ext not in ('png', 'jpg', 'jpeg'):
                    raise ValueError('unsupported picture format')
                item['images'].append((shape.image.ext, shape.image.blob))
            elif shape.has_text_frame:
                if title is None or shape.shape_id != title.shape_id:
                    if shape.text.strip():
                        item['body'].append(shape.text)
            else:
                raise ValueError('unsupported shape; do not silently drop it')
        if slide.has_notes_slide and slide.notes_slide.notes_text_frame is not None:
            item['notes'] = slide.notes_slide.notes_text_frame.text
        result.append(item)
    return result


def render(slides, theme='swiss-modern', *, title='Presentation', lang='en'):
    """Pure construction. Reject unsupported density rather than discard content."""
    if not slides:
        raise ValueError('empty deck')
    bg, ink, accent, panel, family, motif, duration = THEMES[theme]
    heading = {'sans': 'Arial,"NanumSquare",sans-serif', 'serif': 'Georgia,"UnBatang",serif', 'mono': 'monospace'}[family]
    style = f':root{{--bg:{bg};--ink:{ink};--accent:{accent};--panel:{panel};--heading:{heading};--duration:{duration}ms}}'
    sections = []
    for idx, slide in enumerate(slides):
        body, images = slide.get('body', []), slide.get('images', [])
        if len(body) > 6 or len(images) > 1:
            raise ValueError('split dense slide or choose a different layout')
        if not slide['title'].strip():
            raise ValueError('slide requires title')
        cards = ''.join(f'<p class="card">{escape(s).replace(chr(10), "<br>")}</p>' for s in body)
        media = ''
        for ext, data in images:
            if ext not in ('png', 'jpg', 'jpeg') or len(data) > 8*1024*1024:
                raise ValueError('unsupported image')
            media = f'<img class="media" alt="{escape(slide.get("image_alt", "Slide illustration"))}" src="data:image/{"jpeg" if ext != "png" else "png"};base64,{b64encode(data).decode()}">'
        hidden = ' hidden' if idx else ''
        hero = ' hero' if idx == 0 and len(body) <= 1 else ''
        sections.append(f'<section class="slide {motif}{hero}" aria-label="Slide {idx+1}"{hidden}><span class="kicker">{escape(slide.get("label", title))} / {idx+1:02}</span><h1>{escape(slide["title"])}</h1><div class="body">{cards}</div>{media}<template class="notes">{escape(slide.get("notes", ""))}</template></section>')
    return f'<!doctype html><html lang="{escape(lang)}"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>{escape(title)}</title><style>{style}{CSS}</style><main>{"".join(sections)}</main><nav aria-label="Slide navigation"><button id="prev" aria-label="Previous slide">&#8592;</button><span id="count" aria-live="polite"></span><button id="next" aria-label="Next slide">&#8594;</button></nav><script>{JS}</script></html>'
