from fractions import Fraction as F
from itertools import product
import unittest
from time_weighted_window import assess


class TimeWeightedTests(unittest.TestCase):
    def test_duration_not_sample_count(self):
        self.assertEqual(assess([(0, 9, 0), (9, 10, 10)], window=(0, 10),
                                value_bounds=(0, 10))['bounds'], (F(1), F(1)))

    def test_gap_and_signed_values(self):
        r = assess([(0, 2, -2)], window=(0, 4), value_bounds=(-4, 6))
        self.assertEqual((r['bounds'], r['missing_ticks']), ((F(-3), F(2)), 2))

    def test_clipping_order_and_touching(self):
        r = assess([(2, 8, 3), (-4, 2, 1), (5, 6, 0)], window=(0, 4), value_bounds=(0, 3))
        self.assertEqual((r['state'], r['bounds']), ('EXACT', (F(2), F(2))))

    def test_empty_and_fixed_bounds(self):
        self.assertEqual(assess([], window=(0, 5), value_bounds=(-3, 8))['bounds'], (F(-3), F(8)))
        self.assertEqual(assess([], window=(0, 5), value_bounds=(2, 2))['state'], 'EXACT')

    def test_invalid_overlap_and_values(self):
        for rows in ([(0, 3, 0), (2, 4, 0)], [(0, 2, 1), (0, 2, 1)],
                     [(0, 0, 1)], [(0, 1, 5)], [(0, 1, True)]):
            self.assertEqual(assess(rows, window=(0, 4), value_bounds=(0, 3))['state'], 'UNKNOWN')
        self.assertEqual(assess([], window=(1, 1), value_bounds=(0, 1))['state'], 'UNKNOWN')

    def test_large_exact(self):
        n = 2**100
        r = assess([(n, n+1, -n), (n+1, n+3, n)], window=(n, n+3), value_bounds=(-n, n))
        self.assertEqual(r['bounds'], (F(n, 3), F(n, 3)))

    def test_exhaustive_completion_oracle(self):
        for partial in product((None, -1, 0, 1), repeat=4):
            rows = [(i, i+1, v) for i, v in enumerate(partial) if v is not None]
            complete = [F(sum(values), 4) for values in product((-1, 0, 1), repeat=4)
                        if all(p is None or p == v for p, v in zip(partial, values))]
            r = assess(rows, window=(0, 4), value_bounds=(-1, 1))
            self.assertEqual(r['bounds'], (min(complete), max(complete)))
            self.assertEqual(r['missing_ticks'], partial.count(None))


if __name__ == '__main__':
    unittest.main()
