"""Independent grid counterexamples and actual selected-stream/mux proof."""
import json
import subprocess
import sys
import unittest
import wave
from fractions import Fraction
from pathlib import Path
from tempfile import TemporaryDirectory

from frame_observation import check_frame_grid, verify_frame_grid

ROOT = Path(__file__).resolve().parent


class FrameObservationTests(unittest.TestCase):
    def test_exact_grid_and_adverse_cases(self):
        obs = {'stream': {'time_base': '1/90000', 'avg_frame_rate': '30000/1001',
                          'width': 32, 'height': 24},
               'timestamps': [0, 3003, 6006]}
        self.assertEqual(check_frame_grid(obs, 3, '30000/1001', geometry=(32, 24)),
                         {'frames': 3, 'rate': '30000/1001'})
        for timestamps in ([1, 3004, 6007], [0, 3003, 6007], [0, 3003, None],
                           [0, 3003], [0, 3003, 3003], [0, 3003, 6006.1]):
            with self.subTest(timestamps=timestamps), self.assertRaises(ValueError):
                check_frame_grid(dict(obs, timestamps=timestamps), 3, '30000/1001')
        for frames, rate, geometry in ((0, '30000/1001', None), (3, 30, None),
                                       (3, 29.97, None), (3, '30000/1001', (24, 32))):
            with self.subTest(frames=frames, rate=rate, geometry=geometry), self.assertRaises(ValueError):
                check_frame_grid(obs, frames, rate, geometry=geometry)

    def test_actual_provider_and_mux(self):
        with TemporaryDirectory() as d:
            root = Path(d)
            src, audio, out = (root / n for n in ('picture.mp4', 'mix.wav', 'muxed.mp4'))
            subprocess.run(['ffmpeg', '-v', 'error', '-f', 'lavfi', '-i',
                            'testsrc2=size=32x24:rate=30', '-frames:v', '4',
                            '-c:v', 'libx264', '-threads', '1', str(src)], check=True)
            raw = json.loads(subprocess.check_output(['ffprobe', '-v', 'error',
                            '-select_streams', 'v:0', '-show_streams', '-show_frames',
                            '-of', 'json', str(src)]))
            tick = Fraction(raw['streams'][0]['time_base'])
            self.assertEqual([int(f['best_effort_timestamp']) * tick for f in raw['frames']],
                             [Fraction(0), Fraction(1, 30), Fraction(1, 15), Fraction(1, 10)])
            self.assertEqual(verify_frame_grid(src, 4, 30, geometry=(32, 24))['frames'], 4)
            with self.assertRaises(ValueError):
                verify_frame_grid(src, 3, 30)
            cli = [sys.executable, str(ROOT / 'frame_observation.py'), str(src), '4', '30',
                   '--geometry', '32', '24']
            self.assertEqual(json.loads(subprocess.check_output(cli))['frames'], 4)
            wrong = subprocess.run(cli[:-2] + ['24', '32'], capture_output=True)
            self.assertNotEqual(wrong.returncode, 0)
            with wave.open(str(audio), 'wb') as w:
                w.setparams((1, 2, 48000, 0, 'NONE', 'not compressed'))
                w.writeframes(b'\0\0' * 6400)
            mux = ROOT / 'chain' / 'animation' / 'mux.py'
            receipt = json.loads(subprocess.check_output([sys.executable, str(mux), str(src),
                                                         str(audio), str(out), '4']))
            self.assertTrue(receipt['picture_packets_preserved'])
            self.assertTrue(receipt['full_decode'])
            self.assertEqual(receipt['input_samples_per_channel'], 6400)
            self.assertEqual(receipt['audio_semantic_acceptance'], 'UNKNOWN')
            self.assertEqual(verify_frame_grid(out, 4, 30)['frames'], 4)


if __name__ == '__main__':
    unittest.main()
