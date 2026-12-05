import unittest
from effect_receipts import assess


class ReceiptTests(unittest.TestCase):
    def check(self, rows, complete=True):
        return assess({'a': 'p', 'b': 'q'}, rows, complete=complete)

    def test_repeated_observation_not_duplicate_effect(self):
        r = self.check([('a', 'x', 'p'), ('a', 'x', 'p'), ('b', 'y', 'q')])
        self.assertEqual(r['verdict'], 'PASS')

    def test_distinct_effects_fail(self):
        r = self.check([('a', 'x', 'p'), ('a', 'z', 'p'), ('b', 'y', 'q')])
        self.assertIn(('a', 'multiple_committed_effects'), r['issues'])

    def test_wrong_payload(self):
        self.assertIn(('a', 'payload_mismatch'), self.check([('a', 'x', 'q')])['issues'])

    def test_conflicting_identity(self):
        self.assertIn(('x', 'conflicting_effect_identity'), self.check([('a', 'x', 'p'), ('b', 'x', 'q')])['issues'])

    def test_missing_depends_on_coverage(self):
        self.assertEqual(self.check([('a', 'x', 'p')])['verdict'], 'FAIL')
        self.assertEqual(self.check([('a', 'x', 'p')], False)['verdict'], 'UNKNOWN')

    def test_positive_rows_without_complete_coverage(self):
        self.assertEqual(self.check([('a', 'x', 'p'), ('b', 'y', 'q')], False)['verdict'], 'UNKNOWN')

    def test_unexpected_even_with_missing(self):
        self.assertEqual(self.check([('c', 'z', 'p')], False)['verdict'], 'FAIL')

    def test_malformed_never_passes(self):
        self.assertEqual(self.check([('a', 'x', 'p'), ('b', 'y', 'q'), None])['verdict'], 'UNKNOWN')
        self.assertEqual(assess({}, [], complete=True)['verdict'], 'UNKNOWN')
