import subprocess
from pathlib import Path
import json

def ff(*args):
    return subprocess.check_output(['ffmpeg','-nostdin','-v','error','-y',*map(str,args)])
def raw(f):
    return ff('-i',f,'-pix_fmt','rgb24','-fps_mode','passthrough','-threads','1','-f','rawvideo','-')
frames=[raw(f'rig-{i}.png') for i in range(4)]
assert all(len(x)==160*90*3 for x in frames)
assert frames[0]==frames[3] and frames[0]!=frames[1] and frames[1]!=frames[2]
for data in frames[:3]:
    pixels=list(zip(data[::3],data[1::3],data[2::3]))
    assert sum(r>g+40 and r>b+40 for r,g,b in pixels)>25
    assert sum(g>r+40 and g>b+40 for r,g,b in pixels)>25
ff('-framerate','10','-i','rig-%d.png','-frames:v','3','-c:v','ffv1','-pix_fmt','bgr0','rig.mkv')
assert raw('rig.mkv')==b''.join(frames[:3])
print('ADF_BLENDER_PASS=actual-render-to-lossless-video')
