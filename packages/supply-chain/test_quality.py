import unittest
from quality import assess


class QualityTests(unittest.TestCase):
    def check(self, samples, **changes):
        args = dict(spec=(0, 100), control=(30, 70), center=50)
        return assess(samples, **(args | changes))

    def test_in_spec_but_out_of_control(self):
        r = self.check([50, 75, 40])
        self.assertEqual((r['spec'], r['control']), ('PASS', 'FAIL'))
        self.assertEqual(r['outside_control'], [1])

    def test_control_limits_do_not_replace_specification(self):
        r = self.check([45, 65], spec=(48, 60))
        self.assertEqual((r['spec'], r['control']), ('FAIL', 'PASS'))
        self.assertEqual(r['nonconforming'], [0, 1])

    def test_inclusive_point_limits(self):
        r = self.check([30, 70, 50], spec=(30, 70))
        self.assertEqual((r['spec'], r['control']), ('PASS', 'PASS'))

    def test_shift_inside_both_limits(self):
        data = [51, 52, 51, 53, 54, 49, 48, 47]
        self.assertEqual(self.check(data)['control'], 'PASS')
        r = self.check(data, run_length=3)
        self.assertEqual((r['spec'], r['control']), ('PASS', 'FAIL'))
        self.assertEqual(r['run_signals'], [(0, 2), (5, 7)])

    def test_center_and_missing_break_streak(self):
        r = self.check([51, 51, 50, 51, 51, None, 51, 51], run_length=3)
        self.assertEqual(r['run_signals'], [])
        self.assertEqual((r['spec'], r['control']), ('UNKNOWN', 'UNKNOWN'))
        self.assertEqual(r['missing'], [5])

    def test_known_failures_survive_missing(self):
        r = self.check([None, 101])
        self.assertEqual((r['spec'], r['control']), ('FAIL', 'FAIL'))

    def test_insufficient_sequence(self):
        self.assertEqual(self.check([])['control'], 'UNKNOWN')
        r = self.check([51, 52], run_length=3)
        self.assertEqual((r['spec'], r['control']), ('PASS', 'UNKNOWN'))

    def test_invalid_scope(self):
        for kwargs in (dict(spec=(100, 0)), dict(control=(30, 30)),
                       dict(center=30), dict(run_length=True), dict(run_length=1)):
            self.assertTrue(self.check([50], **kwargs)['invalid'])
        for bad in (True, float('nan'), '50', 1.5):
            self.assertEqual(self.check([bad])['spec'], 'UNKNOWN')
