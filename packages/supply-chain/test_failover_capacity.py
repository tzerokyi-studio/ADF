import unittest
from itertools import product
from unittest.mock import patch
from failover_capacity import assess


class FailoverTests(unittest.TestCase):
    def test_total_capacity_hides_lane_failure(self):
        r = assess({'x': 4, 'y': 4}, {'a': 4, 'b': 8, 'c': 8},
                   {'x': ['a'], 'y': ['b', 'c']})
        self.assertEqual(r['verdict'], 'FAIL')
        self.assertEqual([s['unserved'] for s in r['scenarios']], [0, 4, 0, 0])

    def test_feasible_split(self):
        r = assess({'x': 3, 'y': 3}, {'a': 3, 'b': 3, 'c': 3},
                   {'x': ['a', 'b', 'c'], 'y': ['a', 'b', 'c']})
        self.assertEqual(r['verdict'], 'PASS')
        for s in r['scenarios']:
            for lane, allocations in s['assignment'].items():
                self.assertEqual(sum(allocations.values()), 3)
            for c in 'abc':
                self.assertLessEqual(sum(a.get(c, 0) for a in s['assignment'].values()), 3)
                if c == s['lost']:
                    self.assertTrue(all(c not in a for a in s['assignment'].values()))

    def test_baseline_failure(self):
        r = assess({'x': 2}, {'a': 1}, {'x': ['a']})
        self.assertEqual(r['scenarios'][0]['unserved'], 1)

    def test_empty_eligibility_is_known_failure(self):
        self.assertEqual(assess({'x': 1}, {'a': 9}, {'x': []})['verdict'], 'FAIL')

    def test_unknown(self):
        for d, c, e in [({'x': 1}, {'a': 2}, {}), ({'x': 1}, {'a': 2}, {'x': ['b']}),
                        ({'x': True}, {'a': 2}, {'x': ['a']}), ({'x': 0}, {'a': 2}, {'x': ['a']}),
                        ({'x': 1}, {'a': 2}, {'x': ['a', 'a']})]:
            self.assertEqual(assess(d, c, e)['verdict'], 'UNKNOWN')

    def test_provider_unavailable(self):
        with patch.dict('sys.modules', {'networkx': None}):
            self.assertEqual(assess({'x': 1}, {'a': 2}, {'x': ['a']})['verdict'], 'UNKNOWN')

    def test_independent_exhaustive_assignment(self):
        demand = {'x': 2, 'y': 1}
        caps = {'a': 2, 'b': 1, 'c': 2}
        eligible = {'x': ['a', 'b'], 'y': ['b', 'c']}
        r = assess(demand, caps, eligible)
        for s in r['scenarios']:
            options = [[None] + [c for c in eligible[lane] if c != s['lost']]
                       for lane, n in demand.items() for _ in range(n)]
            brute = max(sum(c is not None for c in assignment) for assignment in product(*options)
                        if all(assignment.count(c) <= limit for c, limit in caps.items()))
            self.assertEqual(s['unserved'], sum(demand.values()) - brute)
