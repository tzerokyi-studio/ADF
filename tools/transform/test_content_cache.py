import sqlite3
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory

from content_cache import cache_key, cached_bytes, cached_observed_bytes


class ContentCacheTests(unittest.TestCase):
    def test_same_bytes_across_paths_and_semantic_invalidation(self):
        with TemporaryDirectory() as d:
            root = Path(d)
            a, b, db = root/'a.txt', root/'b.txt', root/'cache.db'
            a.write_bytes(b'abc')
            calls = []

            def transform(source, config):
                calls.append((source, config))
                return source.upper() + config

            def run(path, version='upper@1', config=b'!'):
                return cached_bytes(db, path.read_bytes(), version, config, transform)

            self.assertEqual(run(a), (b'ABC!', False))
            a.rename(b)
            self.assertEqual(run(b), (b'ABC!', True))
            self.assertEqual(len(calls), 1)
            self.assertEqual(run(b, config=b'?'), (b'ABC?', False))
            self.assertEqual(run(b, version='upper@2'), (b'ABC!', False))
            b.write_bytes(b'abd')
            self.assertEqual(run(b), (b'ABD!', False))
            self.assertEqual(len(calls), 4)

    def test_corrupted_row_recomputes_and_failed_transform_is_not_cached(self):
        with TemporaryDirectory() as d:
            db = Path(d)/'cache.db'
            key = cache_key(b'abc', 'copy@1', b'')
            def transform(s, c):
                return s
            self.assertEqual(cached_bytes(db,b'abc','copy@1',b'',transform),(b'abc',False))
            with sqlite3.connect(db) as conn:
                conn.execute('UPDATE results SET value=? WHERE key=?',(b'bad',key))
            self.assertEqual(cached_bytes(db,b'abc','copy@1',b'',transform),(b'abc',False))
            self.assertEqual(cached_bytes(db,b'abc','copy@1',b'',transform),(b'abc',True))
            def fail(s,c):
                raise RuntimeError('transform failed')
            with self.assertRaises(RuntimeError):
                cached_bytes(db,b'new','copy@1',b'',fail)
            self.assertEqual(cached_bytes(db,b'new','copy@1',b'',transform),(b'new',False))

    def test_bypass_and_storage_failure(self):
        with TemporaryDirectory() as d:
            db = Path(d)/'cache.db'
            self.assertEqual(cached_bytes(db,b'abc','copy@1',b'',lambda s,c:s,enabled=False),(b'abc',False))
            self.assertFalse(db.exists())
            with self.assertRaises(sqlite3.OperationalError):
                cached_bytes(Path(d)/'missing'/'cache.db',b'abc','copy@1',b'',lambda s,c:s)
            with self.assertRaises(ValueError):
                cache_key(b'abc','',b'')
            with self.assertRaises(TypeError):
                cache_key(bytearray(b'abc'),'copy@1',b'')


class ObservedContentCacheTests(unittest.TestCase):
    def setUp(self):
        self.tmp = TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.db = Path(self.tmp.name) / 'observed.db'
        self.calls = 0
        self.reads = []
        self.state = {'selector': b'a', 'a': b'one', 'b': b'two', 'noise': b'other'}

    def transform(self, source, config, read):
        self.calls += 1
        name = (read('selector') or b'a').decode('ascii')
        value = read(name)
        return source + config + (b'ABSENT' if value is None else value)

    def lookup(self, name):
        self.reads.append(name)
        return self.state.get(name)

    def run_cache(self, source=b'S:', config=b'!', version='read@1', **kw):
        return cached_observed_bytes(self.db, source, version, config,
                                     self.lookup, self.transform,
                                     **({'complete': True} | kw))

    def test_persistent_match_and_hidden_input(self):
        self.assertEqual(self.run_cache(), (b'S:!one', False))
        self.reads.clear()
        self.state['noise'] = b'changed'
        self.assertEqual(self.run_cache(), (b'S:!one', True))
        self.assertEqual(self.reads, ['selector', 'a'])
        self.assertEqual(self.calls, 1)
        self.state['a'] = b'changed'
        self.assertEqual(self.run_cache(), (b'S:!changed', False))
        self.state['a'] = b'one'
        self.assertEqual(self.run_cache(), (b'S:!one', True))
        self.assertEqual(self.calls, 2)

    def test_branch_absence_empty_and_identity(self):
        self.run_cache()
        self.state['selector'] = b'b'
        self.assertEqual(self.run_cache(), (b'S:!two', False))
        del self.state['b']
        self.assertEqual(self.run_cache(), (b'S:!ABSENT', False))
        self.state['b'] = b''
        self.assertEqual(self.run_cache(), (b'S:!', False))
        del self.state['b']
        self.assertEqual(self.run_cache(), (b'S:!ABSENT', True))
        for fields in ({'source': b'X:'}, {'version': 'read@2'}, {'config': b'?'}):
            self.assertFalse(self.run_cache(**fields)[1])

    def test_bypass_and_read_failure(self):
        self.assertFalse(self.run_cache(complete=False)[1])
        self.assertFalse(self.run_cache(enabled=False)[1])
        self.assertFalse(self.db.exists())
        self.run_cache()
        self.assertFalse(self.run_cache(complete=False)[1])
        def inaccessible(name):
            raise PermissionError(name)
        with self.assertRaises(PermissionError):
            cached_observed_bytes(self.db, b'S:', 'read@1', b'!', inaccessible,
                                  self.transform, complete=True)
        with sqlite3.connect(self.db) as db:
            self.assertEqual(db.execute('SELECT count(*) FROM observed_candidates').fetchone()[0], 1)

    def test_corrupt_footprint_or_output_recomputes(self):
        self.run_cache()
        with sqlite3.connect(self.db) as db:
            db.execute('UPDATE observed_candidates SET footprint=?', (b'[]',))
        self.assertEqual(self.run_cache(), (b'S:!one', False))
        with sqlite3.connect(self.db) as db:
            db.execute('UPDATE results SET value=?', (b'bad',))
        self.assertEqual(self.run_cache(), (b'S:!one', False))
        self.assertEqual(self.run_cache(), (b'S:!one', True))

    def test_bounded_candidates_do_not_touch_ordinary_cache(self):
        cached_bytes(self.db, b's', 'ordinary@1', b'', lambda s, c: s)
        for i in range(12):
            self.state['a'] = str(i).encode()
            self.assertEqual(self.run_cache(), (b'S:!' + self.state['a'], False))
        with sqlite3.connect(self.db) as db:
            self.assertEqual(db.execute('SELECT count(*) FROM observed_candidates').fetchone()[0], 8)
            self.assertEqual(db.execute('SELECT count(*) FROM results').fetchone()[0], 9)
        self.state['a'] = b'0'
        self.assertFalse(self.run_cache()[1])
        self.assertEqual(cached_bytes(self.db, b's', 'ordinary@1', b'', lambda s, c: b'wrong'),
                         (b's', True))

    def test_failed_publication_rolls_back_result_and_index(self):
        self.run_cache()
        with sqlite3.connect(self.db) as db:
            db.execute("CREATE TRIGGER refuse_insert BEFORE INSERT ON observed_candidates "
                       "BEGIN SELECT RAISE(ABORT, 'fixture failure'); END")
        self.state['a'] = b'new'
        with self.assertRaises(sqlite3.IntegrityError):
            self.run_cache()
        with sqlite3.connect(self.db) as db:
            self.assertEqual(db.execute('SELECT count(*) FROM results').fetchone()[0], 1)
            self.assertEqual(db.execute('SELECT count(*) FROM observed_candidates').fetchone()[0], 1)
            db.execute('DROP TRIGGER refuse_insert')
        self.assertEqual(self.run_cache(), (b'S:!new', False))

    def test_transform_failure_and_large_result_not_published(self):
        def fail(s, c, read):
            read('a')
            raise RuntimeError('fixture')
        with self.assertRaises(RuntimeError):
            cached_observed_bytes(self.db, b's', 'fail@1', b'', self.lookup, fail, complete=True)
        result = b'x' * (8 * 1024 * 1024 + 1)
        self.assertEqual(cached_observed_bytes(self.db, b's', 'big@1', b'', self.lookup,
                                              lambda s, c, r: result, complete=True), (result, False))
        with sqlite3.connect(self.db) as db:
            self.assertEqual(db.execute('SELECT count(*) FROM observed_candidates').fetchone()[0], 0)
            self.assertEqual(db.execute('SELECT count(*) FROM results').fetchone()[0], 0)

    def test_complete_snapshot_baseline_and_actual_file_reads(self):
        root = Path(self.tmp.name)
        (root / 'selector').write_bytes(b'a')
        (root / 'a').write_bytes(b'one')
        (root / 'noise').write_bytes(b'old')
        reads = []
        def read_file(name):
            reads.append(name)
            try:
                return (root / name).read_bytes()
            except FileNotFoundError:
                return None
        calls = []
        for noise in (b'old', b'new'):
            (root / 'noise').write_bytes(noise)
            baseline = cached_bytes(self.db, b'S:', 'full@1', noise,
                                    lambda s, c: calls.append(1) or b'S:!one')
            candidate = cached_observed_bytes(self.db, b'S:', 'files@1', b'!', read_file,
                                              self.transform, complete=True)
            self.assertEqual(baseline[0], candidate[0])
        self.assertEqual(len(calls), 2)
        self.assertEqual(self.calls, 1)
        self.assertNotIn('noise', reads)



class ObservedDiagnosticsTests(unittest.TestCase):
    def setUp(self):
        self.tmp = TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.db = Path(self.tmp.name) / 'cache.db'
        self.state = {'selector': b'a', 'a': b'one'}
        self.reads = []

    def run_cache(self, **kwargs):
        def read(name):
            self.reads.append(name)
            value = self.state.get(name)
            if isinstance(value, OSError):
                raise value
            return value
        def transform(source, config, read):
            value = read(read('selector').decode())
            return b'ABSENT' if value is None else value
        return cached_observed_bytes(self.db, b'S', 'diagnostic@1', b'', read,
                                     transform, **({'complete': True, 'diagnostics': True} | kwargs))

    def test_counts_and_no_extra_reads(self):
        value, hit, report = self.run_cache()
        self.assertEqual((value, hit), (b'one', False))
        self.assertEqual(report, dict(candidate_checks=0, invalid_metadata=0,
            validator_mismatches=0, unavailable_reads=0, invalid_output=0,
            broker_fetches=2, broker_bytes=4, compute_calls=1, evicted_records=0,
            status='published'))
        self.state['a'] = b'changed'
        self.reads.clear()
        value, hit, report = self.run_cache()
        self.assertEqual((value, hit), (b'changed', False))
        self.assertEqual(report['validator_mismatches'], 1)
        self.assertEqual(report['candidate_checks'], 1)
        self.assertEqual(report['broker_fetches'], 2)
        self.assertEqual(self.reads, ['selector', 'a'])
        self.state['a'] = b'one'
        self.reads.clear()
        value, hit, report = self.run_cache()
        self.assertEqual((value, hit), (b'one', True))
        self.assertEqual((report['candidate_checks'], report['validator_mismatches'],
                          report['compute_calls']), (2, 1, 0))
        recorded = self.reads[:]
        self.reads.clear()
        self.assertEqual(self.run_cache(diagnostics=False), (value, hit))
        self.assertEqual(self.reads, recorded)

    def test_shared_dependency_digest_computed_once_per_call(self):
        from unittest.mock import patch
        import content_cache
        self.run_cache()
        self.state['a'] = b'two'
        self.run_cache()
        self.state['a'] = b'one'
        with patch('content_cache._read_digest', wraps=content_cache._read_digest) as hashed:
            value, hit, report = self.run_cache()
            self.assertEqual((value,hit), (b'one',True))
            self.assertEqual(report['candidate_checks'],2)
            self.assertEqual(hashed.call_count,2)
        self.state['a'] = b'three'
        with patch('content_cache._read_digest', wraps=content_cache._read_digest) as hashed:
            value, hit, report = self.run_cache()
            self.assertEqual((value,hit), (b'three',False))
            self.assertEqual(hashed.call_count,2)

    def test_corrupt_and_absent(self):
        self.run_cache()
        with sqlite3.connect(self.db) as db:
            db.execute("UPDATE observed_candidates SET footprint=?", (b'invalid',))
        _, _, report = self.run_cache()
        self.assertEqual(report['invalid_metadata'], 1)
        self.assertEqual(report['validator_mismatches'], 0)
        with sqlite3.connect(self.db) as db:
            db.execute("DELETE FROM results")
        _, _, report = self.run_cache()
        self.assertEqual(report['invalid_output'], 1)
        del self.state['a']
        value, hit, report = self.run_cache()
        self.assertEqual((value, hit), (b'ABSENT', False))
        self.assertEqual(report['broker_bytes'], 1)
        self.assertEqual(self.run_cache()[2]['status'], 'hit')

    def test_unavailable_candidate_read_and_failure(self):
        self.run_cache()
        calls = []
        def read(name):
            calls.append(name)
            if name == 'a' and calls.count('a') == 1:
                raise OSError('temporary')
            return self.state.get(name)
        def transform(s, c, read):
            return read(read('selector').decode())
        value, hit, report = cached_observed_bytes(self.db, b'S', 'diagnostic@1', b'',
            read, transform, complete=True, diagnostics=True)
        self.assertEqual((value, hit), (b'one', False))
        self.assertEqual(report['unavailable_reads'], 1)
        self.assertEqual(report['broker_fetches'], 3)
        self.assertEqual(report['validator_mismatches'], 0)
        self.state['a'] = PermissionError('denied')
        with self.assertRaises(PermissionError):
            self.run_cache()
        with sqlite3.connect(self.db) as db:
            self.assertEqual(db.execute('SELECT count(*) FROM observed_candidates').fetchone()[0], 1)

    def test_bypass_limit_eviction_and_storage_failure(self):
        from unittest.mock import patch
        self.assertEqual(self.run_cache(enabled=False)[2]['status'], 'disabled')
        self.assertEqual(self.run_cache(complete=False)[2]['status'], 'incomplete')
        self.assertFalse(self.db.exists())
        with patch('content_cache._OBS_RESULT', 1):
            self.assertEqual(self.run_cache()[2]['status'], 'limit')
        with patch('content_cache._OBS_CANDIDATES', 1):
            self.run_cache()
            self.state['a'] = b'new'
            self.assertEqual(self.run_cache()[2]['evicted_records'], 1)
        self.db = self.db.parent / 'missing' / 'cache.db'
        with self.assertRaises(sqlite3.OperationalError):
            self.run_cache()
        with self.assertRaises(ValueError):
            self.run_cache(diagnostics=1)

if __name__ == '__main__':
    unittest.main()
