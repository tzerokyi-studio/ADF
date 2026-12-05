"""Compare three state-ownership designs under controlled transaction interleavings."""
import sqlite3
import tempfile
import unittest
from pathlib import Path


class Store:
    def __init__(self, path):
        self.db = sqlite3.connect(path, isolation_level=None)

    def close(self):
        self.db.close()

    def snapshot(self):
        return {k: (v, rev) for k, v, rev in self.db.execute(
            'SELECT key, value, revision FROM state')}

    def apply(self, design, seen, changes, reads=()):
        """One transaction per update; versions are fixture-local, not a library."""
        self.db.execute('BEGIN IMMEDIATE')
        try:
            current = self.snapshot()
            if design == 'whole-cas':
                valid = current == seen
            elif design == 'scoped-cas':
                valid = all(current[k][1] == seen[k][1] for k in set(reads) | changes.keys())
            elif design == 'overwrite':
                valid = True
            else:
                raise ValueError('unknown design')
            if not valid:
                self.db.execute('ROLLBACK')
                return False
            writes = ({k: v for k, (v, _) in seen.items()} | changes
                      if design == 'overwrite' else changes)
            for key, value in writes.items():
                self.db.execute('UPDATE state SET value=?, revision=revision+1 WHERE key=?',
                                (value, key))
            self.db.execute('COMMIT')
            return True
        except BaseException:
            self.db.execute('ROLLBACK')
            raise


class DesignSpaceTests(unittest.TestCase):
    def pair(self, name):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        path = Path(tmp.name) / (name + '.db')
        a, b = Store(path), Store(path)
        self.addCleanup(a.close)
        self.addCleanup(b.close)
        a.db.execute('CREATE TABLE state(key TEXT PRIMARY KEY, value INTEGER, revision INTEGER)')
        a.db.executemany('INSERT INTO state VALUES(?,?,0)', [('a', 1), ('b', 1)])
        return a, b

    def test_disjoint_updates(self):
        for design, accepted, final in [('overwrite', True, (1, 2)),
                ('whole-cas', False, (2, 1)), ('scoped-cas', True, (2, 2))]:
            with self.subTest(design=design):
                a, b = self.pair(design)
                sa, sb = a.snapshot(), b.snapshot()
                self.assertTrue(a.apply(design, sa, {'a': 2}))
                self.assertEqual(b.apply(design, sb, {'b': 2}), accepted)
                self.assertEqual(tuple(a.snapshot()[k][0] for k in ('a', 'b')), final)
                if design == 'whole-cas':
                    self.assertTrue(b.apply(design, b.snapshot(), {'b': 2}))
                    self.assertEqual(tuple(a.snapshot()[k][0] for k in ('a', 'b')), (2, 2))

    def test_same_key_conflict(self):
        for design in ('whole-cas', 'scoped-cas'):
            a, b = self.pair(design)
            sa, sb = a.snapshot(), b.snapshot()
            self.assertTrue(a.apply(design, sa, {'a': 2}))
            self.assertFalse(b.apply(design, sb, {'a': 3}))
            self.assertEqual(a.snapshot()['a'][0], 2)

    def test_cross_key_invariant_requires_read_dependencies(self):
        for design, reads, accepted in [('whole-cas', ('a', 'b'), False),
                ('scoped-cas', (), True), ('scoped-cas', ('a', 'b'), False)]:
            with self.subTest(design=design, reads=reads):
                a, b = self.pair(design)
                sa, sb = a.snapshot(), b.snapshot()
                self.assertEqual(sa['b'][0], 1)
                self.assertEqual(sb['a'][0], 1)
                self.assertTrue(a.apply(design, sa, {'a': 0}, reads))
                self.assertEqual(b.apply(design, sb, {'b': 0}, reads), accepted)
                self.assertEqual(sum(v for v, _ in a.snapshot().values()), 0 if accepted else 1)

    def test_revision_detects_change_then_restore(self):
        a, b = self.pair('scoped-cas')
        old = b.snapshot()
        self.assertTrue(a.apply('scoped-cas', a.snapshot(), {'a': 2}))
        self.assertTrue(a.apply('scoped-cas', a.snapshot(), {'a': 1}))
        self.assertEqual(a.snapshot()['a'][0], old['a'][0])
        self.assertFalse(b.apply('scoped-cas', old, {'a': 3}))

    def test_multi_key_conflict_is_atomic(self):
        a, b = self.pair('scoped-cas')
        old = b.snapshot()
        self.assertTrue(a.apply('scoped-cas', a.snapshot(), {'b': 3}))
        before = a.snapshot()
        self.assertFalse(b.apply('scoped-cas', old, {'a': 4, 'b': 4}))
        self.assertEqual(a.snapshot(), before)


if __name__ == '__main__':
    unittest.main(verbosity=2)
