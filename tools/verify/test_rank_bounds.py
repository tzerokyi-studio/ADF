import unittest
from fractions import Fraction as F
from itertools import product
from rank_bounds import assess


class RankBoundsTests(unittest.TestCase):
    def check(self, ranking, labels):
        return assess({'q': ranking}, {'q': labels}, k=3)

    def test_same_coverage_different_rank(self):
        labels = {'a': True, 'b': False, 'c': False}
        self.assertEqual(self.check(['a','b','c'], labels)['bounds'], (F(1), F(1)))
        self.assertEqual(self.check(['b','c','a'], labels)['bounds'], (F(1,3), F(1,3)))

    def test_unknown_before_hit(self):
        self.assertEqual(self.check(['a','b','c'], {'b': True})['bounds'], (F(1,2), F(1)))

    def test_unknown_after_hit_irrelevant(self):
        self.assertEqual(self.check(['a','b'], {'a': True})['state'], 'EXACT')

    def test_no_known_hit(self):
        self.assertEqual(self.check(['a','b'], {'a': False})['bounds'], (F(0), F(1,2)))

    def test_empty_and_all_negative(self):
        for ranking, labels in [([], {}), (['a'], {'a': False})]:
            self.assertEqual(self.check(ranking, labels)['bounds'], (F(0), F(0)))

    def test_macro_average(self):
        r = assess({'a': ['x'], 'b': ['y','z']}, {'a': {'x': True}, 'b': {'y': False}}, k=2)
        self.assertEqual(r['bounds'], (F(1,2), F(3,4)))

    def test_invalid(self):
        for ranking, labels in [(['a','a'], {}), (['a'], {'a': 1}), (['a','b','c','d'], {})]:
            self.assertEqual(self.check(ranking, labels)['state'], 'UNKNOWN')
        self.assertEqual(assess({}, {}, k=1)['state'], 'UNKNOWN')
        self.assertEqual(assess({'q': []}, {}, k=1)['state'], 'UNKNOWN')

    def test_exhaustive_independent_oracle(self):
        ranking = ['a','b','c']
        for values in product((None, False, True), repeat=3):
            labels = {x:v for x,v in zip(ranking, values) if v is not None}
            scores = []
            for bits in product((False, True), repeat=3):
                if all(v is None or v == b for v,b in zip(values,bits)):
                    scores.append(next((F(1,i) for i,b in enumerate(bits,1) if b), F(0)))
            self.assertEqual(self.check(ranking, labels)['bounds'], (min(scores), max(scores)))
