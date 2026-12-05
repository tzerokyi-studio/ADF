"""Scoped actual provider fixture, not listening or source-agent parity."""
import array
import math
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest
import wave

from sound_edit import bed_gain, contact_start, cue_ducks


@unittest.skipUnless(shutil.which('ffmpeg'), 'FFmpeg unavailable')
class SoundEditProviderTest(unittest.TestCase):
    def test_exact_contact_and_duck(self):
        rate = 48000
        length = rate
        windows, unresolved = cue_ducks(
            [('speech', 12000, 24000)], rate, length,
            {'speech': ('under', 0, 12, '1/20', '1/20')},
        )
        self.assertEqual(unresolved, ())
        bed = [round(12000 * bed_gain(n, windows)) for n in range(length)]
        original = [0] * 240 + [8000] + [0] * 239
        placement = contact_start(30000, 240, len(original), length)
        self.assertEqual(placement['verdict'], 'PASS')
        cue = [0] * length
        start = placement['start']
        cue[start:start + len(original)] = original
        with tempfile.TemporaryDirectory() as folder:
            folder = Path(folder)
            for name, data in [('bed', bed), ('cue', cue)]:
                with wave.open(str(folder / (name + '.wav')), 'wb') as w:
                    w.setparams((1, 2, rate, 0, 'NONE', 'not compressed'))
                    pcm = array.array('h', data)
                    if __import__('sys').byteorder != 'little':
                        pcm.byteswap()
                    w.writeframes(pcm.tobytes())
            out = folder / 'mix.wav'
            subprocess.run(['ffmpeg', '-nostdin', '-v', 'error', '-i', str(folder / 'bed.wav'),
                            '-i', str(folder / 'cue.wav'), '-filter_complex',
                            '[0:a][1:a]amix=inputs=2:normalize=0:duration=first',
                            '-c:a', 'pcm_s16le', str(out)], check=True, capture_output=True)
            raw = subprocess.run(['ffmpeg', '-nostdin', '-v', 'error', '-xerror', '-i', str(out),
                                  '-f', 's16le', '-'], check=True, capture_output=True).stdout
        observed = array.array('h')
        observed.frombytes(raw)
        if __import__('sys').byteorder != 'little':
            observed.byteswap()
        self.assertEqual(len(observed), length)
        expected = [b + c for b, c in zip(bed, cue)]
        self.assertLessEqual(max(abs(a - b) for a, b in zip(observed, expected)), 1)
        self.assertEqual([i for i, (a, b) in enumerate(zip(observed, bed)) if abs(a-b)>1], [30000])
        self.assertAlmostEqual(20 * math.log10(abs(observed[18000]) / 12000), -12, places=2)
        self.assertEqual(observed[0], 12000)
        self.assertEqual(observed[-1], 12000)


if __name__ == '__main__':
    unittest.main()
