"""Scoped validator and cohort counterexamples, not a general email validator."""
from email.utils import parseaddr
from fractions import Fraction
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'tools' / 'analyze'))
from run_cost import summarize


def parser_only(value):
    _, address = parseaddr(value)
    return address == value and '@' in address


def structured_result(value):
    return {'is_valid': value == 'a@example.com'}


class RobustnessBoundaryTests(unittest.TestCase):
    def test_parser_is_not_validation(self):
        self.assertTrue(parser_only('a@example.com'))
        self.assertTrue(parser_only('@missing-local.com'))
        self.assertEqual(parseaddr('@missing-local.com')[1], '@missing-local.com')

    def test_truthiness_is_not_boolean_contract(self):
        result = structured_result('@missing-local.com')
        self.assertFalse(result['is_valid'])
        self.assertTrue(bool(result))
        self.assertIsNot(type(result), bool)

    def test_equal_pooled_success_hides_stratum_loss(self):
        source = {'a': {'1': (0, 'PASS'), '2': (0, 'PASS')},
                  'b': {'3': (0, 'PASS'), '4': (0, 'FAIL')}}
        candidate = {'a': {'1': (0, 'PASS'), '2': (0, 'FAIL')},
                     'b': {'3': (0, 'PASS'), '4': (0, 'PASS')}}
        pooled = lambda arms: summarize(arms['a'] | arms['b'])['success_rate_bounds']
        self.assertEqual(pooled(source), pooled(candidate))
        self.assertEqual(summarize(source['a'])['success_rate_bounds'], (1, 1))
        self.assertEqual(summarize(candidate['a'])['success_rate_bounds'],
                         (Fraction(1, 2), Fraction(1, 2)))


if __name__ == '__main__':
    unittest.main()
