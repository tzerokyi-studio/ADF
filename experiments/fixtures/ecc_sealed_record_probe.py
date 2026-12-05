"""Synthetic SQLite record sealing and amendment counterexample, not clinical software."""
import sqlite3
import unittest


SCHEMA = """
PRAGMA foreign_keys=ON;
PRAGMA recursive_triggers=ON;
CREATE TABLE record(id TEXT PRIMARY KEY, scope TEXT NOT NULL, body TEXT NOT NULL,
                    sealed INTEGER NOT NULL CHECK(sealed IN (0,1)), UNIQUE(id,scope));
CREATE TABLE amendment(id TEXT PRIMARY KEY, parent TEXT NOT NULL, scope TEXT NOT NULL,
                       body TEXT NOT NULL, FOREIGN KEY(parent,scope) REFERENCES record(id,scope));
CREATE TABLE audit(id INTEGER PRIMARY KEY, action TEXT NOT NULL, subject TEXT NOT NULL);
CREATE TRIGGER freeze_update BEFORE UPDATE ON record WHEN OLD.sealed=1
BEGIN SELECT RAISE(ABORT,'sealed record'); END;
CREATE TRIGGER freeze_delete BEFORE DELETE ON record WHEN OLD.sealed=1
BEGIN SELECT RAISE(ABORT,'sealed record'); END;
CREATE TRIGGER sealed_parent BEFORE INSERT ON amendment
WHEN NOT EXISTS(SELECT 1 FROM record WHERE id=NEW.parent AND scope=NEW.scope AND sealed=1)
BEGIN SELECT RAISE(ABORT,'parent not sealed in scope'); END;
CREATE TRIGGER audit_seal AFTER UPDATE ON record WHEN OLD.sealed=0 AND NEW.sealed=1
BEGIN INSERT INTO audit(action,subject) VALUES('seal',NEW.id); END;
CREATE TRIGGER audit_amend AFTER INSERT ON amendment
BEGIN INSERT INTO audit(action,subject) VALUES('amend',NEW.id); END;
"""


class SealedRecordTests(unittest.TestCase):
    def setUp(self):
        self.db = sqlite3.connect(':memory:')
        self.addCleanup(self.db.close)
        self.db.executescript(SCHEMA)
        with self.db:
            self.db.executemany('INSERT INTO record VALUES(?,?,?,?)',
                                [('r1','A','original',0), ('r2','A','draft',0)])
            self.db.execute("UPDATE record SET sealed=1 WHERE id='r1'")

    def test_frozen_original_and_linked_readback(self):
        before = self.db.execute("SELECT * FROM record WHERE id='r1'").fetchone()
        with self.db:
            self.db.execute("INSERT INTO amendment VALUES('a1','r1','A','correction')")
        self.assertEqual(self.db.execute("SELECT * FROM record WHERE id='r1'").fetchone(), before)
        self.assertEqual(self.db.execute('SELECT parent,scope,body FROM amendment').fetchall(),
                         [('r1','A','correction')])
        self.assertEqual(self.db.execute('SELECT action,subject FROM audit ORDER BY id').fetchall(),
                         [('seal','r1'),('amend','a1')])

    def test_direct_mutations_and_replace_fail(self):
        for sql in ("UPDATE record SET body='changed' WHERE id='r1'",
                    "UPDATE record SET sealed=0 WHERE id='r1'",
                    "DELETE FROM record WHERE id='r1'",
                    "INSERT OR REPLACE INTO record VALUES('r1','A','changed',0)"):
            with self.subTest(sql=sql), self.assertRaises(sqlite3.IntegrityError):
                with self.db:
                    self.db.execute(sql)
        self.assertEqual(self.db.execute("SELECT body,sealed FROM record WHERE id='r1'").fetchone(),
                         ('original',1))
        with self.db:
            self.db.execute("UPDATE record SET body='edited' WHERE id='r2'")
        self.assertEqual(self.db.execute("SELECT body FROM record WHERE id='r2'").fetchone(), ('edited',))

    def test_wrong_scope_missing_and_unsealed_parent(self):
        for parent, scope in [('r1','B'),('missing','A'),('r2','A')]:
            with self.subTest(parent=parent,scope=scope), self.assertRaises(sqlite3.IntegrityError):
                with self.db:
                    self.db.execute("INSERT INTO amendment VALUES('a1',?,?,'correction')",(parent,scope))
        self.assertEqual(self.db.execute('SELECT count(*) FROM amendment').fetchone(), (0,))
        self.assertEqual(self.db.execute('SELECT action,subject FROM audit').fetchall(), [('seal','r1')])

    def test_amendment_and_audit_rollback_together(self):
        with self.assertRaises(RuntimeError):
            with self.db:
                self.db.execute("INSERT INTO amendment VALUES('a1','r1','A','correction')")
                raise RuntimeError('interrupted before commit')
        self.assertEqual(self.db.execute('SELECT count(*) FROM amendment').fetchone(), (0,))
        self.assertEqual(self.db.execute('SELECT action,subject FROM audit').fetchall(), [('seal','r1')])


if __name__ == '__main__':
    unittest.main()
