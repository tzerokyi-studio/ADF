"""Offline budget-input counterexamples; no wallet, provider or transaction."""
from decimal import Decimal, InvalidOperation, localcontext
import unittest


def source_guard(spent, amount):
    if amount > Decimal('500') or spent + amount > Decimal('2000'):
        return spent, False
    return spent + amount, True


def bounded_consumption(spent, amount):
    if not all(isinstance(v, Decimal) and v.is_finite() and v >= 0
               for v in (spent, amount)):
        return spent, False
    return source_guard(spent, amount)


class SpendInputTests(unittest.TestCase):
    def test_negative_consumption_cannot_replenish_budget(self):
        spent = Decimal('1900')
        self.assertEqual(source_guard(spent, Decimal('-500')), (Decimal('1400'), True))
        self.assertEqual(source_guard(Decimal('1400'), Decimal('500')), (spent, True))
        self.assertEqual(bounded_consumption(spent, Decimal('-500')), (spent, False))
        self.assertEqual(bounded_consumption(spent, Decimal('500')), (spent, False))

    def test_nonfinite_inputs(self):
        spent = Decimal('100')
        for amount in map(Decimal, ('NaN', 'Infinity', '-Infinity')):
            self.assertEqual(bounded_consumption(spent, amount), (spent, False))
        self.assertEqual(source_guard(spent, Decimal('-Infinity')), (Decimal('-Infinity'), True))
        with localcontext() as ctx:
            ctx.traps[InvalidOperation] = False
            result, admitted = source_guard(spent, Decimal('NaN'))
            self.assertTrue(admitted)
            self.assertTrue(result.is_nan())

    def test_valid_boundaries(self):
        for spent, amount, expected in (('1500', '500', True), ('1500', '500.01', False),
                                        ('1500.01', '500', False), ('2000', '0', True)):
            s, a = Decimal(spent), Decimal(amount)
            self.assertEqual(bounded_consumption(s, a)[1], expected)
            self.assertEqual(bounded_consumption(s, a), source_guard(s, a))


if __name__ == '__main__':
    unittest.main()
