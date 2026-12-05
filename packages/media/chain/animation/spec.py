"""Candidate bounded scene-resource preparation; caller supplies accepted facts and intent."""
import json
from fractions import Fraction
from pathlib import Path
ROOT=Path(__file__).resolve().parent
DEFAULTS={
 'steps':{'lines':['small steps','look back'],'steps':5,'light':False},
 'branching':{'lines':['one choice','many paths'],'depth':9,'seed':5,'light':False},
 'route':{'destination':'Studio','minutes':9,'distance':2.8,'unit':'km','places':['','','','',''],'accent':'#2f7cf6','seed':7,'schematic':True},
 'exploded':{'title':'Phone','subtitle':'Illustrative layers','labels':[['Cover glass',''],['Display',''],['Frame',''],['Board',''],['Battery',''],['Back glass','']],'time':'9:41','date':'','accent':'#F08A5D','illustrative':True},
 'science':{'lines':['Could every planet fit','between Earth and the Moon?','At its farthest, yes.'],'tag':'They all fit','illustrative':True},
 'retro':{'lines':['he waited every day','time passed'],'sign':'STATION','prev':'','next':'','snow':True},
 'voxel':{'lines':['block by block','home.']},
}
def resolve(name,supplied):
 if name not in DEFAULTS or not isinstance(supplied,dict): raise ValueError('unknown scene or malformed spec')
 if set(supplied)-set(DEFAULTS[name])-{'hold'}: raise ValueError('unsupported fields')
 s={**DEFAULTS[name],**supplied}
 for k,v in DEFAULTS[name].items():
  if type(v) in (bool,int,str) and type(s[k]) is not type(v): raise ValueError(k)
 if 'lines' in s and (not isinstance(s['lines'],list) or not 1<=len(s['lines'])<=(3 if name=='science' else 2) or any(not isinstance(x,str) for x in s['lines'])): raise ValueError('captions')
 if name=='steps' and not 3<=s['steps']<=7: raise ValueError('steps')
 if name=='branching' and not 6<=s['depth']<=10: raise ValueError('depth')
 if name=='route':
  import math,re
  if s['schematic'] is not True or not s['destination'] or s['unit'] not in ('km','mi') or any(type(s[k]) not in (int,float) or not math.isfinite(s[k]) or s[k]<=0 for k in ('minutes','distance')): raise ValueError('schematic only; explicit metrics')
  if not isinstance(s['places'],list) or len(s['places'])!=5 or any(not isinstance(x,str) for x in s['places']): raise ValueError('places')
  if not re.fullmatch(r'#[0-9a-fA-F]{6}',s['accent']): raise ValueError('accent')
 if name=='exploded' and (s['illustrative'] is not True or not isinstance(s['labels'],list) or len(s['labels'])!=6 or any(not isinstance(x,list) or len(x)!=2 or any(not isinstance(y,str) for y in x) for x in s['labels'])): raise ValueError('six illustrative labels')
 if name=='science' and any(s[k]!=v for k,v in DEFAULTS[name].items()): raise ValueError('fixed science example; author new verified geometry for other facts')
 if name=='steps':
  n=s['steps'];d=Fraction('2.6')+min(Fraction('.5'),max(Fraction('.3'),Fraction('1.6')/(n-1)))*(n-2)
 elif name=='branching': d=Fraction(2)+Fraction('.25')*(s['depth']-1)
 else: d=Fraction({'route':'4','exploded':'4.2','science':'4','retro':'4.8','voxel':'4'}[name])
 h=s.get('hold',0)
 if type(h) not in (int,float,str): raise ValueError('hold')
 h=Fraction(str(h))
 if not 0<=h<=60: raise ValueError('hold')
 return s,d+h,d
def prepare(name,spec,dest):
 s,d,active=resolve(name,spec)
 html=(ROOT/'resources'/f'{name}.html').read_text().replace('__SPEC__',json.dumps(s,ensure_ascii=False,allow_nan=False).replace('<','\\u003c')).replace('__DURATION__',str(float(active)))
 note={'route':'Illustrative route · not navigation','exploded':'Illustrative example','science':'Illustrative example'}.get(name)
 if note: html=html.replace('</body>',f'<div style="position:absolute;z-index:999;top:220px;left:120px;font:24px sans-serif;color:#888">{note}</div></body>')
 dest=Path(dest);dest.mkdir(parents=True,exist_ok=False);(dest/'index.html').write_text(html)
 return {'name':name,'duration':str(d),'active':float(active),'frames':-(-d.numerator*30//d.denominator),'fps':30}
