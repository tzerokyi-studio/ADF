import unittest
from fractions import Fraction
from paired_sign import summarize


class PairedSignTests(unittest.TestCase):
    def test_six_wins(self):
        self.assertEqual(summarize({str(i): 'WIN' for i in range(6)})['p_two_sided'], Fraction(1, 32))

    def test_balanced(self):
        self.assertEqual(summarize({'a': 'WIN', 'b': 'LOSS'})['p_two_sided'], 1)

    def test_ties_are_not_wins(self):
        self.assertEqual(summarize({'a': 'WIN', 'b': 'TIE'})['p_two_sided'], 1)
        self.assertIsNone(summarize({'a': 'TIE'})['p_two_sided'])

    def test_unknown_blocks_inference(self):
        r = summarize({'a': 'WIN', 'b': 'UNKNOWN'})
        self.assertEqual(r['unknown'], 1)
        self.assertIsNone(r['p_two_sided'])

    def test_swapping_arms_preserves_p(self):
        a = {str(i): 'WIN' if i < 7 else 'LOSS' for i in range(9)}
        b = {k: 'LOSS' if v == 'WIN' else 'WIN' for k, v in a.items()}
        self.assertEqual(summarize(a)['p_two_sided'], Fraction(23, 128))
        self.assertEqual(summarize(a)['p_two_sided'], summarize(b)['p_two_sided'])

    def test_exact_reference_grid(self):
        from math import comb
        for n in range(1, 41):
            for w in range(n + 1):
                outcomes = {str(i): 'WIN' if i < w else 'LOSS' for i in range(n)}
                expected = min(Fraction(1), Fraction(2 * sum(comb(n, i) for i in range(min(w, n-w)+1)), 2**n))
                self.assertEqual(summarize(outcomes)['p_two_sided'], expected)

    def test_large_balanced_cohort(self):
        outcomes = {str(i): 'WIN' if i < 5000 else 'LOSS' for i in range(10000)}
        self.assertEqual(summarize(outcomes)['p_two_sided'], 1)

    def test_invalid(self):
        for value in ({}, {'': 'WIN'}, {'a': None}, {'a': 'PASS'}, {'a': []},
                      {str(i): 'WIN' for i in range(10001)}):
            with self.subTest(size=len(value)), self.assertRaises(ValueError):
                summarize(value)
