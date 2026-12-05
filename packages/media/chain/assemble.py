"""Scoped independent composition proof for the three actual provider clips."""
from fractions import Fraction
import json
from pathlib import Path
import subprocess
from timebase import keep_plan
from ffmpeg_keep import keep_filters
from retime import project_interval


def ff(*args):
    return subprocess.check_output(['ffmpeg','-nostdin','-v','error','-y',*map(str,args)])


def raw(path):
    return ff('-i',path,'-map','0:v:0','-pix_fmt','rgb24','-fps_mode','passthrough','-threads','1','-f','rawvideo','-')


def pcm(path):
    return ff('-i',path,'-map','0:a:0','-ac','1','-ar','48000','-f','s16le','-')


def clock(path,n):
    j=json.loads(subprocess.check_output(['ffprobe','-v','error','-select_streams','v:0','-show_frames','-show_streams','-of','json',str(path)]))
    tb=Fraction(j['streams'][0]['time_base'])
    assert [int(x['best_effort_timestamp'])*tb for x in j['frames']]==[Fraction(i,10) for i in range(n)]


stride=160*90*3
clips=[]
for source,count in [('motion.mkv',15),('rig.mkv',3),('explainer.mp4',25)]:
    out=Path(source).stem+'-normal.mkv'
    ff('-i',source,'-map','0:v:0','-an','-vf','fps=10,scale=160:90:force_original_aspect_ratio=decrease:force_divisible_by=2,pad=160:90:(ow-iw)/2:(oh-ih)/2,setsar=1',
       '-c:v','ffv1','-pix_fmt','bgr0','-fps_mode','cfr',out)
    a=raw(out)
    assert len(a)==count*stride,(source,len(a)//stride,count)
    clock(out,count)
    clips.append((out,a))
a=clips[0][1]
for start in (0,5,10):
    assert a[start*stride:(start+5)*stride]==a[start*stride:(start+1)*stride]*5
assert a[:stride]!=a[5*stride:6*stride]!=a[10*stride:11*stride]
args=[]
for path,_ in clips:
    args.extend(['-i',path])
ff(*args,'-f','lavfi','-i','sine=frequency=440:sample_rate=48000:duration=4.3',
   '-filter_complex','[0:v][1:v][2:v]concat=n=3:v=1:a=0[v]','-map','[v]','-map','3:a:0',
   '-c:v','ffv1','-pix_fmt','bgr0','-r','10','-fps_mode','cfr','-c:a','pcm_s16le','source.mkv')
expected=b''.join(a for _,a in clips)
assert raw('source.mkv')==expected
clock('source.mkv',43)
sound=pcm('source.mkv');assert len(sound)==43*4800*2
spans=[[0,5],[15,18],[33,43]]
plan=keep_plan('10',48000,43,spans)
ff('-i','source.mkv','-filter_complex',keep_filters(plan),'-map','[v]','-map','[a]','-c:v','ffv1','-pix_fmt','bgr0','-r','10','-fps_mode','cfr','-c:a','pcm_s16le','assembled.mkv')
assert raw('assembled.mkv')==b''.join(expected[a*stride:b*stride] for a,b in spans)
assert pcm('assembled.mkv')==b''.join(sound[a*4800*2:b*4800*2] for a,b in spans)
clock('assembled.mkv',18)
assert [(c,d) for _,_,c,d in project_interval(plan,'2/5','17/5')]==[(Fraction(2,5),Fraction(1,2)),(Fraction(1,2),Fraction(4,5)),(Fraction(4,5),Fraction(9,10))]
print('ADF_MEDIA_CHAIN_PASS=three sources,43 input frames,18 output frames,86400 retained PCM samples,three projected event pieces')
