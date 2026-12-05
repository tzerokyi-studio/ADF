import unittest
from fractions import Fraction
from defect_yield import summarize


class DefectYieldTests(unittest.TestCase):
    def test_denominators_differ(self):
        r = summarize({'a': 'KILLED', 'b': 'SURVIVED', 'c': 'NO_TEST', 'd': 'INVALID_TEST'})
        self.assertEqual(r['valid_test_rate'], Fraction(1, 2))
        self.assertEqual(r['overall_detection'], Fraction(1, 4))
        self.assertEqual(r['conditional_detection'], Fraction(1, 2))

    def test_perfect_test_can_have_poor_overall_yield(self):
        r = summarize({'a': 'KILLED', **{str(i): 'NO_TEST' for i in range(9)}})
        self.assertEqual(r['overall_detection'], Fraction(1, 10))
        self.assertEqual(r['conditional_detection'], 1)

    def test_no_valid_tests(self):
        r = summarize({'a': 'NO_TEST', 'b': 'INVALID_TEST'})
        self.assertEqual(r['overall_detection'], 0)
        self.assertIsNone(r['conditional_detection'])

    def test_unknown_not_a_miss(self):
        r = summarize({'a': 'KILLED', 'b': 'UNKNOWN'})
        self.assertEqual(r['counts']['KILLED'], 1)
        for key in ('valid_test_rate', 'overall_detection', 'conditional_detection'):
            self.assertIsNone(r[key])

    def test_valid_but_no_detection(self):
        r = summarize({'a': 'SURVIVED'})
        self.assertEqual(r['valid_test_rate'], 1)
        self.assertEqual(r['conditional_detection'], 0)

    def test_invalid(self):
        for obj in ({}, {'': 'KILLED'}, {'a': 'PASS'}, {'a': None}, {'a': []}):
            with self.subTest(obj=obj), self.assertRaises(ValueError):
                summarize(obj)

    def test_actual_checker_sensitivity_fixture(self):
        import io

        def run(check, fn):
            case = unittest.FunctionTestCase(lambda: check(fn))
            return unittest.TextTestRunner(stream=io.StringIO()).run(unittest.TestSuite([case]))

        baseline = lambda n: n >= 1
        mutant = lambda n: n > 1
        checks = {'boundary': lambda fn: self.assertTrue(fn(1)),
                  'happy': lambda fn: self.assertTrue(fn(2)),
                  'broken': lambda fn: self.assertTrue(fn(0))}
        states = {'missing': 'NO_TEST'}
        for name, check in checks.items():
            original = run(check, baseline)
            if not original.wasSuccessful():
                states[name] = 'INVALID_TEST'
                continue
            changed = run(check, mutant)
            self.assertFalse(changed.errors)
            self.assertTrue(run(check, baseline).wasSuccessful())
            states[name] = 'KILLED' if changed.failures else 'SURVIVED'
        self.assertEqual(states, {'missing': 'NO_TEST', 'boundary': 'KILLED',
                                  'happy': 'SURVIVED', 'broken': 'INVALID_TEST'})
        r = summarize(states)
        self.assertEqual(r['overall_detection'], Fraction(1, 4))
        self.assertEqual(r['conditional_detection'], Fraction(1, 2))
