import unittest
from itertools import product
from resource_window import assess, pressure_gate


class ResourceWindowTests(unittest.TestCase):
    def check(self, rows, complete=True, capacity=4):
        return assess(rows, window=(0, 10), capacity=capacity, complete=complete)

    def test_three_way_overlap(self):
        r = self.check([('a', 1, 5, 2), ('b', 2, 6, 2), ('c', 3, 4, 2)])
        self.assertEqual(r, {'verdict': 'FAIL', 'peak_lower_bound': 6,
                             'overloads': [(3, 4, 6)]})

    def test_touching_intervals(self):
        self.assertEqual(self.check([('a', 0, 5, 4), ('b', 5, 10, 4)])['verdict'], 'PASS')

    def test_window_crossings(self):
        r = self.check([('a', -5, 3, 3), ('b', 1, 15, 3), ('c', 10, 20, 9)])
        self.assertEqual(r['overloads'], [(1, 3, 6)])

    def test_incomplete(self):
        self.assertEqual(self.check([], False)['verdict'], 'UNKNOWN')
        self.assertEqual(self.check([('a', 0, 1, 5)], False)['verdict'], 'FAIL')

    def test_empty_complete_and_zero_capacity(self):
        self.assertEqual(self.check([], capacity=0)['peak_lower_bound'], 0)
        self.assertEqual(self.check([('a', 0, 1, 1)], capacity=0)['verdict'], 'FAIL')

    def test_invalid(self):
        for rows in ([('a', 1, 1, 2)], [('a', 0, 1, True)], [('a', 0, 1, 0)],
                     [('a', 0, 1, 1), ('a', 2, 3, 1)]):
            self.assertIsNone(self.check(rows)['peak_lower_bound'])
        self.assertEqual(assess([], window=(1, 1), capacity=4, complete=True)['verdict'], 'UNKNOWN')

    def test_exhaustive_tick_oracle(self):
        options = [(a, b, n) for a in range(3) for b in range(a+1, 4) for n in (1, 2)]
        for triple in product(options, repeat=3):
            rows = [(str(i), *row) for i, row in enumerate(triple)]
            r = assess(rows, window=(0, 4), capacity=3, complete=True)
            loads = [sum(n for a, b, n in triple if a <= t < b) for t in range(4)]
            self.assertEqual(r['peak_lower_bound'], max(loads))
            observed = {t: n for a, b, n in r['overloads'] for t in range(a, b)}
            self.assertEqual(observed, {t: n for t, n in enumerate(loads) if n > 3})

    def test_large_ticks(self):
        n = 2**70
        r = assess([('a', n, n+1, n+1)], window=(n, n+2), capacity=n, complete=True)
        self.assertEqual(r['overloads'], [(n, n+1, n+1)])


    def test_pressure_threshold_and_disabled(self):
        limits = dict(cpu=50, io=20, memory=0)
        def check(samples):
            return pressure_gate(limits,samples,now=10,max_age=2)
        self.assertEqual(check(dict(cpu=(8,49),io=(10,19)))['state'],'READY')
        self.assertEqual(check(dict(cpu=(10,50),io=(10,20))),
                         dict(state='PAUSE',pressured=['cpu','io'],unknown=[]))
        self.assertEqual(check(dict(cpu=(10,0),io=(10,0),memory=(10,100)))['state'],'READY')
        self.assertEqual(pressure_gate(dict(cpu=0,io=0,memory=0),{},now=10,max_age=0)['state'],'READY')

    def test_pressure_unknown_and_positive_block(self):
        limits=dict(cpu=50,io=20,memory=70)
        for bad in (None,(7,0),(11,0),(10,float('nan')),(10,101),(True,0),(10,False)):
            r=pressure_gate(limits,dict(cpu=bad,io=(10,0),memory=(10,0)),now=10,max_age=2)
            self.assertEqual(r,dict(state='UNKNOWN',pressured=[],unknown=['cpu']))
        r=pressure_gate(limits,dict(cpu=(10,80)),now=10,max_age=2)
        self.assertEqual(r,dict(state='PAUSE',pressured=['cpu'],unknown=['io','memory']))
        for bad in (-1,101,float('inf'),True):
            r=pressure_gate(dict(cpu=bad,io=20,memory=70),{},now=10,max_age=2)
            self.assertEqual(r['state'],'UNKNOWN')
