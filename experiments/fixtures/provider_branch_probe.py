"""Offline API branch regression counterexamples; not a production API."""
import sqlite3
import unittest


EXPECTED = [{'id': 'a', 'partner': 'Kim'}, {'id': 'b', 'partner': None}]


def read(mode, db, fault=None):
    if mode == 'fixture':
        rows = [dict(row) for row in EXPECTED]
        if fault == 'empty_fixture':
            return []
        if fault == 'fixture_field':
            for row in rows:
                del row['partner']
        return rows
    if mode != 'database':
        raise ValueError('unsupported mode')
    fields = 'id' if fault == 'projection' else 'id, partner'
    db.row_factory = sqlite3.Row
    rows = [dict(row) for row in db.execute(
        'SELECT '+fields+' FROM records WHERE tenant=? ORDER BY id', ('t1',))]
    if fault == 'default_null':
        for row in rows:
            row['partner'] = None
    if fault == 'leak_field':
        for row in rows:
            row['private'] = 'synthetic secret'
    return rows


def old_check(rows):
    return all('partner' in row for row in rows)


def contract(rows):
    return rows == EXPECTED


class Probe(unittest.TestCase):
    def setUp(self):
        self.db = sqlite3.connect(':memory:')
        self.addCleanup(self.db.close)
        self.db.execute('CREATE TABLE records(id TEXT, tenant TEXT, partner TEXT)')
        self.db.executemany('INSERT INTO records VALUES(?,?,?)',
                            [('a','t1','Kim'), ('b','t1',None), ('c','t2','Other')])

    def test_baselines(self):
        for mode in ('fixture','database'):
            with self.subTest(mode=mode):
                self.assertTrue(contract(read(mode,self.db)))

    def test_empty_population_false_green(self):
        rows = read('fixture',self.db,'empty_fixture')
        self.assertTrue(old_check(rows))
        self.assertFalse(contract(rows))

    def test_fixture_only_cannot_see_database_projection(self):
        self.assertTrue(contract(read('fixture',self.db,'projection')))
        self.assertFalse(contract(read('database',self.db,'projection')))

    def test_database_only_cannot_see_fixture_drift(self):
        self.assertTrue(contract(read('database',self.db,'fixture_field')))
        self.assertFalse(contract(read('fixture',self.db,'fixture_field')))

    def test_shape_only_misses_value_corruption(self):
        rows = read('database',self.db,'default_null')
        self.assertTrue(old_check(rows))
        self.assertFalse(contract(rows))

    def test_shape_only_misses_extra_sensitive_field(self):
        rows = read('database',self.db,'leak_field')
        self.assertTrue(old_check(rows))
        self.assertFalse(contract(rows))

    def test_restored_behavior(self):
        self.assertFalse(contract(read('database',self.db,'projection')))
        self.assertTrue(contract(read('database',self.db)))


if __name__ == '__main__':
    unittest.main()
