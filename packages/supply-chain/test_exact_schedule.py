import unittest
from exact_schedule import optimize
from planning import improve_adjacent, schedule


class ExactScheduleTests(unittest.TestCase):
    def setUp(self):
        self.jobs = {x: (x, 1, 100) for x in 'ABC'}
        self.setup = {(a, b): 20 for a in 'SABC' for b in 'ABC'}
        self.setup.update({('S', 'A'): 1, ('A', 'B'): 1, ('B', 'C'): 9,
                           ('S', 'C'): 1, ('C', 'A'): 1})

    def test_escapes_local_minimum(self):
        self.assertEqual(improve_adjacent(list('ABC'), self.jobs, self.setup, 'S')[1], 11)
        r = optimize(self.jobs, self.setup, 'S')
        self.assertEqual((r['sequence'], r['cost']), (tuple('CAB'), 3))
        self.assertEqual(schedule(r['sequence'], self.jobs, self.setup, 'S'), (r['finish'], 3))

    def test_prefix_preserved(self):
        r = optimize(self.jobs, self.setup, 'S', ('A',))
        self.assertEqual((r['sequence'], r['cost']), (tuple('ABC'), 11))

    def test_deadline_protects(self):
        self.jobs['A'] = ('A', 1, 2)
        self.assertEqual(optimize(self.jobs, self.setup, 'S')['sequence'], tuple('ABC'))

    def test_no_feasible_path(self):
        for b in 'ABC':
            self.setup['S', b] = None
        self.assertEqual(optimize(self.jobs, self.setup, 'S')['verdict'], 'FAIL')

    def test_missing_edge_unknown(self):
        del self.setup['S', 'C']
        self.assertEqual(optimize(self.jobs, self.setup, 'S')['verdict'], 'UNKNOWN')

    def test_invalid_and_bound(self):
        self.assertEqual(optimize(self.jobs, self.setup, 'S', ('A', 'A'))['verdict'], 'UNKNOWN')
        self.assertEqual(optimize({str(i): ('A', 1, 100) for i in range(9)}, self.setup, 'S')['verdict'], 'UNKNOWN')
        self.jobs['A'] = ('A', 0, 2)
        self.assertEqual(optimize(self.jobs, self.setup, 'S')['verdict'], 'UNKNOWN')

    def test_empty_scope(self):
        self.assertEqual(optimize({}, {}, 'S')['cost'], 0)
