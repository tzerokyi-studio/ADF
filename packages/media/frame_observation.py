"""Shared selected-frame observation adapter for Media's existing FFmpeg route.

Local authorized paths only. Indices refer to selected decoded frames.
"""
import json
import subprocess
from pathlib import Path
from hashlib import sha256
from fractions import Fraction


def _local(path):
    p=Path(path).resolve()
    if not p.is_file():
        raise FileNotFoundError(p)
    return p


def _run(cmd, **kwargs):
    return subprocess.run(cmd,check=True,stdout=subprocess.PIPE,stderr=subprocess.PIPE,**kwargs).stdout


def source_digest(path):
    digest=sha256()
    with _local(path).open('rb') as f:
        for chunk in iter(lambda:f.read(1024*1024),b''):
            digest.update(chunk)
    return digest.hexdigest()


def observe_video(path):
    """Exact decoded frame indices with observed timestamps, not guessed CFR."""
    p=_local(path)
    raw=_run(['ffprobe','-v','error','-select_streams','v:0','-show_streams',
              '-show_frames','-show_entries',
              'stream=width,height,avg_frame_rate,time_base,color_space,color_transfer,color_primaries,color_range:frame=best_effort_timestamp',
              '-of','json',str(p)])
    obs=json.loads(raw)
    if len(obs.get('streams',[]))!=1 or not obs.get('frames'):
        raise ValueError('missing selected video observations')
    return {'stream':obs['streams'][0],
            'timestamps':[f.get('best_effort_timestamp') for f in obs['frames']]}


def select_indices(count, samples=12):
    if count<1 or samples<1:
        raise ValueError('invalid sample population')
    n=min(count,samples)
    if n==1:
        return [count//2]
    lo,hi=int(count*.05),count-1-int(count*.05)
    if hi-lo+1<n:
        lo,hi=0,count-1
    return [lo+(hi-lo)*i//(n-1) for i in range(n)]


def sample_frames(path, *, indices=None, samples=12, width=128, height=72):
    """Extract observed selected decoded indices; missing output fails as a whole."""
    p=_local(path)
    identity=source_digest(p)
    obs=observe_video(p)
    total=len(obs['timestamps'])
    ids=select_indices(total,samples) if indices is None else list(indices)
    if not ids or ids!=sorted(set(ids)) or any(type(i)!=int or not 0<=i<total for i in ids):
        raise ValueError('require ordered distinct observed indices')
    if not 1<=width<=4096 or not 1<=height<=4096:
        raise ValueError('invalid sample geometry')
    expr='+'.join('eq(n\\,%d)'%i for i in ids)
    raw=_run(['ffmpeg','-v','error','-xerror','-i',str(p),'-map','0:v:0',
              '-vf',f'select={expr},scale={width}:{height}:flags=area',
              '-fps_mode','passthrough','-frames:v',str(len(ids)),
              '-pix_fmt','rgb24','-f','rawvideo','pipe:1'])
    step=width*height*3
    if len(raw)!=step*len(ids):
        raise ValueError('incomplete selected decode')
    frames=[tuple(tuple(v/255 for v in raw[k:k+3])
                  for k in range(off,off+step,3)) for off in range(0,len(raw),step)]
    if source_digest(p)!=identity:
        raise ValueError('source changed during observation')
    return {'source_sha256':identity,'frames':frames,'indices':ids,'timestamps':[obs['timestamps'][i] for i in ids],
            'stream':obs['stream'],'geometry':[width,height],'source':str(p)}

def check_frame_grid(observation, frames, rate, *, geometry=None):
    """Require the approved zero-origin exact CFR grid, not just nominal rate.

    Consumes the existing decoded-frame observation. No full-decode,
    picture-identity, source freshness or semantic acceptance claim.
    """
    if type(frames) is not int or frames < 1:
        raise ValueError('positive expected frame count required')
    if isinstance(rate, bool) or not isinstance(rate, (int, str, Fraction)):
        raise ValueError('exact expected rate required')
    try:
        rate = Fraction(rate)
        stream = observation['stream']
        pts = observation['timestamps']
        tick = Fraction(stream['time_base'])
        actual_rate = Fraction(stream['avg_frame_rate'])
    except (KeyError, TypeError, ValueError, ZeroDivisionError) as e:
        raise ValueError('missing or invalid frame clock observation') from e
    if rate <= 0 or tick <= 0 or actual_rate != rate or len(pts) != frames:
        raise ValueError('frame clock mismatch')
    if geometry is not None and (stream.get('width'), stream.get('height')) != tuple(geometry):
        raise ValueError('frame geometry mismatch')
    for i, stamp in enumerate(pts):
        if (type(stamp) is not int and
                not (isinstance(stamp, str) and stamp.lstrip('-').isdigit())):
            raise ValueError('missing or invalid frame timestamp')
        if int(stamp) * tick != Fraction(i) / rate:
            raise ValueError('frame clock mismatch')
    return {'frames': frames, 'rate': str(rate)}


def verify_frame_grid(path, frames, rate, *, geometry=None):
    """Observe the selected video once and check the exact approved grid."""
    return check_frame_grid(observe_video(path), frames, rate, geometry=geometry)


if __name__ == '__main__':
    import argparse
    p = argparse.ArgumentParser(description='Observe and verify the exact selected video frame grid')
    p.add_argument('video')
    p.add_argument('frames', type=int)
    p.add_argument('rate')
    p.add_argument('--geometry', nargs=2, type=int)
    a = p.parse_args()
    print(json.dumps(verify_frame_grid(a.video, a.frames, a.rate, geometry=a.geometry)))
