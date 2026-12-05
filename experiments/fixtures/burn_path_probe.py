"""Local SQLite reservation experiment; no provider calls or billing mutations."""
import sqlite3
import tempfile
import threading
import unittest
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path


def initialize(path):
    with sqlite3.connect(path) as db:
        db.executescript('CREATE TABLE budget(n INT NOT NULL); INSERT INTO budget VALUES(10);'
                         'CREATE TABLE jobs(id TEXT PRIMARY KEY, amount INT, state TEXT);')


def reserve(path, key, amount, barrier, atomic):
    with sqlite3.connect(path, timeout=10) as db:
        if not atomic:
            remaining = db.execute('SELECT n FROM budget').fetchone()[0]
            barrier.wait(timeout=10)
            if remaining < amount:
                return 'DENIED'
            with db:
                db.execute('UPDATE budget SET n=n-?', (amount,))
                db.execute('INSERT INTO jobs VALUES(?,?,?)', (key, amount, 'reserved'))
            return 'RESERVED'
        barrier.wait(timeout=10)
        db.execute('BEGIN IMMEDIATE')
        old = db.execute('SELECT amount,state FROM jobs WHERE id=?', (key,)).fetchone()
        if old:
            return 'EXISTS' if old[0] == amount else 'CONFLICT'
        if not db.execute('UPDATE budget SET n=n-? WHERE n>=?', (amount, amount)).rowcount:
            return 'DENIED'
        db.execute('INSERT INTO jobs VALUES(?,?,?)', (key, amount, 'reserved'))
        return 'RESERVED'


def run_pair(path, keys, atomic):
    barrier = threading.Barrier(2)
    with ThreadPoolExecutor(max_workers=2) as pool:
        futures = [pool.submit(reserve, path, key, 7, barrier, atomic) for key in keys]
        return sorted(f.result(timeout=15) for f in futures)


def observe(path):
    with sqlite3.connect(path) as db:
        return db.execute('SELECT n FROM budget').fetchone()[0], db.execute('SELECT count(*) FROM jobs').fetchone()[0]


class Probe(unittest.TestCase):
    def test_check_then_charge_race(self):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d)/'race.db'; initialize(p)
            self.assertEqual(run_pair(p, ('one','two'), False), ['RESERVED','RESERVED'])
            self.assertEqual(observe(p), (-4, 2))

    def test_atomic_reservation(self):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d)/'safe.db'; initialize(p)
            self.assertEqual(run_pair(p, ('one','two'), True), ['DENIED','RESERVED'])
            self.assertEqual(observe(p), (3, 1))

    def test_same_effect_concurrent_ingress(self):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d)/'dedup.db'; initialize(p)
            self.assertEqual(run_pair(p, ('one','one'), True), ['EXISTS','RESERVED'])
            self.assertEqual(observe(p), (3, 1))

    def test_spent_without_result_stays_reserved(self):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d)/'unknown.db'; initialize(p)
            self.assertEqual(reserve(p,'one',7,threading.Barrier(1),True), 'RESERVED')
            with sqlite3.connect(p) as db:
                db.execute("UPDATE jobs SET state='unknown' WHERE id='one'")
            self.assertEqual(reserve(p,'one',7,threading.Barrier(1),True), 'EXISTS')
            self.assertEqual(reserve(p,'two',7,threading.Barrier(1),True), 'DENIED')
            self.assertEqual(observe(p), (3, 1))
            self.assertEqual(reserve(p,'one',6,threading.Barrier(1),True), 'CONFLICT')


if __name__ == '__main__':
    unittest.main()
