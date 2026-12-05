"""Check actual video geometry, PTS and visible graph state; poster from decoded output."""
from fractions import Fraction
import json
from pathlib import Path
import subprocess
import sys

def ff(*args):
    return subprocess.check_output(['ffmpeg','-nostdin','-v','error','-y',*map(str,args)])

path=Path(sys.argv[1])
meta=json.loads(subprocess.check_output(['ffprobe','-v','error','-select_streams','v:0','-show_frames','-show_streams','-of','json',str(path)]))
stream=meta['streams'][0]
assert (stream['width'],stream['height'])==(160,90)
assert Fraction(stream['avg_frame_rate'])==10
tick=Fraction(stream['time_base'])
assert [int(f['best_effort_timestamp'])*tick for f in meta['frames']]==[Fraction(i,10) for i in range(25)]
raw=ff('-i',path,'-map','0:v:0','-pix_fmt','rgb24','-fps_mode','passthrough','-threads','1','-f','rawvideo','-')
stride=160*90*3
assert len(raw)==25*stride
def patch(frame,x,y,r=3):
    return [tuple(raw[(frame*160*90+v*160+u)*3:(frame*160*90+v*160+u)*3+3]) for v in range(y-r,y+r+1) for u in range(x-r,x+r+1)]
def red(p): return p[0]>p[1]+50 and p[0]>p[2]+50
def green(p): return p[1]>p[0]+35 and p[1]>p[2]+35
assert sum(map(red,patch(2,80,22)))>15
assert sum(map(red,patch(12,80,22)))==0
assert sum(map(green,patch(12,80,45)))==0
assert sum(map(green,patch(22,80,45)))>8
assert raw[2*stride:3*stride]!=raw[12*stride:13*stride]!=raw[22*stride:23*stride]
ff('-ss','2.2','-i',path,'-frames:v','1','-threads','1','poster.png')
poster=ff('-i','poster.png','-pix_fmt','rgb24','-threads','1','-f','rawvideo','-')
assert poster==raw[22*stride:23*stride]
assert json.loads(Path('scene-plan.json').read_text())['stages'][-1]['edges']==[['source','target']]
print('ADF_MANIM_PASS=actual-graph-state-pacing-and-poster')
