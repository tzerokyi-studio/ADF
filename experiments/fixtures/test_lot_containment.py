import sqlite3
import unittest

from keyed_rows import compare_keyed_rows


class LotContainmentTests(unittest.TestCase):
    def setUp(self):
        self.db = sqlite3.connect(':memory:')
        self.addCleanup(self.db.close)
        self.db.executescript('''
            CREATE TABLE lot(id TEXT PRIMARY KEY);
            CREATE TABLE lineage(parent TEXT, child TEXT);
            CREATE TABLE held(id TEXT PRIMARY KEY, status TEXT NOT NULL);
            INSERT INTO lot VALUES ('raw'), ('part-a'), ('part-b'),
                ('assembled'), ('shipped'), ('clean');
            INSERT INTO lineage VALUES ('raw','part-a'), ('raw','part-b'),
                ('part-a','assembled'), ('part-b','assembled'),
                ('assembled','shipped'), ('clean','assembled');
        ''')

    def expected(self, root='raw'):
        if not self.db.execute('SELECT 1 FROM lot WHERE id=?', (root,)).fetchone():
            raise ValueError('unobserved root')
        if self.db.execute('''SELECT 1 FROM lineage e
            LEFT JOIN lot p ON e.parent=p.id LEFT JOIN lot c ON e.child=c.id
            WHERE p.id IS NULL OR c.id IS NULL''').fetchone():
            raise ValueError('unobserved endpoint')
        return list(self.db.execute('''WITH RECURSIVE affected(id) AS (
            SELECT ? UNION SELECT e.child FROM lineage e JOIN affected a ON e.parent=a.id
        ) SELECT id, 'held' FROM affected''', (root,)))

    def compare(self, actual):
        self.db.execute('DELETE FROM held')
        self.db.executemany('INSERT INTO held VALUES (?,?)', actual)
        return compare_keyed_rows(self.expected(), self.db.execute('SELECT id,status FROM held'))

    def test_split_merge_and_direction(self):
        self.assertEqual({k for k, _ in self.expected()},
                         {'raw','part-a','part-b','assembled','shipped'})

    def test_complete_scope(self):
        r = self.compare([(k,'held') for k in ('raw','part-a','part-b','assembled','shipped')])
        self.assertFalse(r['missing'] or r['unexpected'] or r['changed'])

    def test_equal_count_wrong_scope(self):
        r = self.compare([(k,'held') for k in ('raw','part-a','part-b','assembled','clean')])
        self.assertEqual(r['expected_count'], r['observed_count'])
        self.assertEqual((r['missing'],r['unexpected']), (['shipped'],['clean']))

    def test_scope_matches_but_status_wrong(self):
        r = self.compare([(k,'released' if k=='assembled' else 'held') for k in
                          ('raw','part-a','part-b','assembled','shipped')])
        self.assertEqual(r['changed'], ['assembled'])

    def test_cycle_and_duplicate_edges_terminate(self):
        self.db.executemany('INSERT INTO lineage VALUES (?,?)',
                            [('part-a','raw'), ('raw','part-a')])
        self.assertEqual(len(self.expected()), 5)

    def test_unknown_endpoints_and_root_refuse(self):
        with self.assertRaisesRegex(ValueError,'unobserved root'):
            self.expected('missing')
        self.db.execute("INSERT INTO lineage VALUES ('raw','missing')")
        with self.assertRaisesRegex(ValueError,'unobserved endpoint'):
            self.expected()
