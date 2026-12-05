"""Assemble observed successful clips into one review reel; no missing clip is a PASS."""
import json,subprocess,sys
from pathlib import Path
from fractions import Fraction

root=Path(sys.argv[1]).resolve()
receipt=json.loads((root/'receipt.json').read_text())
status={r['name']:r['status'] for r in receipt}
names=['graph','steps','branching','route','exploded','science','retro','voxel','cartoon2d','cartoon3d']
def run(*args): subprocess.run(['ffmpeg','-nostdin','-v','error','-y',*map(str,args)],check=True)
def count(p):
 data=json.loads(subprocess.check_output(['ffprobe','-v','error','-select_streams','v:0','-show_streams','-show_frames','-of','json',str(p)]))
 s=data['streams'][0];tick=Fraction(s['time_base'])
 pts=[int(f['best_effort_timestamp'])*tick for f in data['frames']]
 assert pts==[Fraction(i,30) for i in range(len(pts))]
 return len(pts)
def clip(name,source=False):
 key='source-'+name if source else name
 p=root/key/('graph.mp4' if key=='graph' else 'out.mp4')
 return p if status.get(key)=='PASS' and p.is_file() else None

parts=[]; index=[]; offset=0
for i,n in enumerate(names):
 left,right=clip(n,True),clip(n)
 if not left and not right:
  index.append({'scene':n,'status':'NO_RENDER','start_frame':None});continue
 counts=[count(p) for p in (left,right) if p]; frames=max(counts)
 args=[]; filters=[]
 for k,p in enumerate((left,right)):
  if p:
   args+=['-i',p]
  else:
   args+=['-f','lavfi','-i','color=c=0x242424:s=540x960:r=30']
  tag='SOURCE RESOURCE' if k==0 else 'ADF CANDIDATE'
  if not p: tag+=' - MISSING'
  filters.append(f"[{k}:v]scale=540:960:force_original_aspect_ratio=decrease,pad=540:960:(ow-iw)/2:(oh-ih)/2,setsar=1,tpad=stop_mode=clone:stop_duration={float(Fraction(frames,30))},trim=end_frame={frames},setpts=N/30/TB,pad=540:1040:0:80:color=0x171717,drawtext=text='{tag}':fontcolor=white:fontsize=22:x=(w-tw)/2:y=10,drawtext=text='{i+1:02d} {n}':fontcolor=white:fontsize=20:x=(w-tw)/2:y=43[v{k}]")
 filters.append('[v0][v1]hstack=inputs=2[v]')
 p=root/f'review-{i:02d}.mp4'
 run(*args,'-filter_complex_threads','1','-filter_complex',';'.join(filters),'-map','[v]','-frames:v',frames,'-r','30','-c:v','libx264','-threads','4','-pix_fmt','yuv420p',p)
 assert count(p)==frames
 parts.append(p);index.append({'scene':n,'source':bool(left),'candidate':bool(right),'start_frame':offset,'frames':frames,'comparison':'same authored scene input; not independent reasoning parity'});offset+=frames
if not parts: raise SystemExit('No verified render to assemble')
listing=root/'review-concat.txt';listing.write_text(''.join(f"file '{p.name}'\n" for p in parts))
final=root/'animation-comparison.mp4'
run('-f','concat','-safe','1','-i',listing,'-c','copy',final)
try: assert count(final)==offset
except (AssertionError,KeyError):
 run('-f','concat','-safe','1','-i',listing,'-vf','setpts=N/30/TB','-r','30','-c:v','libx264','-threads','4','-pix_fmt','yuv420p',final)
 assert count(final)==offset
run('-xerror','-i',final,'-f','null','-')
(root/'comparison-index.json').write_text(json.dumps({'frames':offset,'fps':30,'scenes':index,'semantic_parity':'UNKNOWN'},indent=2))
