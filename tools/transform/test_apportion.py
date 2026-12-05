import unittest
from fractions import Fraction
from itertools import product
from apportion import allocate


class ApportionTests(unittest.TestCase):
    def test_individual_rounding_loses_total(self):
        self.assertEqual(allocate(10, [('a', 1), ('b', 1), ('c', 1)]), {'a': 4, 'b': 3, 'c': 3})

    def test_largest_remainder_not_first(self):
        self.assertEqual(allocate(5, [('a', 1), ('b', 2), ('c', 3)]), {'a': 1, 'b': 2, 'c': 2})

    def test_explicit_tie_order(self):
        self.assertEqual(allocate(1, [('b', 1), ('a', 1)]), {'b': 1, 'a': 0})

    def test_zero_weight_and_total(self):
        self.assertEqual(allocate(2, [('z', 0), ('a', 1)]), {'z': 0, 'a': 2})
        self.assertEqual(allocate(0, [('a', 1), ('z', 0)]), {'a': 0, 'z': 0})

    def test_large_exact_integers(self):
        n = 2**256 + 1
        self.assertEqual(allocate(n, [('a', 1), ('b', 1)]), {'a': (n+1)//2, 'b': n//2})

    def test_invalid(self):
        for total, rows in [(True, [('a', 1)]), (-1, [('a', 1)]), (1, []), (1, [('a', 0)]),
                            (1, [('a', True)]), (1, [('a', 1), ('a', 2)]), (1, [('a', -1)]),
                            (1, [('a', 1.0)]), (1, [('', 1)]), (1, [('a',)])]:
            with self.assertRaises(ValueError):
                allocate(total, rows)

    def test_exhaustive_optimal_error(self):
        for weights in product(range(4), repeat=3):
            if not sum(weights):
                continue
            for total in range(7):
                quotas = [Fraction(total*w, sum(weights)) for w in weights]
                actual = tuple(allocate(total, list(zip('abc', weights))).values())
                self.assertEqual(sum(actual), total)
                for q, a in zip(quotas, actual):
                    self.assertLess(abs(q-a), 1)
                def error(xs):
                    return sum(abs(q-x) for q, x in zip(quotas, xs))
                candidates = [(a, b, total-a-b) for a in range(total+1) for b in range(total-a+1)]
                self.assertEqual(error(actual), min(map(error, candidates)))

    def test_batch_not_monotonic(self):
        rows = [('a', 5), ('b', 3), ('c', 1)]
        self.assertEqual(allocate(4, rows)['c'], 1)
        self.assertEqual(allocate(5, rows)['c'], 0)
