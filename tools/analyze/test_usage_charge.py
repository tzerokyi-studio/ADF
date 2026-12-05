import unittest
from usage_charge import estimate


class UsageChargeTests(unittest.TestCase):
    def test_distinct_buckets_and_tool(self):
        self.assertEqual(estimate([1, 2, 3, 4, 5, 6], base=[2, 3, 4, 1, 5], tool_rate=7),
                         {'charge_ticks': 91, 'prompt_tokens': 10, 'tier': 'base'})

    def test_whole_request_tier_boundary(self):
        tariff = {'base': [1]*5, 'long': [2]*5, 'threshold': 10}
        self.assertEqual(estimate([4, 2, 2, 2, 100, 0], **tariff)['charge_ticks'], 110)
        self.assertEqual(estimate([4, 2, 2, 3, 100, 0], **tariff)['charge_ticks'], 222)

    def test_aggregate_before_pricing_is_wrong(self):
        tariff = {'base': [1]*5, 'long': [2]*5, 'threshold': 10}
        a, b = [6, 0, 0, 0, 1, 0], [6, 0, 0, 0, 1, 0]
        separate = sum(estimate(x, **tariff)['charge_ticks'] for x in (a, b))
        merged = estimate([x+y for x, y in zip(a, b)], **tariff)['charge_ticks']
        self.assertEqual((separate, merged), (14, 28))

    def test_unknown_and_zero(self):
        self.assertIsNone(estimate(None, base=[1]*5))
        self.assertEqual(estimate([0]*6, base=[0]*5)['charge_ticks'], 0)

    def test_invalid_usage(self):
        for usage in ([1]*5, [1]*5+[None], [1]*5+[True], [1]*5+[-1]):
            with self.subTest(usage=usage), self.assertRaises(ValueError):
                estimate(usage, base=[1]*5)

    def test_invalid_tariff(self):
        for tariff in ({'base': [1]*4}, {'base': [True]*5}, {'base': [1]*5, 'long': [2]*5},
                       {'base': [1]*5, 'threshold': 10}, {'base': [1]*5, 'tool_rate': -1},
                       {'base': [1]*5, 'long': [2]*5, 'threshold': True}):
            with self.subTest(tariff=tariff), self.assertRaises(ValueError):
                estimate([1]*6, **tariff)

    def test_estimated_cost_per_success_preserves_failed_spend(self):
        from run_cost import summarize
        base = [1]*5
        passed = estimate([5, 0, 0, 0, 1, 0], base=base)['charge_ticks']
        failed = estimate([3, 0, 0, 0, 1, 0], base=base)['charge_ticks']
        self.assertEqual(summarize({'a': (passed, 'PASS'), 'b': (failed, 'FAIL')})['cost_per_pass'], 10)
        self.assertIsNone(summarize({'a': (passed, 'PASS'), 'b': (None, 'FAIL')})['cost_per_pass'])

    def test_integer_precision(self):
        n = 10**20
        self.assertEqual(estimate([n, 0, 0, 0, 1, 0], base=[3, 0, 0, 0, 1])['charge_ticks'], 3*n+1)


if __name__ == '__main__':
    unittest.main()
