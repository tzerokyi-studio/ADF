"""Bounded ABFS-inspired experiment, not a cache/trace provider or a gate."""
import json
from pathlib import Path
import sqlite3
import sys
from tempfile import TemporaryDirectory
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'tools' / 'transform'))
from content_cache import cached_bytes, cache_key


def work(source, read):
    name = read('selector') or b'default'
    extra = read(name.decode('ascii')) or b''
    return source.upper() + extra


def variant(snapshot, paths):
    return json.dumps([[p, None if p not in snapshot else snapshot[p].hex()]
                       for p in sorted(paths)], separators=(',', ':')).encode()


def direct(source, snapshot):
    return work(source, snapshot.get)


class Probe:
    def __init__(self, db):
        self.db = db
        self.receipts = {}
        self.calls = 0

    def run(self, source, snapshot, recipe='probe@1', *, complete=True):
        def execute():
            self.calls += 1
            reads = set()

            def read(path):
                reads.add(path)
                return snapshot.get(path)

            return work(source, read), reads

        if not complete:
            value, _ = execute()
            return value, 'bypass'
        candidates = self.receipts.setdefault((source, recipe), [])
        for paths, saved in candidates:
            current = variant(snapshot, paths)
            if current != saved:
                continue
            def repair(s, c):
                value, actual = execute()
                if actual != paths:
                    raise ValueError('dependency coverage changed')
                return value

            value, hit = cached_bytes(self.db, source, recipe, current, repair)
            return value, 'hit' if hit else 'recomputed'
        value, paths = execute()
        current = variant(snapshot, paths)
        result, hit = cached_bytes(self.db, source, recipe, current,
                                   lambda s, c: value)
        if result != value:
            raise ValueError('determinism conflict')
        candidates.append((paths, current))
        return result, 'executed'


class ReuseProbeTests(unittest.TestCase):
    def setUp(self):
        self.tmp = TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.db = Path(self.tmp.name) / 'cache.db'
        self.p = Probe(self.db)
        self.base = {'selector': b'a', 'a': b'1', 'b': b'2', 'noise': b'x'}

    def check(self, snapshot, status, *, source=b'src', recipe='probe@1', complete=True):
        self.assertEqual(self.p.run(source, snapshot, recipe, complete=complete),
                         (direct(source, snapshot), status))

    def test_same_and_unrelated(self):
        self.check(self.base, 'executed')
        self.check(self.base, 'hit')
        self.check(dict(self.base, noise=b'y'), 'hit')
        self.assertEqual(self.p.calls, 1)

    def test_hidden_dependency_and_old_candidate(self):
        self.check(self.base, 'executed')
        self.check(dict(self.base, a=b'3'), 'executed')
        self.check(self.base, 'hit')
        self.assertEqual(self.p.calls, 2)

    def test_branch_switch(self):
        self.check(self.base, 'executed')
        self.check(dict(self.base, selector=b'b'), 'executed')
        self.check(dict(self.base, selector=b'b', a=b'changed'), 'hit')

    def test_absence_and_empty_are_distinct(self):
        absent = {'selector': b'a'}
        self.check(absent, 'executed')
        self.check(dict(absent, a=b''), 'executed')
        self.check(dict(absent, a=b'new'), 'executed')
        self.check(absent, 'hit')

    def test_version_and_source(self):
        self.check(self.base, 'executed')
        self.check(self.base, 'executed', recipe='probe@2')
        self.check(self.base, 'executed', source=b'other')

    def test_incomplete_bypasses_even_existing_hit(self):
        self.check(self.base, 'executed')
        self.check(self.base, 'bypass', complete=False)
        self.assertEqual(self.p.calls, 2)

    def test_corruption_recomputes(self):
        self.check(self.base, 'executed')
        paths, saved = self.p.receipts[(b'src', 'probe@1')][0]
        key = cache_key(b'src', 'probe@1', saved)
        with sqlite3.connect(self.db) as db:
            db.execute('UPDATE results SET value=? WHERE key=?', (b'bad', key))
        self.check(self.base, 'recomputed')
        self.check(self.base, 'hit')

    def test_full_snapshot_baseline_overinvalidates(self):
        calls = []
        for s in (self.base, dict(self.base, noise=b'y')):
            config = variant(s, s)
            value, hit = cached_bytes(self.db, b'src', 'full@1', config,
                                      lambda src, cfg: calls.append(1) or direct(src, s))
            self.assertEqual(value, direct(b'src', s))
            self.assertFalse(hit)
        self.assertEqual(len(calls), 2)
        self.check(self.base, 'executed')
        self.check(dict(self.base, noise=b'y'), 'hit')
        self.assertEqual(self.p.calls, 1)


if __name__ == '__main__':
    unittest.main(verbosity=2)
