"""Local SQLite proof of reusable preparation with per-record conditional effects."""
import sqlite3
import unittest


class Fixture:
    def __init__(self):
        self.db = sqlite3.connect(':memory:')
        self.db.executescript('CREATE TABLE mapping(version INT, factor INT);'
                              'INSERT INTO mapping VALUES(1, 2);'
                              'CREATE TABLE items(id TEXT PRIMARY KEY, version INT, value INT, allowed INT);'
                              'INSERT INTO items VALUES("a",1,10,1),("b",1,20,1),("c",1,30,1);'
                              'CREATE TABLE receipts(id TEXT PRIMARY KEY, version INT, value INT);')
        self.preparations = 0
        self.checks = 0

    def prepare(self):
        self.preparations += 1
        return self.db.execute('SELECT version,factor FROM mapping').fetchone()

    def apply(self, key, prepared, expected_version, lose_ack=False):
        self.checks += 1
        with self.db:
            self.db.execute('BEGIN IMMEDIATE')
            prior = self.db.execute('SELECT version,value FROM receipts WHERE id=?', (key,)).fetchone()
            if prior:
                return 'RECONCILE'
            if self.db.execute('SELECT version,factor FROM mapping').fetchone() != prepared:
                return 'REPLAN'
            row = self.db.execute('SELECT version,value,allowed FROM items WHERE id=?', (key,)).fetchone()
            if not row or row[2] != 1:
                return 'DENIED'
            if row[0] != expected_version:
                return 'CONFLICT'
            value = row[1]*prepared[1]
            if self.db.execute('UPDATE items SET version=version+1,value=? WHERE id=? AND version=? AND allowed=1',
                               (value,key,expected_version)).rowcount != 1:
                return 'CONFLICT'
            self.db.execute('INSERT INTO receipts VALUES(?,?,?)', (key,expected_version+1,value))
        return 'UNKNOWN' if lose_ack else self.reconcile(key)

    def reconcile(self, key):
        receipt = self.db.execute('SELECT version,value FROM receipts WHERE id=?', (key,)).fetchone()
        actual = self.db.execute('SELECT version,value FROM items WHERE id=?', (key,)).fetchone()
        return 'VERIFIED' if receipt is not None and receipt == actual else 'UNKNOWN'


class Probe(unittest.TestCase):
    def setUp(self):
        self.f = Fixture()
        self.addCleanup(self.f.db.close)

    def test_shared_preparation_equal_work(self):
        other = Fixture()
        self.addCleanup(other.db.close)
        p = self.f.prepare()
        for key in ('a','b','c'):
            self.assertEqual(self.f.apply(key,p,1),'VERIFIED')
            self.assertEqual(other.apply(key,other.prepare(),1),'VERIFIED')
        self.assertEqual(self.f.db.execute('SELECT * FROM items ORDER BY id').fetchall(),
                         other.db.execute('SELECT * FROM items ORDER BY id').fetchall())
        self.assertEqual((self.f.preparations,other.preparations),(1,3))
        self.assertEqual((self.f.checks,other.checks),(3,3))

    def test_mapping_change_holds_remaining(self):
        p = self.f.prepare()
        self.assertEqual(self.f.apply('a',p,1),'VERIFIED')
        with self.f.db:
            self.f.db.execute('UPDATE mapping SET version=2,factor=3')
        self.assertEqual(self.f.apply('b',p,1),'REPLAN')
        self.assertEqual(self.f.reconcile('a'),'VERIFIED')
        self.assertEqual(self.f.db.execute('SELECT value FROM items WHERE id="b"').fetchone(),(20,))

    def test_per_record_permission(self):
        p = self.f.prepare()
        with self.f.db:
            self.f.db.execute('UPDATE items SET allowed=0 WHERE id="b"')
        self.assertEqual(self.f.apply('b',p,1),'DENIED')
        self.assertEqual(self.f.apply('c',p,1),'VERIFIED')

    def test_changed_record_version(self):
        p = self.f.prepare()
        with self.f.db:
            self.f.db.execute('UPDATE items SET version=2 WHERE id="b"')
        self.assertEqual(self.f.apply('b',p,1),'CONFLICT')
        self.assertEqual(self.f.reconcile('b'),'UNKNOWN')

    def test_lost_ack_and_no_replay(self):
        p = self.f.prepare()
        self.assertEqual(self.f.apply('a',p,1,lose_ack=True),'UNKNOWN')
        self.assertEqual(self.f.apply('a',p,2),'RECONCILE')
        self.assertEqual(self.f.reconcile('a'),'VERIFIED')
        self.assertEqual(self.f.db.execute('SELECT value FROM items WHERE id="a"').fetchone(),(20,))

    def test_receipt_is_not_current_value(self):
        p = self.f.prepare()
        self.assertEqual(self.f.apply('a',p,1),'VERIFIED')
        with self.f.db:
            self.f.db.execute('UPDATE items SET version=3,value=99 WHERE id="a"')
        self.assertEqual(self.f.reconcile('a'),'UNKNOWN')
        self.assertEqual(self.f.apply('a',p,3),'RECONCILE')


if __name__ == '__main__':
    unittest.main()
