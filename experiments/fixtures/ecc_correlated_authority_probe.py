"""Synthetic authority-boundary counterexample; no payment or provider calls."""
from itertools import product
import unittest

APPROVED = frozenset({('network-a', 'asset-a', 'recipient-a'),
                      ('network-b', 'asset-b', 'recipient-b')})
FIELDS = tuple(frozenset(column) for column in zip(*APPROVED))


def projected_check(target):
    return all(value in allowed for value, allowed in zip(target, FIELDS))


def relation_check(target):
    return target in APPROVED


class CorrelatedAuthorityTests(unittest.TestCase):
    def test_cartesian_product_is_not_authorization(self):
        candidates = set(product(*FIELDS))
        self.assertEqual(len(candidates), 8)
        self.assertEqual({x for x in candidates if projected_check(x)}, candidates)
        self.assertEqual({x for x in candidates if relation_check(x)}, APPROVED)
        self.assertEqual(len(candidates - APPROVED), 6)

    def test_outside_and_incomplete_scope(self):
        for target in [('network-c', 'asset-a', 'recipient-a'),
                       ('network-a', 'asset-a'),
                       ('network-a', 'asset-a', None)]:
            self.assertFalse(relation_check(target))

    def test_explicit_independent_scope_remains_valid(self):
        independently_approved = set(product(*FIELDS))
        self.assertTrue(all(x in independently_approved for x in product(*FIELDS)))


if __name__ == '__main__':
    unittest.main()
