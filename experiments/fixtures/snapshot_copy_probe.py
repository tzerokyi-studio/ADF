import shutil
import sqlite3
import tempfile
import unittest
from pathlib import Path


class SnapshotCopyProbe(unittest.TestCase):
    def test_main_file_copy_can_omit_committed_wal_state(self):
        with tempfile.TemporaryDirectory() as root:
            root = Path(root)
            source = root / 'source.db'
            writer = sqlite3.connect(source)
            try:
                self.assertEqual(writer.execute('PRAGMA journal_mode=WAL').fetchone()[0], 'wal')
                writer.execute('PRAGMA wal_autocheckpoint=0')
                writer.execute('CREATE TABLE items (id INTEGER PRIMARY KEY)')
                writer.commit()
                writer.execute('PRAGMA wal_checkpoint(TRUNCATE)').fetchall()
                writer.execute('INSERT INTO items VALUES (1)')
                writer.commit()
                self.assertEqual(writer.execute('SELECT count(*) FROM items').fetchone()[0], 1)
                raw = root / 'raw.db'
                shutil.copyfile(source, raw)
                copied = sqlite3.connect(raw)
                try:
                    self.assertEqual(copied.execute('SELECT count(*) FROM items').fetchone()[0], 0)
                finally:
                    copied.close()
                snapshot = sqlite3.connect(root / 'snapshot.db')
                try:
                    writer.backup(snapshot)
                    self.assertEqual(snapshot.execute('SELECT count(*) FROM items').fetchone()[0], 1)
                finally:
                    snapshot.close()
            finally:
                writer.close()


if __name__ == '__main__':
    unittest.main(verbosity=2)
