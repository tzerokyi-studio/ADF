import unittest
from counter_delta import assess


class CounterTests(unittest.TestCase):
    def test_exact(self):
        self.assertEqual(assess([(1,'a',10),(2,'a',13),(3,'a',17)])['exact'], 7)

    def test_reset_can_hide_increase(self):
        r = assess([(1,'a',10),(2,'b',12)])
        self.assertEqual((r['verdict'], r['lower_bound'], r['exact']), ('UNKNOWN', 12, None))

    def test_reset_decrease(self):
        r = assess([(1,'a',100),(2,'a',104),(3,'b',3),(4,'b',8)])
        self.assertEqual((r['lower_bound'], r['reset_intervals']), (12, [2]))

    def test_multiple_resets(self):
        r = assess([(1,'a',5),(2,'b',2),(3,'c',3)])
        self.assertEqual((r['lower_bound'], r['exact']), (5, None))

    def test_invalid_decrease(self):
        self.assertEqual(assess([(1,'a',3),(2,'a',2)])['verdict'], 'FAIL')

    def test_reused_epoch(self):
        self.assertEqual(assess([(1,'a',3),(2,'b',2),(3,'a',4)])['verdict'], 'FAIL')

    def test_missing_or_bad_time(self):
        for rows in ([], [(1,'a',0)], [(1,'a',0),(1,'a',1)],
                     [(1,'a',0),(2,None,1)], [(1,'a',0),(2,'a',True)]):
            self.assertEqual(assess(rows)['verdict'], 'UNKNOWN')

    def test_large_exact(self):
        self.assertEqual(assess([(1,'a',2**70),(2,'a',2**70+1)])['exact'], 1)
