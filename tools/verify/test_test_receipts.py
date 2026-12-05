import io
import itertools
import unittest
from test_receipts import assess


class ReceiptTests(unittest.TestCase):
    def test_equal_counts_wrong_identity(self):
        result = assess(['a', 'b'], [('a', 'pass'), ('c', 'pass')], complete=True)
        self.assertEqual(result['status'], 'FAIL')
        self.assertEqual(result['missing'], ['b'])
        self.assertEqual(result['unexpected'], ['c'])

    def test_unknown_or_failed(self):
        self.assertEqual(assess(['a'], [('a', 'skip')], complete=True)['status'], 'UNKNOWN')
        self.assertEqual(assess(['a'], [('a', 'expected_failure')], complete=True)['status'], 'UNKNOWN')
        self.assertEqual(assess(['a', 'b'], [('a', 'fail')], complete=False)['status'], 'FAIL')
        self.assertEqual(assess(['a'], [('a', 'pass')], complete=False)['status'], 'UNKNOWN')

    def test_invalid(self):
        for required, observed in [([], []), (['a', 'a'], []), (['a'], [('a', 'pass'), ('a', 'pass')]), (['a'], [('a', 'maybe')])]:
            self.assertEqual(assess(required, observed, complete=True)['status'], 'UNKNOWN')

    def test_finite_oracle(self):
        for complete, a, b in itertools.product((False, True), (None, 'pass', 'fail', 'error', 'skip', 'expected_failure'), (None, 'pass', 'fail', 'error', 'skip', 'expected_failure')):
            rows = [(i, v) for i, v in zip(('a', 'b'), (a, b)) if v is not None]
            want = 'FAIL' if {a, b} & {'fail', 'error'} or (complete and None in (a, b)) else 'PASS' if complete and a == b == 'pass' else 'UNKNOWN'
            self.assertEqual(assess(['a', 'b'], rows, complete=complete)['status'], want)

    def test_actual_runner_green_with_skipped_case(self):
        class Cases(unittest.TestCase):
            def test_one(self):
                pass

            @unittest.skip('fixture')
            def test_two(self):
                pass

        class Record(unittest.TextTestResult):
            def addSuccess(self, test):
                super().addSuccess(test)
                self.rows.append((test.id(), 'pass'))

            def addSkip(self, test, reason):
                super().addSkip(test, reason)
                self.rows.append((test.id(), 'skip'))

        suite = unittest.defaultTestLoader.loadTestsFromTestCase(Cases)
        ids = [case.id() for case in suite]
        class Runner(unittest.TextTestRunner):
            def _makeResult(self):
                result = super()._makeResult()
                result.rows = []
                return result
        result = Runner(stream=io.StringIO(), resultclass=Record).run(suite)
        self.assertTrue(result.wasSuccessful())
        self.assertEqual(result.testsRun, 2)
        self.assertEqual(assess(ids, result.rows, complete=True)['status'], 'UNKNOWN')


if __name__ == '__main__':
    unittest.main()
