import sqlite3
import threading
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory


class BackfillRaceTests(unittest.TestCase):
    def trial(self, guarded):
        with TemporaryDirectory() as tmp:
            path = Path(tmp) / 'db.sqlite'
            with sqlite3.connect(path) as db:
                db.execute('PRAGMA journal_mode=WAL')
                db.executescript('CREATE TABLE item(id INTEGER PRIMARY KEY, old TEXT, new TEXT, rev INTEGER);'
                                 "INSERT INTO item VALUES(1,'a',NULL,1);")
            captured, written = threading.Event(), threading.Event()
            errors, result = [], []

            def backfill():
                try:
                    with sqlite3.connect(path, timeout=2) as db:
                        old, rev = db.execute('SELECT old,rev FROM item WHERE id=1').fetchone()
                        captured.set()
                        if not written.wait(3):
                            raise TimeoutError('writer did not finish')
                        if guarded:
                            result.append(db.execute('UPDATE item SET new=? WHERE id=1 AND rev=?', (old, rev)).rowcount)
                            if result[-1] == 0:
                                result.append(db.execute('UPDATE item SET new=old WHERE id=1').rowcount)
                        else:
                            result.append(db.execute('UPDATE item SET new=? WHERE id=1', (old,)).rowcount)
                except Exception as exc:
                    errors.append(exc)
                    captured.set()

            def writer():
                try:
                    if not captured.wait(3):
                        raise TimeoutError('backfill did not capture')
                    with sqlite3.connect(path, timeout=2) as db:
                        db.execute("UPDATE item SET old='b',new='b',rev=rev+1 WHERE id=1")
                except Exception as exc:
                    errors.append(exc)
                finally:
                    written.set()

            threads = [threading.Thread(target=fn) for fn in (backfill, writer)]
            for thread in threads:
                thread.start()
            for thread in threads:
                thread.join(5)
                self.assertFalse(thread.is_alive())
            self.assertEqual(errors, [])
            with sqlite3.connect(path) as db:
                return result, db.execute('SELECT old,new,rev FROM item').fetchone()

    def test_stale_backfill_overwrites_new_value(self):
        self.assertEqual(self.trial(False), ([1], ('b','a',2)))

    def test_guard_and_retry_preserve_authoritative_value(self):
        self.assertEqual(self.trial(True), ([0,1], ('b','b',2)))

    def test_guard_accepts_unchanged_revision(self):
        with sqlite3.connect(':memory:') as db:
            db.executescript("CREATE TABLE item(old TEXT,new TEXT,rev INTEGER); INSERT INTO item VALUES('a',NULL,1);")
            self.assertEqual(db.execute('UPDATE item SET new=? WHERE rev=?', ('a',1)).rowcount, 1)
            self.assertEqual(db.execute('SELECT old,new,rev FROM item').fetchone(), ('a','a',1))
