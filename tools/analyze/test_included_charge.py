from fractions import Fraction
from itertools import product
import unittest
from included_charge import recover


class Probe(unittest.TestCase):
    def test_inclusive(self):
        self.assertEqual(recover(110, 0, [(1, 10)]),
                         {'state': 'EXACT', 'base': 100, 'charges': [10]})

    def test_gap(self):
        self.assertEqual(recover(1, 0, [(1, 2)])['state'], 'NO_SOLUTION')

    def test_round_each_charge(self):
        self.assertEqual(recover(3, 0, [(1, 2), (1, 2)])['charges'], [1, 1])
        self.assertEqual(recover(3, 0, [(1, 1)])['state'], 'NO_SOLUTION')

    def test_fixed_and_empty(self):
        self.assertEqual(recover(4, 5, [])['state'], 'NO_SOLUTION')
        self.assertEqual(recover(5, 5, [])['base'], 0)
        self.assertEqual(recover(12, 5, [])['base'], 7)

    def test_large_exact(self):
        base = 2**100 + 1
        self.assertEqual(recover(base * 2 + 3, 3, [(1, 1)])['base'], base)

    def test_invalid(self):
        for args in [(-1, 0, []), (1, True, []), (1, 0, [(1, 0)]),
                     (1, 0, [(-1, 2)]), (1, 0, [(1.2, 2)])]:
            with self.subTest(args=args), self.assertRaises(ValueError):
                recover(*args)

    def test_exhaustive_oracle(self):
        options = [(0, 1), (1, 3), (1, 2), (1, 1), (2, 1)]
        for fixed, a, b in product(range(3), options, options):
            observed = {}
            for base in range(41):
                charges = []
                for n, d in (a, b):
                    whole, remainder = divmod(Fraction(base * n, d), 1)
                    charges.append(whole + int(remainder >= Fraction(1, 2)))
                gross = base + fixed + sum(charges)
                self.assertNotIn(gross, observed)
                observed[gross] = (base, charges)
            for total in range(41):
                result = recover(total, fixed, [a, b])
                if total in observed:
                    self.assertEqual((result['base'], result['charges']), observed[total])
                    self.assertEqual(result['state'], 'EXACT')
                else:
                    self.assertEqual(result['state'], 'NO_SOLUTION')


if __name__ == '__main__': unittest.main()
