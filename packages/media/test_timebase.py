import json
import subprocess
import tempfile
import unittest
from pathlib import Path
from fractions import Fraction
from timebase import KeepSegment, keep_plan
from ffmpeg_keep import keep_filters


def ff(*args):
    return subprocess.run(['ffmpeg', '-nostdin', '-v', 'error', '-y', *map(str, args)],
                          check=True, capture_output=True, timeout=30).stdout


def picture(path):
    return ff('-i', path, '-map', '0:v:0', '-f', 'rawvideo', '-pix_fmt', 'yuv420p',
              '-fps_mode', 'passthrough', '-threads', '1', '-')


def sound(path):
    return ff('-i', path, '-map', '0:a:0', '-f', 's16le', '-c:a', 'pcm_s16le', '-')


def probe(path, *options):
    raw = subprocess.run(['ffprobe', '-v', 'error', *options, '-of', 'json', str(path)],
                         check=True, capture_output=True, timeout=30).stdout
    return json.loads(raw)


def assert_clock(test, path, selector, fps_or_samples, expected_count):
    data = probe(path, '-select_streams', selector, '-show_streams', '-show_frames')
    tick = Fraction(data['streams'][0]['time_base'])
    cursor = 0
    for frame in data['frames']:
        actual = int(frame['best_effort_timestamp']) * tick
        test.assertLessEqual(abs(actual - Fraction(cursor, fps_or_samples)), tick)
        cursor += 1 if selector == 'v:0' else int(frame['nb_samples'])
    test.assertEqual(cursor, expected_count)


class TimebaseTests(unittest.TestCase):
    def test_exact_rate_and_mapping(self):
        p = keep_plan('30000/1001', 48000, 100, [[5, 15], [40, 60]])
        self.assertEqual(p.segments[1], KeepSegment((40, 60), (64064, 96096), (10, 30), (16016, 48048)))
        self.assertEqual(p.samples, 48048)

    def test_refusals(self):
        for rate, spans in [('29.97', [[0, 5]]), ('30', [[4, 8], [7, 9]]),
                            ('30', [[0, 61]]), ('30', [[True, 5]]),
                            ('30000/1001', [[1, 2]]), ('30', [])]:
            with self.subTest(rate=rate, spans=spans), self.assertRaises(ValueError):
                keep_plan(rate, 48000, 60, spans)

    def test_actual_ffmpeg_ripple_cut(self):
        with tempfile.TemporaryDirectory() as folder:
            src, out = Path(folder)/'source.mkv', Path(folder)/'cut.mkv'
            ff('-f', 'lavfi', '-i', 'nullsrc=s=16x16:r=30:d=2,geq=lum=N+16:cb=128:cr=128',
               '-f', 'lavfi', '-i', 'aevalsrc=0.5*sin(2*PI*(200*t+100*t*t)):s=48000:d=2',
               '-c:v', 'ffv1', '-c:a', 'pcm_s16le', src)
            meta = probe(src, '-count_frames', '-show_streams')['streams']
            video, audio = meta
            self.assertEqual([video['codec_type'], audio['codec_type']], ['video', 'audio'])
            self.assertEqual(video['r_frame_rate'], video['avg_frame_rate'])
            p = keep_plan(video['r_frame_rate'], int(audio['sample_rate']),
                          int(video['nb_read_frames']), [[5, 15], [30, 45]])
            assert_clock(self, src, 'v:0', 30, 60)
            assert_clock(self, src, 'a:0', 48000, 96000)
            ff('-i', src, '-filter_complex', keep_filters(p), '-map', '[v]', '-map', '[a]',
               '-c:v', 'ffv1', '-c:a', 'pcm_s16le', '-fps_mode', 'passthrough', out)
            v, a = picture(src), sound(src)
            stride = 16*16*3//2
            self.assertEqual(len(v), 60*stride)
            self.assertEqual(len(a), 96000*2)
            expected_v = v[5*stride:15*stride]+v[30*stride:45*stride]
            expected_a = a[8000*2:24000*2]+a[48000*2:72000*2]
            self.assertEqual(picture(out), expected_v)
            self.assertEqual(sound(out), expected_a)
            assert_clock(self, out, 'v:0', 30, 25)
            assert_clock(self, out, 'a:0', 48000, 40000)
            self.assertNotEqual(picture(out), v[6*stride:16*stride]+v[30*stride:45*stride])
            self.assertNotEqual(sound(out), a[8001*2:24001*2]+a[48000*2:72000*2])


if __name__ == '__main__':
    unittest.main()
