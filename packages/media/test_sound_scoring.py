import math
import subprocess
import tempfile
from pathlib import Path
import unittest
from fractions import Fraction

from sound_scoring import (Meter, read_meter, delivery_verdict,
                           recovery_filter, extract_cues)


class SoundScoringTests(unittest.TestCase):
    def test_meter(self):
        s = "I: -99 LUFS\nSummary:\n Integrated loudness:\n I: -18.2 LUFS\n True peak:\n Peak: -3.1 dBFS"
        self.assertEqual(read_meter(s), Meter(-18.2, -3.1))
        self.assertIsNone(read_meter(s.split("True peak")[0]))

    def test_delivery(self):
        p = dict(target=-14, tolerance=1, ceiling=-1, expected_samples=48000)
        self.assertEqual(delivery_verdict(Meter(-15, -1), actual_samples=48000, **p)["verdict"], "PASS")
        self.assertEqual(delivery_verdict(Meter(-14, -.9), actual_samples=None, **p)["verdict"], "FAIL")
        self.assertEqual(delivery_verdict(None, actual_samples=48000, **p)["verdict"], "UNKNOWN")
        self.assertEqual(delivery_verdict(Meter(-14, -2), actual_samples=47999, **p)["verdict"], "FAIL")
        self.assertEqual(delivery_verdict(Meter(-math.inf, -math.inf), actual_samples=48000, **p)["verdict"], "FAIL")

    def test_recovery(self):
        p = dict(target=-14, ceiling=-1.5, max_boost_db=6)
        self.assertEqual(recovery_filter(Meter(-14.1, -2), **p), "anull")
        self.assertIn("aresample=192000", recovery_filter(Meter(-16, -3), **p))
        self.assertIn("latency=true", recovery_filter(Meter(-14, -1), **p))
        self.assertIsNone(recovery_filter(Meter(-30, -3), **p))

    def test_cues(self):
        row = '<div id="a" data-sfx-intent="riser" data-sfx-start="1/3" data-sfx-dur="1/6"></div>'
        result = extract_cues("<!--" + row + "-->" + row, 2)
        self.assertEqual(result["verdict"], "PASS")
        self.assertEqual(result["cues"][0].end, Fraction(1, 2))
        self.assertEqual(len(result["cues"]), 1)
        self.assertEqual(extract_cues(row + row, 2)["verdict"], "FAIL")
        self.assertEqual(extract_cues(row.replace(' data-sfx-dur="1/6"', ""), 2)["verdict"], "FAIL")
        self.assertEqual(extract_cues(row, "1/4")["verdict"], "FAIL")
        self.assertEqual(extract_cues("<script>" + row + "</script>", 2)["cues"], ())

        self.assertEqual(extract_cues("<template><template></template>" + row + "</template>", 2)["cues"], ())

    def test_actual_ffmpeg_recovery(self):
        def ff(*args):
            return subprocess.run(["ffmpeg", "-nostdin", "-hide_banner", "-y", *args],
                                  capture_output=True, check=True)

        def meter(path):
            return read_meter(ff("-i", path, "-af", "ebur128=peak=true", "-f", "null", "-").stderr.decode())

        def count(path):
            return len(ff("-i", path, "-map", "0:a:0", "-f", "s16le", "-").stdout) // 2

        with tempfile.TemporaryDirectory() as tmp:
            src, out, silent = (str(Path(tmp) / n) for n in ("in.wav", "out.wav", "silent.wav"))
            ff("-f", "lavfi", "-i", "sine=frequency=440:sample_rate=48000:duration=2",
               "-af", "volume=7dB", "-c:a", "pcm_f32le", src)
            before = meter(src)
            self.assertIsNotNone(before)
            correction = recovery_filter(before, target=-14, ceiling=-1.5, max_boost_db=12)
            self.assertNotIn(correction, (None, "anull"))
            ff("-i", src, "-af", correction, "-c:a", "pcm_f32le", out)
            after = meter(out)
            self.assertEqual(count(src), 96000)
            self.assertEqual(delivery_verdict(after, target=-14, tolerance=1, ceiling=-1,
                                             actual_samples=count(out), expected_samples=96000)["verdict"], "PASS")
            ff("-f", "lavfi", "-i", "anullsrc=r=48000:cl=mono:d=2", silent)
            self.assertIsNone(recovery_filter(meter(silent), target=-14, ceiling=-1.5, max_boost_db=12))
            print("FFmpeg actual recovery:", before, "->", after, "samples", count(out))


if __name__ == "__main__":
    unittest.main()
