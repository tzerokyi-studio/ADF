import sqlite3
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory

from keyed_rows import compare_keyed_rows


class KnowledgeReplayTests(unittest.TestCase):
    def setUp(self):
        tmp = TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.source = sqlite3.connect(Path(tmp.name) / 'source.db')
        self.view = sqlite3.connect(Path(tmp.name) / 'view.db')
        for db in (self.source, self.view):
            self.addCleanup(db.close)
            db.execute('CREATE TABLE records(id TEXT PRIMARY KEY, rev INTEGER NOT NULL, body TEXT)')
        self.update(1, 'original')
        self.apply(self.current())

    def update(self, rev, body):
        with self.source:
            self.source.execute('INSERT OR REPLACE INTO records VALUES (?,?,?)', ('a', rev, body))

    def current(self):
        return self.source.execute('SELECT id,rev,body FROM records').fetchone()

    def apply(self, row):
        with self.view:
            prior = self.view.execute('SELECT rev,body FROM records WHERE id=?', (row[0],)).fetchone()
            if prior is not None and prior[0] == row[1] and prior[1] != row[2]:
                raise ValueError('conflicting revision')
            return self.view.execute('INSERT INTO records VALUES (?,?,?) '
                                     'ON CONFLICT(id) DO UPDATE SET rev=excluded.rev,body=excluded.body '
                                     'WHERE excluded.rev > records.rev', row).rowcount

    def diff(self):
        return compare_keyed_rows(self.source.execute('SELECT id,rev,body FROM records'),
                                  self.view.execute('SELECT id,rev,body FROM records'))

    def test_interrupted_sync_and_recovery(self):
        self.update(2, 'corrected')
        self.assertEqual(self.diff()['changed'], ['a'])
        self.assertEqual(self.apply(self.current()), 1)
        self.assertEqual(self.diff()['changed'], [])

    def test_late_revision_cannot_overwrite(self):
        stale = self.current()
        self.update(2, 'corrected')
        self.apply(self.current())
        self.assertEqual(self.apply(stale), 0)
        self.assertEqual(self.diff()['changed'], [])

    def test_tombstone_prevents_resurrection(self):
        stale = self.current()
        self.update(2, None)
        self.apply(self.current())
        self.assertEqual(self.apply(stale), 0)
        self.assertEqual(self.view.execute('SELECT body FROM records WHERE body IS NOT NULL').fetchall(), [])
        self.assertEqual(self.diff()['changed'], [])

    def test_removing_tombstone_breaks_replay_protection(self):
        stale = self.current()
        self.update(2, None)
        self.apply(self.current())
        with self.view:
            self.view.execute('DELETE FROM records')
        self.assertEqual(self.apply(stale), 1)
        self.assertEqual(self.diff()['changed'], ['a'])

    def test_identical_retry_and_conflicting_revision(self):
        self.assertEqual(self.apply(self.current()), 0)
        with self.assertRaisesRegex(ValueError, 'conflicting revision'):
            self.apply(('a', 1, 'different'))
        self.assertEqual(self.diff()['changed'], [])
