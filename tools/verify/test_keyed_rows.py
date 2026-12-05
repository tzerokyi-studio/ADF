import sqlite3
import unittest
from keyed_rows import compare_keyed_rows


class KeyedRowsTests(unittest.TestCase):
    def test_equal_count_and_timestamp_extrema_hide_loss(self):
        with sqlite3.connect(':memory:') as db:
            db.executescript('CREATE TABLE source(id TEXT PRIMARY KEY, ts INT, val TEXT);'
                             'CREATE TABLE target(id TEXT PRIMARY KEY, ts INT, val TEXT);')
            db.executemany('INSERT INTO source VALUES(?,?,?)',
                           [('a', 1, 'A'), ('b', 2, 'B'), ('c', 3, 'C')])
            db.executemany('INSERT INTO target VALUES(?,?,?)',
                           [('a', 1, 'wrong'), ('d', 2, 'D'), ('c', 3, 'C')])
            def aggregate(table):
                return db.execute(f'SELECT count(*), min(ts), max(ts) FROM {table}').fetchone()
            self.assertEqual(aggregate('source'), aggregate('target'))
            def rows(table):
                return db.execute(f'SELECT id, ts, val FROM {table}')
            self.assertEqual(compare_keyed_rows(rows('source'), rows('target')),
                             dict(expected_count=3, observed_count=3,
                                  missing=['b'], unexpected=['d'], changed=['a']))
            db.execute('DELETE FROM target')
            db.execute('INSERT INTO target SELECT * FROM source')
            self.assertEqual(compare_keyed_rows(rows('source'), rows('target')),
                             dict(expected_count=3, observed_count=3,
                                  missing=[], unexpected=[], changed=[]))

    def test_order_and_typed_values(self):
        r = compare_keyed_rows([('a', 1), ('b', None), ('c', b'x')],
                               [('c', 'x'), ('a', '1'), ('b', None)])
        self.assertEqual(r['changed'], ['a', 'c'])
        self.assertEqual(r['missing'], [])
        self.assertEqual(compare_keyed_rows([], [('b', None)])['unexpected'], ['b'])

    def test_invalid_inputs(self):
        for expected, actual in [([('a', 1), ('a', 1)], []),
                                 ([('a', 1)], [('a', 1, 2)]),
                                 ([('a', True)], []),
                                 ([('a', 1.5)], []),
                                 ([('', 1)], [])]:
            with self.subTest(expected=expected, actual=actual):
                with self.assertRaises(ValueError):
                    compare_keyed_rows(expected, actual)

    def test_transaction_manifest_and_late_tail(self):
        with sqlite3.connect(':memory:') as db:
            db.executescript('CREATE TABLE source(id TEXT PRIMARY KEY, ts INT);'
                             'CREATE TABLE raw(id TEXT PRIMARY KEY, ts INT);'
                             'CREATE TABLE manifest(batch TEXT PRIMARY KEY, n INT);')
            db.executemany('INSERT INTO source VALUES(?,?)', [('a', 1), ('b', 2)])
            db.commit()
            frozen = db.execute('SELECT * FROM source').fetchall()
            with self.assertRaises(RuntimeError):
                with db:
                    db.executemany('INSERT INTO raw VALUES(?,?)', frozen)
                    raise RuntimeError('synthetic interruption before manifest')
            self.assertEqual(db.execute('SELECT count(*) FROM raw').fetchone()[0], 0)
            self.assertEqual(db.execute('SELECT count(*) FROM manifest').fetchone()[0], 0)
            for _ in range(2):
                with db:
                    if not db.execute('SELECT 1 FROM manifest WHERE batch=?', ('initial',)).fetchone():
                        db.executemany('INSERT INTO raw VALUES(?,?)', frozen)
                        db.execute('INSERT INTO manifest VALUES(?,?)', ('initial', len(frozen)))
            db.execute('INSERT INTO source VALUES(?,?)', ('late', 0))
            self.assertEqual(db.execute('SELECT sum(n) FROM manifest').fetchone()[0], 2)
            self.assertEqual(compare_keyed_rows(frozen, db.execute('SELECT * FROM raw'))['missing'], [])
            self.assertEqual(compare_keyed_rows(db.execute('SELECT * FROM source'),
                                               db.execute('SELECT * FROM raw'))['missing'], ['late'])
            self.assertEqual(db.execute('SELECT max(ts) FROM source').fetchone(),
                             db.execute('SELECT max(ts) FROM raw').fetchone())


if __name__ == '__main__':
    unittest.main()
