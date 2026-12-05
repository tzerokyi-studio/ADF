"""Finite score-isolation counterexamples using the existing keyed-row verifier."""
import sys
import unittest
from itertools import permutations
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'tools' / 'verify'))
from keyed_rows import compare_keyed_rows


FEATURES = {'a': 4, 'b': 8, 'c': 2}


def independent(batch):
    return [(item, FEATURES[item] * 10) for item in batch]


def joint(batch):
    return [(item, FEATURES[item] * 100 // sum(FEATURES[x] for x in batch)) for item in batch]


def positional(batch):
    return [(item, FEATURES[item] * 10 + i) for i, item in enumerate(batch)]


def anchor_diff(scorer, batches, anchor):
    expected = scorer([anchor])
    return [compare_keyed_rows(expected, [row for row in scorer(batch) if row[0] == anchor])
            for batch in batches]


class ScoreIsolationTests(unittest.TestCase):
    def test_independent_all_companion_permutations(self):
        batches = [batch for n in range(1, 4) for batch in permutations(FEATURES, n) if 'a' in batch]
        self.assertEqual(len(batches), 11)
        for diff in anchor_diff(independent, batches, 'a'):
            self.assertFalse(diff['missing'] or diff['unexpected'] or diff['changed'])

    def test_joint_scoring_differs_with_companions(self):
        diff, = anchor_diff(joint, [('a', 'b')], 'a')
        self.assertEqual(diff['changed'], ['a'])

    def test_position_sensitive_scoring_differs(self):
        first, second = anchor_diff(positional, [('a', 'b'), ('b', 'a')], 'a')
        self.assertEqual(first['changed'], [])
        self.assertEqual(second['changed'], ['a'])

    def test_missing_anchor_is_not_success(self):
        def drops_anchor(batch):
            return independent(batch) if len(batch) == 1 else independent([x for x in batch if x != 'a'])
        diff, = anchor_diff(drops_anchor, [('a', 'b')], 'a')
        self.assertEqual(diff['missing'], ['a'])

    def test_duplicate_anchor_rejected(self):
        def duplicate(batch):
            return independent(batch) if len(batch) == 1 else independent(['a', 'a'])
        with self.assertRaises(ValueError):
            anchor_diff(duplicate, [('a', 'b')], 'a')


if __name__ == '__main__':
    unittest.main()
