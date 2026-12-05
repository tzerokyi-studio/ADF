import unittest
from task_ratio_interval import interval


class RatioIntervalTests(unittest.TestCase):
    def test_constant_ratios(self):
        r = interval({'a': .5, 'b': .5}, draws=1000, seed=3)
        self.assertEqual((r['share'], r['lower'], r['upper']), (.5, .5, .5))

    def test_two_task_distribution(self):
        r = interval({'a': .25, 'b': 4}, draws=1000, seed=3)
        self.assertAlmostEqual(r['share'], 1)
        self.assertAlmostEqual(r['lower'], .25)
        self.assertAlmostEqual(r['upper'], 4)

    def test_seed_and_order(self):
        a = {'a': .5, 'b': 2, 'c': .8}
        self.assertEqual(interval(a, draws=1000, seed=7),
                         interval(dict(reversed(list(a.items()))), draws=1000, seed=7))

    def test_invalid_ratio(self):
        for bad in (0, -1, True, float('nan'), float('inf'), 10**1000, None):
            with self.subTest(kind=type(bad)), self.assertRaises(ValueError):
                interval({'a': 1, 'b': bad}, draws=100, seed=0)

    def test_invalid_parameters(self):
        for shares, draws, seed, confidence in [({'a': 1}, 100, 0, .95),
                                                ({'': 1, 'b': 2}, 100, 0, .95),
                                                ({'a': 1, 'b': 2}, 99, 0, .95),
                                                ({'a': 1, 'b': 2}, 100, True, .95),
                                                ({'a': 1, 'b': 2}, 100, 0, 1)]:
            with self.subTest(draws=draws, seed=seed), self.assertRaises(ValueError):
                interval(shares, draws=draws, seed=seed, confidence=confidence)

    def test_budget(self):
        with self.assertRaises(ValueError):
            interval({str(i): 1 for i in range(101)}, draws=100000, seed=0)
