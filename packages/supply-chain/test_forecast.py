import unittest
from forecast import replenishment_trial


class ForecastTests(unittest.TestCase):
    def trial(self, demand, **changes):
        args = dict(window=4, validation_end=8, lead=1, review=1,
                    z=1, sd=5, on_hand=10, on_order=5, outstanding=2, pack=6)
        return replenishment_trial(demand, **(args | changes))

    def test_composition_against_direct_oracle(self):
        r = self.trial([0, 20] * 6)
        self.assertEqual(r['selected'], 'mean')
        self.assertEqual(r['validation']['last'], dict(absolute_error=40,
            signed_error=40, wape=1, periods=2))
        self.assertEqual(r['holdout']['mean']['wape'], 0)
        self.assertEqual(r['holdout']['last']['wape'], 1)
        self.assertEqual(r['candidate']['forecast'], 20)
        self.assertAlmostEqual(r['candidate']['target'], 20 + 5 * 2**.5)
        self.assertEqual(r['candidate']['quantity'], 18)

    def test_holdout_does_not_reselect_or_issue_regressing_proposal(self):
        r = self.trial([0, 20] * 4 + [20] * 4)
        self.assertEqual(r['selected'], 'mean')
        self.assertEqual(r['holdout']['last']['absolute_error'], 0)
        self.assertGreater(r['holdout']['mean']['absolute_error'], 0)
        self.assertIsNone(r['candidate'])
        self.assertEqual(r['reason'], 'holdout_regression')

    def test_stable_tie_retains_baseline(self):
        r = self.trial([10] * 12)
        self.assertEqual(r['selected'], 'last')
        self.assertEqual(r['candidate']['quantity'], 18)

    def test_zero_denominator_is_unknown(self):
        for demand in ([0] * 12, [0, 20] * 4 + [0] * 4):
            r = self.trial(demand)
            self.assertEqual(r['reason'], 'undefined_wape')
            self.assertIsNone(r['candidate'])

    def test_bad_observation_and_incomplete_period(self):
        for bad in (None, -1, float('nan'), True):
            with self.assertRaises(ValueError):
                self.trial([0, 20] * 5 + [bad, 20])
        for kwargs in (dict(validation_end=7), dict(window=0),
                       dict(lead=0, review=0), dict(pack=0)):
            with self.assertRaises(ValueError):
                self.trial([0, 20] * 6, **kwargs)
        with self.assertRaises(ValueError):
            self.trial([0, 20] * 6 + [0])

    def test_future_change_does_not_change_validation(self):
        a = self.trial([0, 20] * 6)
        b = self.trial([0, 20] * 4 + [100] * 4)
        self.assertEqual(a['validation'], b['validation'])
        self.assertEqual(a['selected'], b['selected'])
