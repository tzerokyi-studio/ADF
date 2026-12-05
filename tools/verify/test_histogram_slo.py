import unittest
from itertools import product
from histogram_slo import assess


class HistogramTests(unittest.TestCase):
    def test_weighted_not_average(self):
        self.assertEqual(assess([([10], [100], 100), ([10], [0], 1)],
                                threshold=10, required_bp=9500),
                         {'verdict': 'PASS', 'total': 101, 'min_good': 100, 'max_good': 100})

    def test_uncertain_bucket(self):
        self.assertEqual(assess([([10, 20], [90, 100], 100)], threshold=15,
                                required_bp=9500)['verdict'], 'UNKNOWN')

    def test_different_bounds(self):
        r = assess([([10, 20], [8, 10], 10), ([5, 15], [2, 4], 5)],
                   threshold=10, required_bp=8000)
        self.assertEqual((r['min_good'], r['max_good'], r['verdict']), (10, 12, 'UNKNOWN'))

    def test_exact_boundary(self):
        self.assertEqual(assess([([10], [95], 100)], threshold=10, required_bp=9500)['verdict'], 'PASS')
        self.assertEqual(assess([([10], [94], 100)], threshold=10, required_bp=9500)['verdict'], 'FAIL')

    def test_unbounded_tail(self):
        r = assess([([10], [90], 100)], threshold=11, required_bp=9500)
        self.assertEqual((r['min_good'], r['max_good'], r['verdict']), (90, 100, 'UNKNOWN'))

    def test_empty_and_invalid(self):
        for rows in ([], [([], [], 0)], [([10, 5], [1, 2], 3)],
                     [([5, 10], [2, 1], 3)], [([5], [4], 3)],
                     [([5], [True], 3)], [([5], [], 3)]):
            self.assertIsNone(assess(rows, threshold=7, required_bp=9500)['total'])

    def test_large_exact(self):
        n = 2**70
        self.assertEqual(assess([([10], [n-1], n)], threshold=10, required_bp=10000)['verdict'], 'FAIL')

    def test_independent_exhaustive_oracle(self):
        for raw in product(range(5), repeat=3):
            counts = [sum(v <= b for v in raw) for b in (1, 3)]
            r = assess([([1, 3], counts, 3)], threshold=2, required_bp=6667)
            compatible = [sum(v <= 2 for v in other) for other in product(range(5), repeat=3)
                          if [sum(v <= b for v in other) for b in (1, 3)] == counts]
            self.assertEqual((r['min_good'], r['max_good']), (min(compatible), max(compatible)))
            wanted = 'PASS' if min(compatible) == 3 else 'FAIL' if max(compatible) < 3 else 'UNKNOWN'
            self.assertEqual(r['verdict'], wanted)
