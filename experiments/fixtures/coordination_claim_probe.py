import sqlite3
import tempfile
import unittest
from pathlib import Path


class CoordinationProbe(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        path = Path(self.tmp.name) / 'state.db'
        self.a = sqlite3.connect(path, isolation_level=None)
        self.b = sqlite3.connect(path, isolation_level=None)
        self.addCleanup(self.a.close)
        self.addCleanup(self.b.close)
        self.a.execute('CREATE TABLE work (id INTEGER PRIMARY KEY, owner TEXT, version INTEGER NOT NULL, closed INTEGER, accepted INTEGER)')
        self.a.execute('INSERT INTO work VALUES (1, NULL, 0, 0, 0)')

    def test_unconditional_claim_overwrites(self):
        for conn in (self.a, self.b):
            self.assertEqual(conn.execute('SELECT owner, version FROM work WHERE id=1').fetchone(), (None, 0))
        for conn, owner in ((self.a, 'a'), (self.b, 'b')):
            self.assertEqual(conn.execute('UPDATE work SET owner=?,version=version+1 WHERE id=1', (owner,)).rowcount, 1)
        self.assertEqual(self.a.execute('SELECT owner FROM work').fetchone(), ('b',))

    def test_conditional_claim_rejects_stale_owner(self):
        versions = [conn.execute('SELECT version FROM work WHERE id=1').fetchone()[0] for conn in (self.a, self.b)]
        outcomes = [conn.execute('UPDATE work SET owner=?,version=version+1 WHERE id=1 AND owner IS NULL AND version=?', (owner, version)).rowcount
                    for conn, owner, version in zip((self.a, self.b), ('a', 'b'), versions)]
        self.assertEqual(outcomes, [1, 0])
        self.assertEqual(self.b.execute('SELECT owner,version FROM work').fetchone(), ('a', 1))

    def test_closed_dependency_is_not_accepted(self):
        self.a.execute('UPDATE work SET closed=1,accepted=0 WHERE id=1')
        closed, accepted = self.b.execute('SELECT closed,accepted FROM work').fetchone()
        self.assertTrue(closed)
        self.assertFalse(accepted)

    def test_dependency_resolution_does_not_remove_review_block(self):
        blockers = {'dependency', 'review'}
        blockers.discard('dependency')
        self.assertEqual(blockers, {'review'})
        self.assertFalse(not blockers)


if __name__ == '__main__':
    unittest.main(verbosity=2)
