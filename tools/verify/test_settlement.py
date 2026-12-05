import unittest
from settlement import assess


class SettlementTests(unittest.TestCase):
    def check(self, lines, net=140, complete=True):
        return assess({'a': 100, 'b': 50}, lines, net, complete=complete)

    def test_split(self):
        r = self.check([('x','a',60,4),('y','a',40,3),('z','b',50,3)])
        self.assertEqual(r['verdict'], 'PASS')

    def test_equal_net_wrong_allocation(self):
        r = self.check([('x','a',90,5),('y','b',60,5)])
        self.assertEqual(r['observed_line_net'], 140)
        self.assertEqual(r['verdict'], 'FAIL')
        self.assertEqual(len(r['issues']), 2)

    def test_duplicate_line(self):
        r = self.check([('x','a',100,7),('x','a',100,7),('y','b',50,3)])
        self.assertIn(('x','duplicate_line'), r['issues'])

    def test_wrong_net(self):
        self.assertIn(('batch','net_mismatch'), self.check([('x','a',100,7),('y','b',50,3)], 141)['issues'])

    def test_partial(self):
        self.assertEqual(self.check([('x','a',60,4)], complete=False)['verdict'], 'UNKNOWN')
        self.assertEqual(self.check([('x','a',101,4)], complete=False)['verdict'], 'FAIL')

    def test_missing_payout(self):
        self.assertEqual(self.check([('x','a',100,7),('y','b',50,3)], None)['verdict'], 'UNKNOWN')

    def test_invalid_fee_and_unexpected(self):
        r = self.check([('x','c',10,11)], complete=False)
        self.assertEqual(r['verdict'], 'FAIL')
        self.assertIn(('x','fee_exceeds_gross'), r['issues'])
        self.assertIn(('c','unexpected_charge'), r['issues'])

    def test_malformed(self):
        self.assertEqual(self.check([('x','a',True,0)])['verdict'], 'UNKNOWN')
