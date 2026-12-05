import math
import unittest

from task_ratio import summarize


class TaskRatioTests(unittest.TestCase):
    def test_equal_task_weight_not_pooled_totals(self):
        result = summarize({'small': ([1], [2]), 'large': ([1000], [500])}, 1)
        self.assertAlmostEqual(result['share'], 1.0)
        self.assertNotAlmostEqual(result['share'], 502 / 1001)

    def test_median_then_ratio(self):
        result = summarize({'a': ([1, 10, 100], [2, 4, 300]),
                            'b': ([10, 10, 10], [9, 10, 11])}, 3)
        self.assertEqual(result['tasks']['a'], {'baseline': 10, 'candidate': 4, 'share': .4})
        self.assertAlmostEqual(result['share'], math.sqrt(.4))

    def test_unit_scaling_per_task(self):
        original = summarize({'a': ([2], [1]), 'b': ([1], [4])}, 1)
        scaled = summarize({'a': ([2000], [1000]), 'b': ([1], [4])}, 1)
        self.assertAlmostEqual(original['share'], scaled['share'])

    def test_invalid_or_incomplete_corpus(self):
        for tasks, repeats in [({}, 1), ({'a': ([1], [])}, 1),
                               ({'a': ([1], [2]), 'b': ([1], [])}, 1),
                               ({'a': ([1], [2])}, True), ({'': ([1], [2])}, 1)]:
            with self.subTest(tasks=tasks, repeats=repeats), self.assertRaises(ValueError):
                summarize(tasks, repeats)

    def test_reject_nonpositive_nonfinite_and_boolean(self):
        for bad in (0, -1, float('nan'), float('inf'), True, None, '3', 10**1000):
            for arms in (([bad], [1]), ([1], [bad])):
                with self.subTest(bad=str(bad)[:30]), self.assertRaises(ValueError):
                    summarize({'a': arms}, 1)

    def test_finite_even_median_near_float_limit(self):
        import sys
        big = sys.float_info.max
        r = summarize({'a': ([big, big], [big / 2, big / 2])}, 2)
        self.assertEqual(r['tasks']['a']['baseline'], big)
        self.assertEqual(r['share'], .5)

    def test_ratio_overflow_and_underflow(self):
        for pair in (([1e-300], [1e300]), ([1e300], [1e-300])):
            with self.assertRaises(ValueError):
                summarize({'a': pair}, 1)


if __name__ == '__main__':
    unittest.main()
