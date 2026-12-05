"""Synthetic FFmpeg -> KeepPlan -> Remotion handoff fixture, no production IO API."""
import json
import subprocess
from fractions import Fraction
from pathlib import Path
from timebase import keep_plan
from ffmpeg_keep import keep_filters
from retime import project_interval


def ff(*args):
    return subprocess.check_output(['ffmpeg', '-nostdin', '-v', 'error', '-y', *map(str,args)])


def pcm(path):
    return ff('-i',path,'-map','0:a:0','-ac','1','-ar','48000','-f','s16le','-')


def video(path):
    return ff('-i',path,'-map','0:v:0','-pix_fmt','rgb24','-fps_mode','passthrough','-threads','1','-f','rawvideo','-')


def probe(path, *args):
    return json.loads(subprocess.check_output(['ffprobe','-v','error',*args,'-of','json',str(path)]))


def video_clock(path, count):
    j=probe(path,'-select_streams','v:0','-show_frames','-show_streams')
    tick=Fraction(j['streams'][0]['time_base'])
    assert [int(f['best_effort_timestamp'])*tick for f in j['frames']]==[Fraction(i,10) for i in range(count)]


p=Path('public')
source=Path('handoff-source.mkv')
args=[]
for hz in (220,440,660,880):
    args+=['-f','lavfi','-i',f'sine=frequency={hz}:sample_rate=48000:duration=0.5']
ff('-i',p/'clip #&.mp4',*args,'-filter_complex','[1:a][2:a][3:a][4:a]concat=n=4:v=0:a=1[a]',
   '-map','0:v:0','-map','[a]','-c:v','copy','-c:a','pcm_s16le',source)
raw=video(source); samples=pcm(source)
stride=96*64*3
assert len(raw)==20*stride and len(samples)==96000*2
video_clock(source,20)
audio=probe(source,'-select_streams','a:0','-show_streams')['streams'][0]
assert int(audio['sample_rate'])==48000 and Fraction(audio['start_time'])==0
plan=keep_plan('10',48000,20,[[0,5],[10,20]])
ff('-i',source,'-filter_complex',keep_filters(plan),'-map','[v]','-c:v','libx264','-crf','18','-pix_fmt','yuv420p',
   '-colorspace','bt709','-color_primaries','bt709','-color_trc','bt709','-color_range','tv','-r','10','-fps_mode','cfr',p/'kept.mp4',
   '-map','[a]','-c:a','pcm_s16le',p/'kept.wav')
assert pcm(p/'kept.wav')==samples[:24000*2]+samples[48000*2:96000*2]
actual=video(p/'kept.mp4')
assert len(actual)==15*stride
video_clock(p/'kept.mp4',15)
for i,j in enumerate([*range(5),*range(10,20)]):
    a=actual[(i*96*64+32*96+48)*3:(i*96*64+32*96+48)*3+3]
    b=raw[(j*96*64+32*96+48)*3:(j*96*64+32*96+48)*3+3]
    assert all(abs(x-y)<12 for x,y in zip(a,b)), (i,j,a,b)
intervals=[]
for _,_,lo,hi in project_interval(plan,'3/10','6/5'):
    a,b=lo*plan.fps,hi*plan.fps
    assert a.denominator==1 and b.denominator==1
    intervals.append([a.numerator,b.numerator])
assert intervals==[[3,5],[5,7]]
Path('handoff.json').write_text(json.dumps({'frames':plan.frames,'intervals':intervals})+'\n')
print('ADF_HANDOFF_FFMPEG=15 frames, 72000 samples, exact retained PCM; two projected pieces')
