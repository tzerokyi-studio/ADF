import unittest
from itertools import combinations, product
from unittest.mock import patch
from partition_isolation import assess


class PartitionIsolationTests(unittest.TestCase):
    def test_transitive_shared_parent(self):
        r = assess([('crop-a', 'train'), ('crop-b', 'test')],
                   [('crop-a', 'raw'), ('raw', 'revision'), ('revision', 'crop-b')], complete=True)
        self.assertEqual(r, {'verdict': 'FAIL', 'conflicts': [[('crop-a', 'train'), ('crop-b', 'test')]]})

    def test_separate_groups(self):
        self.assertEqual(assess([('a','train'), ('b','test')], [('a','x'), ('b','y')], complete=True)['verdict'], 'PASS')

    def test_same_sample_in_two_splits(self):
        self.assertEqual(assess([('a','train'), ('a','test')], [], complete=False)['verdict'], 'FAIL')

    def test_duplicate_observations_and_cycles(self):
        rows = [('a','train'), ('a','train'), ('b','train')]
        self.assertEqual(assess(rows, [('a','b'), ('b','x'), ('x','a')], complete=True)['verdict'], 'PASS')

    def test_incomplete(self):
        self.assertEqual(assess([('a','train'), ('b','test')], [], complete=False)['verdict'], 'UNKNOWN')
        self.assertEqual(assess([('a','train'), ('b','test')], [('a','b')], complete=False)['verdict'], 'FAIL')

    def test_invalid(self):
        for rows, links in [([], []), ([('a', True)], []), ([('a','train')], [('a', '')]), ([('a','train')], None)]:
            self.assertEqual(assess(rows, links, complete=True)['verdict'], 'UNKNOWN')

    def test_missing_provider(self):
        with patch.dict('sys.modules', {'networkx': None}):
            self.assertEqual(assess([('a','train')], [], complete=True)['verdict'], 'UNKNOWN')

    def test_exhaustive_independent_oracle(self):
        nodes = 'abcd'
        possible = list(combinations(nodes, 2))
        for flags in product((0,1), repeat=len(possible)):
            edges = [e for e, use in zip(possible, flags) if use]
            reached = {'a'}
            while True:
                expanded = reached | {y for x,y in edges if x in reached} | {x for x,y in edges if y in reached}
                if expanded == reached:
                    break
                reached = expanded
            actual = assess([('a','train'), ('d','test')], edges, complete=True)
            self.assertEqual(actual['verdict'], 'FAIL' if 'd' in reached else 'PASS')
