import unittest
from fractions import Fraction
from token_units import MAX, rescale_units


class TokenUnitsTests(unittest.TestCase):
    def test_same_raw_different_precision(self):
        self.assertEqual(rescale_units(1_000_000, 6, 18), (10**18, 0))
        self.assertEqual(rescale_units(1_000_000, 18, 18), (1_000_000, 0))

    def test_downscale_preserves_remainder(self):
        self.assertEqual(rescale_units(123, 20, 18), (1, 23))
        self.assertEqual(rescale_units(99, 20, 18), (0, 99))
        for raw in (0, 1, 123, MAX):
            for d in (18, 20, 255):
                q, r = rescale_units(raw, d, 18)
                self.assertEqual(Fraction(raw, 10**d),
                                 Fraction(q, 10**18) + Fraction(r, 10**d))

    def test_uint256_limits(self):
        self.assertEqual(rescale_units(MAX, 18, 18), (MAX, 0))
        self.assertEqual(rescale_units(0, 0, 255), (0, 0))
        with self.assertRaises(OverflowError):
            rescale_units(MAX, 6, 18)

    def test_unknown_and_invalid_metadata(self):
        for args in [(1, None, 18), (1, 256, 18), (1, -1, 18),
                     (True, 6, 18), (1, 6, True), (-1, 6, 18),
                     (MAX+1, 6, 18), (1.0, 6, 18)]:
            with self.subTest(args=args), self.assertRaises(ValueError):
                rescale_units(*args)


if __name__ == '__main__':
    unittest.main()
