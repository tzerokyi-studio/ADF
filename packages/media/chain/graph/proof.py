from pathlib import Path
import subprocess,json,sys,hashlib
from fractions import Fraction
from graph import scene,raster,W,H
out=Path(sys.argv[1]); out.mkdir(parents=True,exist_ok=True)
regular=next((str(p) for p in Path('/usr/share/fonts').rglob('DejaVuSans.ttf')),None); bold=next((str(p) for p in Path('/usr/share/fonts').rglob('DejaVuSans-Bold.ttf')),None)
assert regular and bold, 'approved DejaVu fonts unavailable'
sample=scene([1.2,2.1,3.4,5,9,24,51,78,100],100000)
def draw(t): return raster(sample,t,'Followers','Jan Feb Mar Apr May Jun Jul Aug Sep'.split(),regular,bold)
assert sample(0)[3]==0 and sample(3)[3]==100000
assert abs(sample(1.5)[3]-(1330-sample(1.5)[2][1])*100000/560)<1e-6
assert scene([5,10,0],0)(1.5)[3]>0 and scene([5,10,0],0)(3)[3]==0
for values,final in [([0,0],0),([5,0],100),([1,float('nan')],1)]:
    try: scene(values,final)
    except ValueError: pass
    else: raise AssertionError('invalid accepted')
frames=[hashlib.sha256(draw(t).tobytes()).hexdigest() for t in [1.5,3,3.8,1.5]]
assert frames[0]==frames[3] and frames[1]!=frames[2]
cmd=['ffmpeg','-v','error','-y','-f','rawvideo','-pix_fmt','rgb24','-s',f'{W}x{H}','-r','30','-i','-','-c:v','libx264','-threads','4','-crf','18','-pix_fmt','yuv420p',str(out/'graph.mp4')]
proc=subprocess.Popen(cmd,stdin=subprocess.PIPE)
for i in range(120): proc.stdin.write(draw(i/30).tobytes())
proc.stdin.close();assert proc.wait()==0
meta=json.loads(subprocess.check_output(['ffprobe','-v','error','-select_streams','v:0','-show_streams','-show_frames','-of','json',str(out/'graph.mp4')]))
s=meta['streams'][0];assert (s['width'],s['height'])==(W,H) and Fraction(s['avg_frame_rate'])==30
assert [int(f['best_effort_timestamp'])*Fraction(s['time_base']) for f in meta['frames']]==[Fraction(i,30) for i in range(120)]
subprocess.run(['ffmpeg','-v','error','-xerror','-i',str(out/'graph.mp4'),'-f','null','-'],check=True)
print(json.dumps({'frames':120,'fps':30,'size':[W,H],'random_access':True,'counter_tip':True,'zero_endpoint':True,'invalid_refusal':True,'full_decode':True,'source_parity':'UNKNOWN','frame_hashes':frames},indent=2))
