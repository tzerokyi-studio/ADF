"""Existing editorial synthesis -> sample placement -> stereo WAV composition."""
import struct
import subprocess
import sys
import unittest
import wave
from pathlib import Path
from tempfile import TemporaryDirectory

from sfx import PRESETS, RATE, render_pcm16, synthesize

sys.path.insert(0, str(Path(__file__).resolve().parent / 'chain' / 'animation'))
from sound import PCM16Cue, SoundEvent, mix_events, samples, write_pcm16


class PCMCueTests(unittest.TestCase):
    def test_all_editorial_pcm_and_file_route(self):
        with TemporaryDirectory() as d:
            for name in PRESETS:
                with self.subTest(name=name):
                    seconds = None if name == 'countdown' else .03
                    data, info = render_pcm16(name, seconds=seconds, seed=4)
                    target = Path(d) / (name + '.wav')
                    self.assertEqual(synthesize(name, target, seconds=seconds, seed=4), info)
                    with wave.open(str(target), 'rb') as w:
                        self.assertEqual(w.readframes(w.getnframes()), data)
                        self.assertEqual(w.getnframes(), info['samples'])
                        self.assertEqual(w.getframerate(), RATE)
                    self.assertEqual(len(data), info['samples'] * 2)
                    self.assertEqual(data[:2] + data[-2:], bytes(4))

    def test_mixed_sample_placement_and_decoded_output(self):
        pcm = struct.pack('<4h', 0, 16383, -8192, 0)
        cue = PCM16Cue(2, RATE, pcm, gain=.5, pan=-1)
        material = SoundEvent(7, 160, 'wood', 7, gain=.25, pan=1)
        l, r = mix_events([cue, material], RATE, 200)
        self.assertEqual(l[:7], [0., 0., 0., 16383 / 32767 * .5,
                                -8192 / 32767 * .5, 0., 0.])
        self.assertEqual(r[:7], [0.] * 7)
        self.assertEqual(r[7:167], [v * .25 for v in samples(material, RATE)])
        self.assertTrue(all(abs(x) < 1e-15 for x in l[7:]))
        with TemporaryDirectory() as d:
            path = Path(d) / 'mix.wav'
            self.assertEqual(write_pcm16(path, RATE, l, r)['samples_per_channel'], 200)
            raw = subprocess.check_output(['ffmpeg', '-v', 'error', '-xerror',
                    '-i', str(path), '-map', '0:a:0', '-f', 's16le', '-'])
            decoded = list(struct.iter_unpack('<hh', raw))
            self.assertEqual(len(decoded), 200)
            self.assertEqual(decoded[3], (8192, 0))
            self.assertEqual(decoded[4], (-4096, 0))
            self.assertTrue(all(x == 0 for x, y in decoded[7:]))
            self.assertTrue(any(y for x, y in decoded[7:167]))

    def test_reject_off_clock_truncated_clipped(self):
        with self.assertRaises(ValueError):
            PCM16Cue(0, RATE, b'\x00')
        with self.assertRaises(ValueError):
            PCM16Cue(-1, RATE, b'\x00\x00')
        cue = PCM16Cue(1, RATE, struct.pack('<h', 32767), pan=-1)
        with self.assertRaises(ValueError):
            mix_events([cue], 24000, 2)
        with self.assertRaises(ValueError):
            mix_events([cue], RATE, 1)
        with self.assertRaises(ValueError):
            mix_events([cue, cue], RATE, 2)
        self.assertEqual(PCM16Cue(0, RATE, struct.pack('<h', -32768)).normalized(), [-1.])


if __name__ == '__main__':
    unittest.main()
