"""Compose the same immutable plan into independent edit and event consumers."""
import unittest
from dataclasses import FrozenInstanceError
from fractions import Fraction
from test_provider_paths import ff, frames, samples
from test_timebase import assert_clock
from ffmpeg_keep import keep_filters
from retime import project_interval
from timebase import keep_plan
from tempfile import TemporaryDirectory
from pathlib import Path


class CompositionTests(unittest.TestCase):
    def test_immutable_handoff(self):
        ranges = [[5, 15], [30, 45]]
        plan = keep_plan('30', 48000, 60, ranges)
        ranges[0][0] = 0
        self.assertEqual(plan.segments[0].source_frames, (5, 15))
        with self.assertRaises(FrozenInstanceError):
            plan.frames = 99
        with self.assertRaises(FrozenInstanceError):
            plan.segments[0].source_frames = (0, 15)
        with self.assertRaises(TypeError):
            plan.segments[0].source_frames[0] = 0

    def test_provider_composition(self):
        with TemporaryDirectory() as folder:
            root = Path(folder)
            src = root/'source.mkv'
            ff('-f', 'lavfi', '-i', 'nullsrc=s=32x32:r=10:d=3,geq=lum=N+32:cb=128:cr=128',
               '-f', 'lavfi', '-i', 'aevalsrc=0.5*sin(2*PI*(200*t+100*t*t)):s=48000:d=3',
               '-c:v', 'ffv1', '-c:a', 'pcm_s16le', src)
            stride = 32*32*3//2
            raw, pcm = frames(src), samples(src)
            assert_clock(self, src, 'v:0', 10, 30)
            assert_clock(self, src, 'a:0', 48000, 144000)
            for name, spans, indices in [('single', [[5, 15]], list(range(5, 15))),
                    ('multi', [[0, 10], [20, 30]], list(range(10))+list(range(20, 30)))]:
                with self.subTest(name=name):
                    p = keep_plan('10', 48000, 30, spans)
                    out = root/(name+'.mkv')
                    ff('-i', src, '-filter_complex', keep_filters(p), '-map', '[v]', '-map', '[a]',
                       '-c:v', 'ffv1', '-c:a', 'pcm_s16le', '-fps_mode', 'passthrough', out)
                    expected_v = b''.join(raw[i*stride:(i+1)*stride] for i in indices)
                    expected_a = b''.join(pcm[i*9600:(i+1)*9600] for i in indices)
                    self.assertEqual(frames(out), expected_v)
                    self.assertEqual(samples(out), expected_a)
                    assert_clock(self, out, 'v:0', 10, len(indices))
                    assert_clock(self, out, 'a:0', 48000, len(indices)*4800)
                    event = project_interval(p, '1/2', '5/2')
                    graph = '+'.join(f'gte(n,{int(c*p.fps)})*lt(n,{int(d*p.fps)})' for _, _, c, d in event)
                    self.assertTrue(all(c*p.fps == int(c*p.fps) and d*p.fps == int(d*p.fps) for _, _, c, d in event))
                    decorated = root/(name+'-event.mkv')
                    ff('-i', out, '-vf', f"drawbox=x=4:y=4:w=8:h=8:color=white:t=fill:enable='{graph}'",
                       '-c:v', 'ffv1', '-c:a', 'copy', '-fps_mode', 'passthrough', decorated)
                    observed = frames(decorated)
                    self.assertEqual(len(observed), len(expected_v))
                    self.assertEqual(samples(decorated), expected_a)
                    for j, source in enumerate(indices):
                        a = expected_v[j*stride:(j+1)*stride]
                        b = observed[j*stride:(j+1)*stride]
                        if 5 <= source < 25:
                            self.assertEqual(b[5*32+5], 235)
                            self.assertEqual(a[0], b[0])
                            self.assertNotEqual(a, b)
                        else:
                            self.assertEqual(a, b)
                    self.assertEqual(project_interval(p, '3', '4'), [])


if __name__ == '__main__':
    unittest.main()
