import unittest
from sound_edit import contact_start, cue_ducks, bed_gain
from caption_qc import check_cues


class SoundEditTests(unittest.TestCase):
    def test_contact(self):
        self.assertEqual(contact_start(100, 20, 50, 200), {"verdict": "PASS", "start": 80})
        self.assertEqual(contact_start(10, 20, 50, 200)["verdict"], "FAIL")
        self.assertEqual(contact_start(190, 20, 50, 200)["verdict"], "FAIL")
        self.assertEqual(contact_start(100, None, 50, 200)["verdict"], "UNKNOWN")
        with self.assertRaises(ValueError):
            contact_start(100, 50, 50, 200)

    def test_ducks(self):
        p = {"hit": ("before", "1/5", 6, "1/10", "1/10"),
             "voice": ("under", 0, 12, "1/10", "1/10")}
        w, u = cue_ducks([("hit", 50, 60), ("voice", 40, 70), ("other", 80, 90)], 100, 100, p)
        self.assertEqual(u, (("other", 80, 90),))
        self.assertEqual(bed_gain(0, w), 1)
        self.assertAlmostEqual(bed_gain(25, w), 10 ** (-3 / 20))
        self.assertAlmostEqual(bed_gain(40, w), 10 ** (-12 / 20))
        self.assertAlmostEqual(bed_gain(75, w), 10 ** (-6 / 20))
        self.assertEqual(bed_gain(80, w), 1)
        self.assertEqual(bed_gain(40, w), bed_gain(40, tuple(reversed(w))))
        with self.assertRaises(ValueError):
            cue_ducks([("hit", 50, 60)], 101, 100, p)


class CaptionQCTests(unittest.TestCase):
    def check(self, rows, overlap="reject"):
        return check_cues(rows, duration_ms=4000, overlap=overlap,
                          max_lines=2, max_chars=10, max_cps=10)

    def test_nested_overlap(self):
        rows = [("a", 0, 3000, ["A"]), ("b", 1000, 1500, ["B"]), ("c", 2000, 2500, ["C"])]
        self.assertEqual(self.check(rows)["failures"], [("b", "overlap"), ("c", "overlap")])
        self.assertEqual(self.check(rows, "allow")["verdict"], "PASS")

    def test_boundary_and_unknown(self):
        self.assertEqual(self.check([("a", 0, 1000, ["가나다"]), ("b", 1000, 2000, ["B"])])["verdict"], "PASS")
        self.assertEqual(self.check([("a", None, None, ["A"])])["verdict"], "UNKNOWN")
        self.assertEqual(self.check([("a", None, None, [])])["verdict"], "FAIL")
        self.assertEqual(self.check([])["verdict"], "UNKNOWN")
        self.assertIn(("a", "reading_rate"), self.check([("a", 0, 100, ["한글 ABC"])])["warnings"])
        self.assertIn(("a", "extent"), self.check([("a", 0, 4001, ["A"])])["failures"])


if __name__ == "__main__":
    unittest.main()
