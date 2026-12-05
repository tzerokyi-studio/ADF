"""Scoped existing-provider proofs for caption timing, speed and pitch."""
import array
import math
import unittest
from fractions import Fraction
from pathlib import Path
from tempfile import TemporaryDirectory
from retime import project_interval
from timebase import keep_plan
from test_provider_paths import ff, frames, samples


def srt_time(value):
    ms = value * 1000
    if ms.denominator != 1:
        raise ValueError('fixture requires integral milliseconds')
    s, ms = divmod(ms.numerator, 1000)
    m, s = divmod(s, 60)
    h, m = divmod(m, 60)
    return f'{h:02}:{m:02}:{s:02},{ms:03}'


class RenderExtensions(unittest.TestCase):
    def test_caption_projection_to_actual_subtitle_pixels(self):
        with TemporaryDirectory() as folder:
            root = Path(folder)
            p = keep_plan('10',48000,30,[[0,10],[20,30]])
            pieces = project_interval(p,'1/2','5/2')
            self.assertEqual([(c,d) for _,_,c,d in pieces],[(Fraction(1,2),1),(1,Fraction(3,2))])
            cue = root/'cue.srt'
            cue.write_text('\n\n'.join(f'{i+1}\n{srt_time(Fraction(c))} --> {srt_time(Fraction(d))}\nTEST' for i,(_,_,c,d) in enumerate(pieces))+'\n',encoding='utf-8')
            source = root/'source.mkv'; out = root/'caption.mkv'
            ff('-f','lavfi','-i','color=black:s=160x100:r=10:d=2','-c:v','ffv1',source)
            ff('-i',source,'-vf',f'subtitles={cue}', '-c:v','ffv1',out)
            a,b=frames(source),frames(out); stride=160*100*3//2
            self.assertEqual(len(a),20*stride);self.assertEqual(len(b),len(a))
            for i in range(20):
                x,y=a[i*stride:(i+1)*stride],b[i*stride:(i+1)*stride]
                self.assertEqual(x!=y,5<=i<15)

    def test_speed_and_pitch_are_independent(self):
        with TemporaryDirectory() as folder:
            root=Path(folder); src=root/'video.mkv'; fast=root/'fast.mkv'; sound=root/'tone.wav'; pitch=root/'pitch.wav'
            ff('-f','lavfi','-i','nullsrc=s=32x32:r=10:d=2,geq=lum=N+32:cb=128:cr=128','-c:v','ffv1',src)
            ff('-i',src,'-vf','settb=1/1000,setpts=PTS/2,fps=20','-c:v','ffv1',fast)
            self.assertEqual(frames(src),frames(fast))
            from test_provider_paths import probe
            v=probe(fast,'-show_streams')['streams'][0]
            self.assertEqual(v['avg_frame_rate'],'20/1')
            ff('-f','lavfi','-i','sine=frequency=440:sample_rate=48000:duration=2','-c:a','pcm_s16le',sound)
            ff('-i',sound,'-af','rubberband=tempo=1:pitch=2','-c:a','pcm_s16le',pitch)
            def estimate(path):
                a=array.array('h');a.frombytes(samples(path));mid=a[24000:48000]
                crossings=sum(x<=0<y for x,y in zip(mid,mid[1:]))
                return len(a), crossings*2
            n1,f1=estimate(sound);n2,f2=estimate(pitch)
            self.assertEqual(n1,96000)
            self.assertLessEqual(abs(n2-n1),4800)
            self.assertLessEqual(abs(f1-440),4)
            self.assertLessEqual(abs(f2-880),12)


if __name__ == '__main__':
    unittest.main()
