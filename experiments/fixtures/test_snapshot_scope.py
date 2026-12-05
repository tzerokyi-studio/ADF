import sqlite3
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory

from keyed_rows import compare_keyed_rows


class SnapshotScopeTests(unittest.TestCase):
    def setUp(self):
        self.tmp = TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        path = Path(self.tmp.name) / 'state.db'
        self.reader = sqlite3.connect(path, isolation_level=None)
        self.addCleanup(self.reader.close)
        self.writer = sqlite3.connect(path, isolation_level=None)
        self.addCleanup(self.writer.close)
        self.assertEqual(self.writer.execute('PRAGMA journal_mode=WAL').fetchone()[0], 'wal')
        self.writer.executescript('CREATE TABLE stock(n INTEGER); CREATE TABLE reserved(n INTEGER);'
                                  'INSERT INTO stock VALUES(10); INSERT INTO reserved VALUES(0);')

    def move(self):
        self.writer.execute('BEGIN IMMEDIATE')
        self.writer.execute('UPDATE stock SET n=7')
        self.writer.execute('UPDATE reserved SET n=3')
        self.writer.execute('COMMIT')

    def read_stock(self):
        return ('stock', self.reader.execute('SELECT n FROM stock').fetchone()[0])

    def read_reserved(self):
        return ('reserved', self.reader.execute('SELECT n FROM reserved').fetchone()[0])

    def test_independent_reads_mix_committed_snapshots(self):
        before = self.read_stock()
        self.move()
        observed = [before, self.read_reserved()]
        self.assertEqual(observed, [('stock', 10), ('reserved', 3)])
        for reference in ([('stock', 10), ('reserved', 0)], [('stock', 7), ('reserved', 3)]):
            result = compare_keyed_rows(reference, observed)
            self.assertEqual(result['expected_count'], result['observed_count'])
            self.assertTrue(result['changed'])

    def test_read_transaction_pins_snapshot_after_first_read(self):
        self.reader.execute('BEGIN')
        before = self.read_stock()
        self.move()
        self.assertEqual([before, self.read_reserved()], [('stock', 10), ('reserved', 0)])
        self.reader.execute('COMMIT')
        result = compare_keyed_rows([('stock', 7), ('reserved', 3)],
                                    [self.read_stock(), self.read_reserved()])
        self.assertFalse(result['changed'] or result['missing'] or result['unexpected'])

    def test_begin_alone_does_not_pin_deferred_read(self):
        self.reader.execute('BEGIN')
        self.move()
        self.assertEqual([self.read_stock(), self.read_reserved()], [('stock', 7), ('reserved', 3)])
        self.reader.execute('COMMIT')

    def test_one_statement_consistent_projection(self):
        self.move()
        self.assertEqual(self.reader.execute('SELECT stock.n + reserved.n FROM stock, reserved').fetchone(), (10,))

    def test_rollback_and_reopen_snapshot(self):
        self.reader.execute('BEGIN')
        self.assertEqual(self.read_stock(), ('stock', 10))
        self.move()
        self.assertEqual(self.read_reserved(), ('reserved', 0))
        self.reader.execute('ROLLBACK')
        self.assertEqual(self.read_reserved(), ('reserved', 3))
