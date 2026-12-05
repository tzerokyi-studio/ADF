import sqlite3
import sys
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'tools' / 'verify'))
from effect_receipts import assess


class DbBoundaryTests(unittest.TestCase):
    def test_resource_fence_rejects_stale_owner(self):
        with TemporaryDirectory() as d:
            a = sqlite3.connect(Path(d)/'jobs.db')
            b = sqlite3.connect(Path(d)/'jobs.db')
            try:
                with a:
                    a.execute('CREATE TABLE job(id TEXT PRIMARY KEY, epoch INT, result TEXT)')
                    a.execute("INSERT INTO job VALUES('j',1,NULL)")
                old_epoch = a.execute("SELECT epoch FROM job WHERE id='j'").fetchone()[0]
                with b:
                    b.execute("UPDATE job SET epoch=2 WHERE id='j'")
                    b.execute("UPDATE job SET result='new' WHERE id='j' AND epoch=2")
                with a:
                    stale = a.execute("UPDATE job SET result='old' WHERE id='j' AND epoch=?", (old_epoch,))
                    self.assertEqual(stale.rowcount, 0)
                self.assertEqual(b.execute("SELECT result FROM job").fetchone(), ('new',))
                with a:
                    a.execute("UPDATE job SET result='old' WHERE id='j'")
                self.assertEqual(b.execute("SELECT result FROM job").fetchone(), ('old',))
            finally:
                a.close(); b.close()

    def test_redelivery_receipt_and_effect_same_transaction(self):
        with sqlite3.connect(':memory:') as db:
            db.executescript('CREATE TABLE receipt(id TEXT PRIMARY KEY); CREATE TABLE total(n INT); INSERT INTO total VALUES(0); CREATE TABLE committed_effect(id INTEGER PRIMARY KEY, operation TEXT NOT NULL, payload TEXT NOT NULL);')
            def apply(event, interrupt=False):
                with db:
                    inserted = db.execute('INSERT INTO receipt VALUES(?) ON CONFLICT(id) DO NOTHING', (event,)).rowcount
                    if inserted:
                        db.execute('UPDATE total SET n=n+1')
                        db.execute('INSERT INTO committed_effect(operation,payload) VALUES(?,?)', (event,'increment:1'))
                    if interrupt:
                        raise RuntimeError('before commit')
            with self.assertRaises(RuntimeError):
                apply('first', True)
            self.assertEqual(db.execute('SELECT count(*) FROM receipt').fetchone(), (0,))
            self.assertEqual(db.execute('SELECT n FROM total').fetchone(), (0,))
            apply('first')
            apply('first')
            self.assertEqual(db.execute('SELECT n FROM total').fetchone(), (1,))
            self.assertEqual(db.execute('SELECT count(*) FROM receipt').fetchone(), (1,))
            expected = {'first':'increment:1'}
            def observe():
                return [(op, str(effect), payload) for op, effect, payload in
                        db.execute('SELECT operation,id,payload FROM committed_effect')]
            actual = observe()
            self.assertEqual(assess(expected, actual, complete=True)['verdict'], 'PASS')
            self.assertEqual(assess(expected, actual + actual, complete=True)['verdict'], 'PASS')
            self.assertEqual(assess(expected, [], complete=False)['verdict'], 'UNKNOWN')
            with db:
                db.execute('INSERT INTO committed_effect(operation,payload) VALUES(?,?)',
                           ('first','increment:1'))
                db.execute('UPDATE total SET n=n+1')
            self.assertEqual(assess(expected, observe(), complete=False)['verdict'], 'FAIL')

    def test_versioned_aggregation_is_not_raw_append_total(self):
        with sqlite3.connect(':memory:') as db:
            db.execute('CREATE TABLE events(id TEXT, version INT, amount INT, UNIQUE(id,version))')
            db.executemany('INSERT INTO events VALUES(?,?,?)',[('a',2,7),('b',1,3),('a',1,5)])
            self.assertEqual(db.execute('SELECT sum(amount) FROM events').fetchone(), (15,))
            self.assertEqual(db.execute('SELECT sum(amount) FROM (SELECT amount,row_number() OVER(PARTITION BY id ORDER BY version DESC) AS rank FROM events) WHERE rank=1').fetchone(), (10,))
            with self.assertRaises(sqlite3.IntegrityError):
                db.execute("INSERT INTO events VALUES('a',2,9)")


if __name__ == '__main__':
    unittest.main()
