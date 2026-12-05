import unittest
from planning import safety_stock, order_up_to, schedule, improve_adjacent


class PlanningTests(unittest.TestCase):
    def setUp(self):
        self.jobs = {'a': ('A', 10, 100), 'b': ('B', 10, 100), 'c': ('A', 10, 100)}
        self.setup = {('A', 'A'): 0, ('A', 'B'): 15, ('B', 'A'): 20, ('B', 'B'): 0}

    def test_stock(self):
        self.assertEqual(safety_stock(2, 5, 3, 1), 20)
        self.assertEqual(order_up_to(20, 60, 10, 100, 24), 48)
        self.assertEqual(order_up_to(20, 100, 10, 100, 24), 0)
        self.assertEqual(order_up_to(20, 0, 40, 100, 24), 120)

    def test_invalid_numbers(self):
        for bad in (True, float('nan'), -1, float('inf')):
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                safety_stock(2, bad, 3)
        with self.assertRaises(ValueError):
            order_up_to(20, 60, 10, 100, 0)

    def test_setup_optimization(self):
        self.assertEqual(schedule(['a', 'b', 'c'], self.jobs, self.setup, 'A'), ({'a': 10, 'b': 35, 'c': 65}, 35))
        self.assertEqual(improve_adjacent(['a', 'b', 'c'], self.jobs, self.setup, 'A', frozen=1), (['a', 'c', 'b'], 15))

    def test_deadline_protects_costlier_sequence(self):
        self.jobs['b'] = ('B', 10, 35)
        self.assertEqual(improve_adjacent(['a', 'b', 'c'], self.jobs, self.setup, 'A', frozen=1), (['a', 'b', 'c'], 35))

    def test_frozen_and_forbidden(self):
        self.assertEqual(improve_adjacent(['a', 'b', 'c'], self.jobs, self.setup, 'A', frozen=2), (['a', 'b', 'c'], 35))
        self.setup['B', 'A'] = None
        with self.assertRaisesRegex(ValueError, 'forbidden'):
            schedule(['a', 'b', 'c'], self.jobs, self.setup, 'A')
        self.assertEqual(schedule(['a', 'c', 'b'], self.jobs, self.setup, 'A')[1], 15)

    def test_missing_and_duplicate(self):
        with self.assertRaises(ValueError):
            schedule(['a', 'b', 'b'], self.jobs, self.setup, 'A')
        del self.setup['A', 'B']
        with self.assertRaisesRegex(ValueError, 'missing'):
            schedule(['a', 'c', 'b'], self.jobs, self.setup, 'A')


if __name__ == '__main__':
    unittest.main()
