"""Compact procedural editorial sounds: standard library, no assets or model."""
import argparse
import json
import math
import random
import struct
import wave
from pathlib import Path

RATE = 48000
PRESETS = {
    'whoosh': ('sweep', .7, 15), 'riser': ('rise', 2., 15),
    'downlifter': ('fall', 2., 15), 'reverse-cymbal': ('shimmer', 2., 15),
    'swell': ('swell', 3., 15), 'glitch': ('glitch', .32, 15),
    'click': ('click', .08, 15), 'impact': ('impact', .5, 15),
    'success': ('chime', .75, 15), 'error': ('buzz', .5, 15),
    'beep': ('beep', .15, 15), 'countdown': ('countdown', 4., 15),
    'intro': ('intro', 2.6, 15), 'outro': ('outro', 3.6, 15),
    'room-tone': ('room', 3., 30), 'hvac': ('hvac', 3., 30),
}


def relative_gain(voice_lufs, sound_lufs, under_db, *, max_boost_db=None, as_db=False):
    """Measured gain estimate, never a mastering verdict.

    Default: legacy attenuation-only linear multiplier. With an explicit
    nonnegative boost budget, return None for missing/silent observations or
    a correction exceeding the budget. as_db selects signed dB output.
    """
    if not math.isfinite(voice_lufs) or not math.isfinite(under_db) or under_db < 0:
        raise ValueError('invalid measured levels')
    if max_boost_db is None:
        if not math.isfinite(sound_lufs):
            raise ValueError('invalid measured levels')
        gain = min(0., voice_lufs - under_db - sound_lufs)
    else:
        if isinstance(max_boost_db, bool) or not math.isfinite(max_boost_db) or max_boost_db < 0:
            raise ValueError('invalid boost budget')
        if sound_lufs is None or sound_lufs == -math.inf:
            return None
        if isinstance(sound_lufs, bool) or not math.isfinite(sound_lufs):
            raise ValueError('invalid measured levels')
        gain = voice_lufs - under_db - sound_lufs
        if gain > max_boost_db:
            return None
    return gain if as_db else 10 ** (gain / 20)


def render_pcm16(name, *, seconds=None, seed=0):
    """Render existing editorial recipes to mono PCM16 bytes, without file I/O."""
    family, default, under = PRESETS[name]
    seconds = default if seconds is None else seconds
    if not math.isfinite(seconds) or not .03 <= seconds <= 60:
        raise ValueError('duration .03..60 seconds')
    if family == 'countdown' and seconds != default:
        raise ValueError('countdown requires four seconds')
    n = round(seconds * RATE)
    rng = random.Random(seed); phase = low = band = 0.; result = []
    notes = {'chime': (880,1320), 'intro': (523,659,784,1047), 'outro': (784,659,523)}
    for i in range(n):
        t=i/RATE; p=i/(n-1); white=rng.uniform(-1,1)
        low += .035*(white-low)
        if family in ('sweep','rise','fall','shimmer','swell'):
            q=1-abs(2*p-1) if family=='sweep' else 1-p if family=='fall' else p
            f=220*(18**q) if family!='shimmer' else 5700
            a=1-math.exp(-2*math.pi*f/RATE)
            band+=a*(white-band)
            v=(white-band)*.15+band
            env=math.sin(math.pi*p)**1.7 if family=='sweep' else (1-p)**2 if family=='fall' else p**2
            if family=='swell': v=.4*v+.1*sum(math.sin(2*math.pi*h*t) for h in (220,277,330))
            if family in ('rise','fall'):
                phase+=2*math.pi*(110*8**q)/RATE; v+=.13*math.sin(phase)
            v*=env
        elif family in notes:
            step=seconds*.17; v=0.
            for j,h in enumerate(notes[family]):
                u=t-j*step
                if u>=0: v+=sum(math.sin(2*math.pi*h*r*u)*g*math.exp(-u*(4+r)) for r,g in ((1,1),(2,.25),(2.76,.12)))*min(1,u/.004)
        elif family in ('room','hvac'):
            v=.7*low+.012*white
            if family=='hvac': v+=.024*math.sin(2*math.pi*50*t)+.012*math.sin(2*math.pi*100*t)
        elif family=='glitch':
            f=(220,660,440,1320)[int(t/.035)%4]; v=(round(math.sin(2*math.pi*f*t)*3)/3+.18*white)*(1-p)
        elif family=='impact':
            phase+=2*math.pi*(45+110*math.exp(-t*35))/RATE; v=math.sin(phase)*math.exp(-t*12)+.25*white*math.exp(-t*45)
        elif family=='click': v=(.7*white+.3*math.sin(2*math.pi*1600*t))*math.exp(-t*65)
        elif family=='buzz': v=(math.sin(2*math.pi*140*t)+.35*math.sin(2*math.pi*420*t))*(1 if int(t/.12)%2==0 else 0)
        else:
            u=t%1 if family=='countdown' else t
            dur=(.5 if t>=3 else .13) if family=='countdown' else seconds
            f=(1760 if t>=3 else 880) if family=='countdown' else 1000
            v=math.sin(2*math.pi*f*u)*max(0,min(1,u/.005,(dur-u)/.025))
        result.append(v*min(1.,i/240,(n-1-i)/480))
    peak=max(map(abs,result))
    if not peak: raise ValueError('silent output')
    pcm=struct.pack(f'<{n}h',*(round(v/peak*16383) for v in result))
    return pcm, {'id':name,'samples':n,'sample_rate':RATE,'peak_dbfs':-6.02,'suggested_under_voice_db':under,'seed':seed}


def synthesize(name, output, *, seconds=None, seed=0):
    pcm, info = render_pcm16(name, seconds=seconds, seed=seed)
    with Path(output).open('xb') as f:
        with wave.open(f,'wb') as w:
            w.setparams((1,2,RATE,0,'NONE','not compressed')); w.writeframes(pcm)
    return info


if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__); p.add_argument('name',choices=PRESETS); p.add_argument('output'); p.add_argument('--seconds',type=float); p.add_argument('--seed',type=int,default=0)
    a=p.parse_args(); print(json.dumps(synthesize(a.name,a.output,seconds=a.seconds,seed=a.seed)))
