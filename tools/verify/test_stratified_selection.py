import unittest
from itertools import combinations, product
from stratified_selection import assess


class SelectionTests(unittest.TestCase):
    def check(self, rows, quotas, chosen):
        return assess(rows, quotas, chosen, complete=True)

    def test_stratified_beats_global_top_k_contract(self):
        rows = [('a1', 'a'), ('a2', 'a'), ('b1', 'b')]
        self.assertEqual(self.check(rows, {'a': 1, 'b': 1}, ['a1', 'b1'])['status'], 'PASS')
        self.assertEqual(self.check(rows, {'a': 1, 'b': 1}, ['a1', 'a2'])['status'], 'FAIL')

    def test_wrong_rank_order_or_duplicate(self):
        rows = [('a1', 'a'), ('b1', 'b'), ('a2', 'a')]
        for selected in (['a2', 'b1'], ['b1', 'a1'], ['a1', 'a1'], ['a1', 'unknown']):
            self.assertEqual(self.check(rows, {'a': 1, 'b': 1}, selected)['status'], 'FAIL')

    def test_shortage_not_silent_fallback(self):
        self.assertEqual(self.check([('a1', 'a')], {'a': 1, 'b': 1}, ['a1']),
                         {'status': 'FAIL', 'expected': ['a1'], 'shortages': {'b': 1},
                          'selection_matches': True})

    def test_zero(self):
        self.assertEqual(self.check([('a1', 'a')], {'a': 0}, [])['status'], 'PASS')
        self.assertEqual(self.check([], {}, [])['status'], 'PASS')

    def test_invalid_and_incomplete(self):
        for rows, quotas in (([('x','a'), ('x','a')], {'a': 1}),
                             ([('x','b')], {'a': 1}), ([], {'a': True}), ([], {'a': -1}),
                             ([None], {})):
            self.assertEqual(self.check(rows, quotas, [])['status'], 'UNKNOWN')
        self.assertEqual(assess([], {}, [], complete=False)['status'], 'UNKNOWN')

    def test_exhaustive_feasible_subsets(self):
        for groups in product('ab', repeat=5):
            rows = [(str(i), g) for i, g in enumerate(groups)]
            for a, b in product(range(4), repeat=2):
                quotas = {'a': a, 'b': b}
                legal = [ix for ix in combinations(range(5), a+b)
                         if sum(groups[i] == 'a' for i in ix) == a
                         and sum(groups[i] == 'b' for i in ix) == b]
                expected = [str(i) for i in min(legal)] if legal else []
                result = self.check(rows, quotas, expected)
                self.assertEqual(result['status'] == 'PASS', bool(legal))
                if legal:
                    self.assertEqual(result['expected'], expected)
                    for other in legal:
                        if other != min(legal):
                            self.assertEqual(self.check(rows, quotas, [str(i) for i in other])['status'], 'FAIL')
                else:
                    self.assertTrue(result['shortages'])


if __name__ == '__main__':
    unittest.main()
