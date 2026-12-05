"""Scoped signal checks, not auditory or upstream waveform parity."""
import math
import struct
import tempfile
import unittest
import wave
from pathlib import Path

import sfx


class SfxTest(unittest.TestCase):
    def test_all_presets(self):
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp)
            for name in sfx.PRESETS:
                with self.subTest(name=name):
                    p=root/(name+'.wav'); info=sfx.synthesize(name,p)
                    with wave.open(str(p),'rb') as w:
                        self.assertEqual((w.getframerate(),w.getnchannels(),w.getsampwidth(),w.getnframes()),(48000,1,2,info['samples']))
                        values=struct.unpack(f'<{w.getnframes()}h',w.readframes(w.getnframes()))
                    self.assertEqual((values[0],values[-1],max(map(abs,values))),(0,0,16383))
            p=root/'repeat.wav'; sfx.synthesize('whoosh',p)
            self.assertEqual(p.read_bytes(),(root/'whoosh.wav').read_bytes())
            with self.assertRaises(FileExistsError): sfx.synthesize('whoosh',p)

    def test_gain_and_invalid(self):
        self.assertAlmostEqual(sfx.relative_gain(-17,-22,15),10**(-.5))
        self.assertAlmostEqual(sfx.relative_gain(-17,-22,30),10**(-1.25))
        self.assertEqual(sfx.relative_gain(-10,-50,15),1)
        with self.assertRaises(ValueError): sfx.relative_gain(math.nan,-22,15)
        with tempfile.TemporaryDirectory() as tmp:
            p=Path(tmp)/'invalid.wav'
            for duration in (0,61,math.nan):
                with self.assertRaises(ValueError): sfx.synthesize('whoosh',p,seconds=duration)
            self.assertFalse(p.exists())

    def test_bounded_signed_gain(self):
        g = sfx.relative_gain
        self.assertAlmostEqual(g(-16, -18.2, 0, max_boost_db=6, as_db=True), 2.2)
        self.assertAlmostEqual(g(-16, -18, 0, max_boost_db=6), 10**.1)
        self.assertEqual(g(-16, -10, 0, max_boost_db=0, as_db=True), -6)
        self.assertEqual(g(-16, -22, 0, max_boost_db=6, as_db=True), 6)
        self.assertIsNone(g(-16, -50, 0, max_boost_db=6, as_db=True))
        self.assertIsNone(g(-16, None, 0, max_boost_db=6))
        self.assertIsNone(g(-16, -math.inf, 0, max_boost_db=6))
        with self.assertRaises(ValueError): g(-16, -18, 0, max_boost_db=-1)
        with self.assertRaises(ValueError): g(-16, math.nan, 0, max_boost_db=6)


if __name__=='__main__':
    unittest.main()
