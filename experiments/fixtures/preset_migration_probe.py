import sqlite3
import unittest


class MigrationProbe(unittest.TestCase):
    def setUp(self):
        self.db = sqlite3.connect(':memory:')
        self.addCleanup(self.db.close)
        self.db.execute('CREATE TABLE item(id INTEGER PRIMARY KEY, old TEXT, new TEXT)')
        self.db.executemany('INSERT INTO item VALUES (?, ?, ?)', [(-1, 'a', None), (0, None, 'stale'), (1, 'b', 'stale')])
        self.db.commit()

    def mismatches(self):
        return self.db.execute('SELECT id FROM item WHERE old IS NOT new ORDER BY id').fetchall()

    def backfill(self, lo, hi):
        with self.db:
            self.db.execute('UPDATE item SET new=old WHERE id BETWEEN ? AND ? AND new IS NOT old', (lo, hi))

    def test_nonnull_is_not_parity_and_complete_keyspace(self):
        self.db.execute('UPDATE item SET new=old WHERE new IS NULL')
        self.assertEqual(self.mismatches(), [(0,), (1,)])
        self.backfill(-1, 0)
        self.backfill(1, 1)
        self.assertEqual(self.mismatches(), [])

    def test_old_writer_after_backfill_invalidates_cutover(self):
        self.backfill(-1, 1)
        with self.db:
            self.db.execute("UPDATE item SET old='later' WHERE id=1")
        self.assertEqual(self.mismatches(), [(1,)])
        self.backfill(-1, 1)
        self.assertEqual(self.mismatches(), [])

    def test_failed_batch_can_retry(self):
        with self.assertRaises(RuntimeError):
            with self.db:
                self.db.execute('UPDATE item SET new=old WHERE id BETWEEN -1 AND 0')
                raise RuntimeError('interrupt')
        self.assertEqual(self.mismatches(), [(-1,), (0,), (1,)])
        self.backfill(-1, 0)
        self.backfill(-1, 0)
        self.assertEqual(self.mismatches(), [(1,)])

    def test_staged_rename_preserves_new_authority(self):
        with self.db:
            self.db.execute("UPDATE item SET old='live', new='live' WHERE id=1")
        self.backfill(-1, 0)
        self.backfill(1, 1)
        self.assertEqual(self.mismatches(), [])
        with self.db:
            self.db.execute("UPDATE item SET old='both', new='both' WHERE id=1")
        self.assertEqual(self.mismatches(), [])
        self.assertEqual(self.db.execute('SELECT old FROM item WHERE id=1').fetchone()[0], 'both')
        with self.db:
            self.db.execute("UPDATE item SET new='final' WHERE id=1")
            self.db.execute('ALTER TABLE item DROP COLUMN old')
        self.assertEqual(self.db.execute('SELECT id,new FROM item ORDER BY id').fetchall(), [(-1, 'a'), (0, None), (1, 'final')])

    def test_stale_direction_after_authority_transfer(self):
        self.backfill(-1, 1)
        with self.db:
            self.db.execute("UPDATE item SET new='new-authority' WHERE id=1")
        self.assertEqual(self.mismatches(), [(1,)])
        self.backfill(1, 1)
        self.assertEqual(self.mismatches(), [])
        self.assertEqual(self.db.execute('SELECT new FROM item WHERE id=1').fetchone()[0], 'b')


if __name__ == '__main__':
    unittest.main(verbosity=2)
