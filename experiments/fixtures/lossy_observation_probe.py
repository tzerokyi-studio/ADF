"""Synthetic check: clipping can erase the evidence of a pre-clip violation."""
import unittest


def clip(value):
    return min(1.0, max(0.0, value))


def within_range(values):
    return all(0.0 <= value <= 1.0 for value in values)


class LossyObservationTests(unittest.TestCase):
    def test_pre_clip_violation_is_not_visible_in_output(self):
        good = (0.0, 0.5, 1.0)
        bad = (-0.2, 0.5, 1.3)
        self.assertTrue(within_range(good))
        self.assertFalse(within_range(bad))
        self.assertEqual(tuple(map(clip, good)), tuple(map(clip, bad)))
        self.assertTrue(within_range(tuple(map(clip, bad))))


if __name__ == '__main__':
    unittest.main()
