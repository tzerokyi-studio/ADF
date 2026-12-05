import sqlite3
import tempfile
from pathlib import Path
import unittest
from contextlib import closing


class CommitDeliveryProbe(unittest.TestCase):
    def test_commit_without_delivery_receipt(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / 'state.db'
            with closing(sqlite3.connect(path)) as db:
                db.execute('CREATE TABLE work (id INTEGER PRIMARY KEY)')
                db.execute('CREATE TABLE pending (id INTEGER PRIMARY KEY)')
                db.commit()
                db.execute('INSERT INTO work VALUES (1)')
                db.commit()
                self.assertEqual(db.execute('SELECT COUNT(*) FROM work').fetchone()[0], 1)
                self.assertEqual(db.execute('SELECT COUNT(*) FROM pending').fetchone()[0], 0)
                with db:
                    db.execute('INSERT INTO work VALUES (2)')
                    db.execute('INSERT INTO pending VALUES (2)')
            with closing(sqlite3.connect(path)) as reopened:
                self.assertEqual(reopened.execute('SELECT id FROM pending').fetchall(), [(2,)])
                self.assertEqual(reopened.execute('SELECT id FROM work ORDER BY id').fetchall(), [(1,), (2,)])

    def test_replayed_delivery_requires_receiver_deduplication(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / 'receiver.db'
            with closing(sqlite3.connect(path)) as db:
                db.execute('CREATE TABLE effects (id INTEGER PRIMARY KEY, total INTEGER)')
                db.execute('INSERT INTO effects VALUES (1, 0)')
                db.execute('CREATE TABLE received (key TEXT PRIMARY KEY)')
                db.commit()
                for _ in range(2):
                    with db:
                        db.execute('UPDATE effects SET total=total+1 WHERE id=1')
                self.assertEqual(db.execute('SELECT total FROM effects').fetchone()[0], 2)
                with db:
                    db.execute('UPDATE effects SET total=0 WHERE id=1')
                for _ in range(2):
                    with db:
                        inserted = db.execute('INSERT OR IGNORE INTO received VALUES (?)', ('work-1',)).rowcount
                        if inserted:
                            db.execute('UPDATE effects SET total=total+1 WHERE id=1')
                self.assertEqual(db.execute('SELECT total FROM effects').fetchone()[0], 1)
                self.assertEqual(db.execute('SELECT COUNT(*) FROM received').fetchone()[0], 1)


if __name__ == '__main__':
    unittest.main(verbosity=2)
