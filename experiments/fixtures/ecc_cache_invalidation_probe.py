"""SQLite counterexamples for mutable tagged cache invalidation; not Redis proof."""
import sqlite3
import tempfile
import unittest
from pathlib import Path


class CacheInvalidationTests(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        path = Path(self.directory.name) / 'probe.sqlite'
        self.writer = sqlite3.connect(path)
        self.reader = sqlite3.connect(path)
        self.addCleanup(self.writer.close)
        self.addCleanup(self.reader.close)
        self.writer.executescript('''
            CREATE TABLE source(tag TEXT PRIMARY KEY, epoch INTEGER, value TEXT);
            CREATE TABLE cache(tag TEXT, key TEXT, epoch INTEGER, value TEXT,
                               PRIMARY KEY(tag, key));
            INSERT INTO source VALUES ('a', 1, 'old'), ('b', 1, 'other');
        ''')

    def load(self, tag):
        return self.reader.execute('SELECT epoch,value FROM source WHERE tag=?', (tag,)).fetchone()

    def fill(self, tag, key, snapshot):
        with self.reader:
            return self.reader.execute('''
                INSERT OR REPLACE INTO cache(tag,key,epoch,value)
                SELECT ?,?,?,? FROM source WHERE tag=? AND epoch=?
            ''', (tag, key, *snapshot, tag, snapshot[0])).rowcount

    def read(self, tag, key):
        return self.reader.execute('''
            SELECT c.value FROM cache c JOIN source s ON c.tag=s.tag AND c.epoch=s.epoch
            WHERE c.tag=? AND c.key=?
        ''', (tag, key)).fetchone()

    def invalidate(self, tag, value, fail=False):
        with self.writer:
            self.writer.execute('UPDATE source SET epoch=epoch+1,value=? WHERE tag=?', (value, tag))
            self.writer.execute('DELETE FROM cache WHERE tag=?', (tag,))
            if fail:
                raise RuntimeError('injected precommit error')

    def test_late_unconditional_refill_recreates_stale_row(self):
        snapshot = self.load('a')
        self.invalidate('a', 'new')
        with self.reader:
            self.reader.execute('INSERT INTO cache VALUES (?,?,?,?)', ('a', 'k', *snapshot))
        raw = self.reader.execute('SELECT value FROM cache WHERE tag=?', ('a',)).fetchone()
        self.assertEqual(raw, ('old',))
        self.assertIsNone(self.read('a', 'k'))

    def test_guarded_fill_rejects_stale_and_accepts_current(self):
        snapshot = self.load('a')
        self.invalidate('a', 'new')
        self.assertEqual(self.fill('a', 'k', snapshot), 0)
        self.assertEqual(self.fill('a', 'k', self.load('a')), 1)
        self.assertEqual(self.read('a', 'k'), ('new',))
        self.assertEqual(self.fill('a', 'k', snapshot), 0)
        self.assertEqual(self.read('a', 'k'), ('new',))

    def test_isolation_and_multiple_keys(self):
        for tag, key in [('a', 'one'), ('a', 'two'), ('b', 'one')]:
            self.assertEqual(self.fill(tag, key, self.load(tag)), 1)
        self.invalidate('a', 'new')
        self.assertIsNone(self.read('a', 'one'))
        self.assertIsNone(self.read('a', 'two'))
        self.assertEqual(self.read('b', 'one'), ('other',))

    def test_atomic_rollback(self):
        snapshot = self.load('a')
        self.fill('a', 'k', snapshot)
        with self.assertRaises(RuntimeError):
            self.invalidate('a', 'new', fail=True)
        self.assertEqual(self.load('a'), snapshot)
        self.assertEqual(self.read('a', 'k'), ('old',))

    def test_repeated_invalidation_does_not_reuse_epoch(self):
        snapshot = self.load('a')
        self.invalidate('a', 'new')
        self.invalidate('a', 'old')
        self.assertEqual(self.load('a'), (3, 'old'))
        self.assertEqual(self.fill('a', 'k', snapshot), 0)


if __name__ == '__main__':
    unittest.main()
