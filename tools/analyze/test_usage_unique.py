import unittest
from usage_unique import billing_rows, summarize


class UsageUniqueTests(unittest.TestCase):
    def test_duplicates_not_billed_twice(self):
        a = ('p:a', 2, 3, 4, 5)
        result = summarize([a, list(a), ('p:b', 1, 1, 0, 0)])
        self.assertEqual(result, {'input': 3, 'output': 4, 'cache_read': 4,
                                  'cache_write': 5, 'total': 16, 'unique_replies': 2, 'duplicates': 1})

    def test_distinct_ids_with_equal_usage(self):
        self.assertEqual(summarize([('a', 1, 0, 0, 0), ('b', 1, 0, 0, 0)])['total'], 2)

    def test_conflicting_duplicate(self):
        with self.assertRaises(ValueError):
            summarize([('a', 1, 0, 0, 0), ('a', 2, 0, 0, 0)])

    def test_invalid_rows(self):
        for row in [('', 1, 0, 0, 0), ('a', None, 0, 0, 0), ('a', -1, 0, 0, 0),
                    ('a', True, 0, 0, 0), ('a', 1, 0, 0)]:
            with self.subTest(row=row), self.assertRaises(ValueError):
                summarize([row])
        with self.assertRaises(ValueError):
            summarize([])

    def test_zero_valid(self):
        self.assertEqual(summarize([('a', 0, 0, 0, 0)])['total'], 0)


class BillingRowsTests(unittest.TestCase):
    def test_exact_repeat_and_distinct_requests(self):
        a = ('p:a', 'attempt-1', 'rate-v1', [6, 0, 0, 0, 1, 0])
        b = ('p:b', 'attempt-1', 'rate-v1', [6, 0, 0, 0, 1, 0])
        self.assertEqual(billing_rows([a, list(a), b]), {
            'p:a': ('attempt-1', 'rate-v1', (6, 0, 0, 0, 1, 0)),
            'p:b': ('attempt-1', 'rate-v1', (6, 0, 0, 0, 1, 0))})

    def test_conflicting_attribution_or_rate(self):
        a = ('p:a', 'attempt-1', 'rate-v1', [1]*6)
        for b in (('p:a', 'attempt-2', 'rate-v1', [1]*6),
                  ('p:a', 'attempt-1', 'rate-v2', [1]*6)):
            with self.subTest(b=b), self.assertRaises(ValueError):
                billing_rows([a, b])

    def test_same_merged_total_different_cache_write_split(self):
        with self.assertRaises(ValueError):
            billing_rows([('a', 'run', 'rate', [0, 3, 0, 0, 0, 0]),
                          ('a', 'run', 'rate', [0, 0, 3, 0, 0, 0])])

    def test_missing_usage_is_not_zero_or_final_observation(self):
        a = ('a', 'run', 'rate', None)
        self.assertEqual(billing_rows([a, a]), {'a': ('run', 'rate', None)})
        with self.assertRaises(ValueError):
            billing_rows([a, ('a', 'run', 'rate', [0]*6)])

    def test_invalid_rows(self):
        for row in (('', 'run', 'rate', [0]*6), ('a', '', 'rate', None),
                    ('a', 'run', '', None), ('a', 'run', 'rate', [0]*5),
                    ('a', 'run', 'rate', [0]*5+[True])):
            with self.subTest(row=row), self.assertRaises(ValueError):
                billing_rows([row])
        with self.assertRaises(ValueError):
            billing_rows([])

    def test_composed_pricing_and_failed_attempt_accounting(self):
        from usage_charge import estimate
        from run_cost import summarize as run_cost
        a = ('p:a', 'pass', 'rate', [6, 0, 0, 0, 1, 0])
        b = ('p:b', 'pass', 'rate', [6, 0, 0, 0, 1, 0])
        c = ('p:c', 'fail', 'rate', [2, 0, 0, 0, 1, 0])
        tariff = {'base': [1]*5, 'long': [2]*5, 'threshold': 10}
        totals = {'pass': 0, 'fail': 0}
        for attempt, rate, usage in billing_rows([a, a, b, c]).values():
            self.assertEqual(rate, 'rate')
            totals[attempt] += estimate(usage, **tariff)['charge_ticks']
        self.assertEqual(totals, {'pass': 14, 'fail': 3})
        self.assertEqual(run_cost({'pass': (totals['pass'], 'PASS'),
                                   'fail': (totals['fail'], 'FAIL')})['cost_per_pass'], 17)
