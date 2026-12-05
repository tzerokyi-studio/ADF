import sqlite3
import tempfile
from pathlib import Path
import unittest


class LeaseEpochProbe(unittest.TestCase):
    def test_expired_owner_cannot_overwrite_new_owner(self):
        with tempfile.TemporaryDirectory() as tmp:
            db = Path(tmp) / 'state.db'
            with sqlite3.connect(db) as a, sqlite3.connect(db) as b:
                a.execute('CREATE TABLE work (id INTEGER PRIMARY KEY, epoch INTEGER, value TEXT)')
                a.execute("INSERT INTO work VALUES (1, 1, 'initial')")
                a.commit()
                epoch_a = a.execute('SELECT epoch FROM work WHERE id=1').fetchone()[0]
                b.execute("UPDATE work SET epoch=2, value='new owner' WHERE id=1")
                b.commit()
                self.assertEqual(a.execute("UPDATE work SET value='old owner' WHERE id=1").rowcount, 1)
                a.commit()
                self.assertEqual(b.execute('SELECT value FROM work').fetchone()[0], 'old owner')
                b.execute("UPDATE work SET value='new owner' WHERE id=1")
                b.commit()
                self.assertEqual(a.execute("UPDATE work SET value='old owner' WHERE id=1 AND epoch=?", (epoch_a,)).rowcount, 0)
                a.commit()
                self.assertEqual(b.execute('SELECT epoch, value FROM work').fetchone(), (2, 'new owner'))

    def test_snapshot_read_is_not_current_state(self):
        with tempfile.TemporaryDirectory() as tmp:
            db = Path(tmp) / 'state.db'
            with sqlite3.connect(db) as a, sqlite3.connect(db) as b:
                a.execute('PRAGMA journal_mode=WAL').fetchone()
                a.execute('CREATE TABLE work (id INTEGER PRIMARY KEY)')
                a.commit()
                a.execute('BEGIN')
                self.assertEqual(a.execute('SELECT COUNT(*) FROM work').fetchone()[0], 0)
                b.execute('INSERT INTO work VALUES (1)')
                b.commit()
                self.assertEqual(a.execute('SELECT COUNT(*) FROM work').fetchone()[0], 0)
                a.rollback()
                self.assertEqual(a.execute('SELECT COUNT(*) FROM work').fetchone()[0], 1)


if __name__ == '__main__':
    unittest.main(verbosity=2)
