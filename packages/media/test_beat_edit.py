"""Scoped beat-to-frame composition with independent decoded A/V evidence."""
import struct
import subprocess
import unittest
import wave
from fractions import Fraction
from pathlib import Path
from tempfile import TemporaryDirectory


FPS = 30
SAMPLE_RATE = 48000
BEAT = Fraction(60, 138)
STRIDE = 16 * 16 * 3


def nearest(value):
    return (2 * value.numerator + value.denominator) // (2 * value.denominator)


def ff(*args, data=None):
    return subprocess.run(['ffmpeg', '-nostdin', '-y', '-v', 'error',
                           '-filter_threads', '1', *map(str, args)], input=data,
                          capture_output=True, check=True, timeout=30).stdout


class BeatEditTests(unittest.TestCase):
    def test_absolute_grid_and_actual_mux(self):
        beats = list(range(0, 93, 2))
        boundaries = [nearest(n * BEAT * FPS) for n in beats]
        self.assertEqual(boundaries[-1], 1200)
        widths = [b-a for a,b in zip(boundaries, boundaries[1:])]
        self.assertEqual(set(widths), {26, 27})
        self.assertNotEqual(sum([widths[0]]*len(widths)), boundaries[-1])
        self.assertTrue(any(b-a != widths[0] for a,b in zip(boundaries,boundaries[1:])))
        with TemporaryDirectory() as d:
            root = Path(d)
            wav, out = root/'pulse.wav', root/'beat.mkv'
            samples = bytearray(boundaries[-1]*1600*2)
            onsets = [nearest(n*BEAT*SAMPLE_RATE) for n in beats[:-1]]
            for onset in onsets:
                struct.pack_into('<h', samples, onset*2, 12000)
            with wave.open(str(wav), 'wb') as w:
                w.setparams((1, 2, SAMPLE_RATE, 0, 'NONE', 'not compressed'))
                w.writeframes(samples)
            colors = [bytes((16,48,96)), bytes((224,160,32))]
            video = b''.join(colors[i%2]*256*n for i,n in enumerate(widths))
            ff('-f','rawvideo','-pix_fmt','rgb24','-s','16x16','-r',FPS,'-i','-',
               '-i',wav,'-map','0:v:0','-map','1:a:0','-c:v','ffv1',
               '-pix_fmt','bgr0','-c:a','pcm_s16le',out,data=video)
            raw = ff('-i',out,'-map','0:v:0','-pix_fmt','rgb24','-threads','1',
                     '-fps_mode','passthrough','-f','rawvideo','-')
            pcm = ff('-i',out,'-map','0:a:0','-f','s16le','-')
            self.assertEqual(raw, video)
            self.assertEqual(pcm, samples)
            frames = [raw[i:i+STRIDE] for i in range(0,len(raw),STRIDE)]
            observed = [0]+[i for i in range(1,len(frames)) if frames[i]!=frames[i-1]]
            actual_onsets = [i for i,(v,) in enumerate(struct.iter_unpack('<h',pcm)) if v]
            self.assertEqual(observed, boundaries[:-1])
            self.assertEqual(actual_onsets, onsets)
            self.assertTrue(all(abs(Fraction(f,FPS)-Fraction(s,SAMPLE_RATE))
                                <= Fraction(1,2*FPS)+Fraction(1,2*SAMPLE_RATE)
                                for f,s in zip(observed,actual_onsets)))

    def test_impossible_grid_is_not_exact(self):
        times = [Fraction(0), Fraction(1,1000), Fraction(2,1000)]
        frames = [nearest(t*FPS) for t in times]
        self.assertEqual(frames,[0,0,0])
        self.assertFalse(all(a<b for a,b in zip(frames,frames[1:])))


if __name__ == '__main__':
    unittest.main()
