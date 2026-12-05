import unittest
from fractions import Fraction
from run_cost import summarize, exclusive_cost_bounds


class RunCostTests(unittest.TestCase):
    def test_failure_cost_is_not_free(self):
        result = summarize({'a': (8, 'PASS'), 'b': (2, 'FAIL')})
        self.assertEqual(result['cost_per_pass'], 10)
        self.assertEqual(result['observed_cost'], 10)

    def test_exact_fraction(self):
        result = summarize({'a': (1, 'PASS'), 'b': (2, 'PASS')})
        self.assertEqual(result['cost_per_pass'], Fraction(3, 2))

    def test_no_success(self):
        self.assertIsNone(summarize({'a': (2, 'FAIL')})['cost_per_pass'])

    def test_missing_cost_or_verdict(self):
        for row in [(None, 'FAIL'), (4, 'UNKNOWN')]:
            result = summarize({'a': (2, 'PASS'), 'b': row})
            self.assertIsNone(result['cost_per_pass'])

    def test_zero_cost_valid(self):
        self.assertEqual(summarize({'a': (0, 'PASS')})['cost_per_pass'], 0)

    def test_invalid(self):
        for attempts in ({}, {'': (1, 'PASS')}, {'a': (-1, 'PASS')},
                         {'a': (True, 'PASS')}, {'a': (1, 'OK')}, {'a': [1]}):
            with self.subTest(attempts=attempts), self.assertRaises(ValueError):
                summarize(attempts)

    def test_unknown_attempt_keeps_denominator(self):
        attempts = {str(i): (1, 'PASS') for i in range(19)}
        attempts['missing'] = (None, 'UNKNOWN')
        r = summarize(attempts)
        self.assertEqual(r['success_rate_bounds'], (Fraction(19, 20), Fraction(1)))
        self.assertIsNone(r['cost_per_pass'])

    def test_success_bounds_independent_of_missing_cost(self):
        self.assertEqual(summarize({'a': (None, 'PASS'), 'b': (None, 'FAIL')})['success_rate_bounds'],
                         (Fraction(1, 2), Fraction(1, 2)))

    def test_bounds_exhaustive_against_completed_cohorts(self):
        from itertools import product
        for states in product(('PASS', 'FAIL', 'UNKNOWN'), repeat=5):
            r = summarize({str(i): (None, v) for i, v in enumerate(states)})
            possible = [Fraction(sum(v == 'PASS' for v in resolved), 5)
                        for resolved in product(*(('PASS', 'FAIL') if v == 'UNKNOWN' else (v,)
                                                 for v in states))]
            self.assertEqual(r['success_rate_bounds'], (min(possible), max(possible)))


    def test_inclusive_cost_exclusive_bounds(self):
        self.assertEqual(exclusive_cost_bounds(100, {'child': 70}, complete=True),
                         {'lower': 30, 'upper': 30, 'exact': True})
        for children, complete in (({'child': 70}, False), ({'child': 70, 'other': None}, True)):
            self.assertEqual(exclusive_cost_bounds(100, children, complete=complete),
                             {'lower': 0, 'upper': 30, 'exact': False})
        self.assertEqual(exclusive_cost_bounds(100, {'child': 100}, complete=False),
                         {'lower': 0, 'upper': 0, 'exact': True})
        self.assertEqual(exclusive_cost_bounds(None, {'child': 70}, complete=True),
                         {'lower': None, 'upper': None, 'exact': False})

    def test_inclusive_cost_invalid_observations(self):
        for total, children, complete in ((10, {'child': 11}, True),
                                           (True, {}, True), (10, {'child': -1}, True),
                                           (10, {'': 1}, True), (10, {}, None)):
            with self.subTest(total=total, children=children), self.assertRaises(ValueError):
                exclusive_cost_bounds(total, children, complete=complete)

    def test_inclusive_cost_bounds_exhaustive(self):
        for parent in range(8):
            for known in range(parent + 1):
                bounds = exclusive_cost_bounds(parent, {'known': known}, complete=False)
                possible = [parent - known - hidden for hidden in range(parent - known + 1)]
                self.assertEqual((bounds['lower'], bounds['upper']), (min(possible), max(possible)))
