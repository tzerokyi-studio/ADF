import sqlite3
import unittest
from itertools import product
from fk_index_shape import assess


def idx(keys, eligible=True, ident='i'):
    return {'id': ident, 'keys': list(keys), 'eligible': eligible}


class ShapeTests(unittest.TestCase):
    def test_composite_permutation(self):
        for keys in (['a', 'b'], ['b', 'a'], ['a', 'b', 'c']):
            self.assertEqual(assess(['a', 'b'], [idx(keys)])['status'], 'PASS')

    def test_nonleading_and_separate(self):
        for indexes in ([idx(['c', 'a', 'b'])], [idx(['a', 'c', 'b'])],
                        [idx(['a']), idx(['b'], ident='j')], [idx([None, 'a', 'b'])], []):
            self.assertEqual(assess(['a', 'b'], indexes)['status'], 'FAIL')

    def test_eligibility(self):
        self.assertEqual(assess(['a'], [idx(['a'], False)])['status'], 'FAIL')
        self.assertEqual(assess(['a'], [idx(['a'], None)])['status'], 'UNKNOWN')
        self.assertEqual(assess(['a'], [idx(['a'], None), idx(['a'], True, 'j')]),
                         {'status': 'PASS', 'matching': ['j'], 'uncertain': ['i']})

    def test_invalid(self):
        for columns, indexes in (([], []), (['a', 'a'], []), (['a'], [idx(['a'], 1)]),
                                 (['a'], [idx(['a']), idx(['a'])]), (['a'], [{}])):
            self.assertEqual(assess(columns, indexes)['status'], 'UNKNOWN')

    def test_finite_prefix_oracle(self):
        for n in range(5):
            for keys in product(('a', 'b', 'c', None), repeat=n):
                expected = n >= 2 and tuple(keys[:2]) in (('a', 'b'), ('b', 'a'))
                self.assertEqual(assess(['a', 'b'], [idx(keys)])['status'] == 'PASS', expected)

    def test_sqlite_equality_plan(self):
        with sqlite3.connect(':memory:') as db:
            db.execute('PRAGMA automatic_index=OFF')
            db.executescript('CREATE TABLE parent(a INT,b INT,PRIMARY KEY(a,b));'
                             'CREATE TABLE child(a INT,b INT,c INT,FOREIGN KEY(a,b) REFERENCES parent(a,b));')
            for cols, expected in (('a,b', True), ('b,a,c', True), ('c,a,b', False), ('a,c,b', False)):
                db.execute('CREATE INDEX probe ON child('+cols+')')
                detail = db.execute('EXPLAIN QUERY PLAN SELECT c FROM child WHERE a=1 AND b=2').fetchone()[3]
                both = 'a=?' in detail and 'b=?' in detail
                self.assertEqual(both, expected, detail)
                self.assertEqual(assess(['a','b'], [idx(cols.split(','))])['status'] == 'PASS', expected)
                db.execute('DROP INDEX probe')


if __name__ == '__main__':
    unittest.main()
