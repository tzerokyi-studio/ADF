import hashlib
import itertools
import sqlite3
import unittest
from append_history import assess


class HistoryTests(unittest.TestCase):
    def test_append_only(self):
        self.assertEqual(assess([('1', 'a')], [('1', 'a'), ('2', 'b')], complete=True),
                         {'status': 'PASS', 'prefix_matches': True, 'missing': [], 'changed': [], 'pending': ['2']})
        self.assertEqual(assess([], [('1', 'a')], complete=True)['pending'], ['1'])

    def test_insert_reorder_delete(self):
        old = [('1', 'a'), ('2', 'b')]
        for new in ([('0', 'z'), *old], old[::-1], old[:1], [('1', 'a'), ('3', 'c'), ('2', 'b')]):
            self.assertEqual(assess(old, new, complete=True)['status'], 'FAIL')
        self.assertEqual(assess(old, old[:1], complete=True)['missing'], ['2'])

    def test_mutated_content(self):
        result = assess([('1', 'a')], [('1', 'b')], complete=True)
        self.assertEqual(result['changed'], ['1'])
        self.assertEqual(result['status'], 'FAIL')

    def test_unknown(self):
        for rows in (None, [('1', '')], [('1', 'a'), ('1', 'a')], [('1', 1)]):
            self.assertEqual(assess(rows, [], complete=True)['status'], 'UNKNOWN')
        self.assertEqual(assess([], [], complete=False)['status'], 'UNKNOWN')

    def test_finite_prefix_oracle(self):
        rows = [('1', 'a'), ('2', 'b'), ('3', 'c')]
        sequences = [list(p) for n in range(4) for p in itertools.permutations(rows, n)]
        for a, b in itertools.product(sequences, repeat=2):
            result = assess(a, b, complete=True)
            self.assertEqual(result['status'] == 'PASS', any(b == a + tail for n in range(4) for tail in map(list, itertools.permutations(rows, n)) if not set(a) & set(tail)))

    def test_sqlite_applied_migration(self):
        sql = 'CREATE TABLE example(id INTEGER PRIMARY KEY)'
        digest = lambda s: hashlib.sha256(s.encode()).hexdigest()
        with sqlite3.connect(':memory:') as db:
            db.execute('CREATE TABLE history(seq INTEGER PRIMARY KEY, id TEXT UNIQUE, digest TEXT)')
            db.execute(sql)
            db.execute('INSERT INTO history VALUES (1, ?, ?)', ('001', digest(sql)))
            applied = [tuple(row) for row in db.execute('SELECT id,digest FROM history ORDER BY seq')]
            self.assertEqual(assess(applied, [('001', digest(sql)), ('002', digest('ALTER TABLE example ADD COLUMN name TEXT'))], complete=True)['status'], 'PASS')
            self.assertEqual(assess(applied, [('001', digest(sql + ';'))], complete=True)['status'], 'FAIL')


if __name__ == '__main__':
    unittest.main()
