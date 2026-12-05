import tempfile
import unittest
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from content_cache import reuse


class CacheTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name) / 'derived'
        self.calls = 0

    def compute(self, source):
        self.calls += 1
        return source[::-1]

    def get(self, source=b'abc', recipe='reverse:v1', variant=b'', **kw):
        return reuse(self.root, source, recipe, variant, self.compute, **kw)

    def test_content_and_context(self):
        p = Path(self.tmp.name) / 'before'
        p.write_bytes(b'abc')
        self.assertEqual(self.get(p.read_bytes()).status, 'miss-stored')
        p = p.rename(p.with_name('after'))
        self.assertEqual(self.get(p.read_bytes()).status, 'hit')
        self.assertEqual(self.calls, 1)
        for args in [(b'abd',), (b'abc', 'reverse:v2'), (b'abc', 'reverse:v1', b'new')]:
            self.assertEqual(self.get(*args).status, 'miss-stored')
        self.assertEqual(self.calls, 4)

    def test_corrupt_and_misplaced(self):
        self.get()
        entry = next(self.root.iterdir())
        entry.write_bytes(b'bad')
        self.assertEqual(self.get().status, 'miss-stored')
        self.get(b'def')
        other = next(p for p in self.root.iterdir() if p != entry)
        entry.write_bytes(other.read_bytes())
        self.assertEqual(self.get().value, b'cba')
        self.assertEqual(self.calls, 4)

    def test_bypass_and_limit(self):
        self.assertEqual(self.get(enabled=False).status, 'bypass')
        self.assertFalse(self.root.exists())
        self.assertEqual(self.get(max_result=2).status, 'miss-unstored')
        self.assertFalse(self.root.exists())
        self.get()
        self.assertEqual(self.get(max_result=2).status, 'miss-unstored')
        self.assertEqual(self.get().status, 'hit')

    def test_failure_not_cached(self):
        def fail(_):
            raise RuntimeError('provider failed')
        with self.assertRaises(RuntimeError):
            reuse(self.root, b'abc', 'reverse:v1', b'', fail)
        self.assertFalse(self.root.exists())
        self.root.write_text('not a directory')
        self.assertEqual(self.get().status, 'miss-unstored')

    def test_concurrent_atomic_publication(self):
        def read(_):
            return reuse(self.root, b'abc', 'large:v1', b'', lambda s: s * 20000)
        with ThreadPoolExecutor(max_workers=8) as pool:
            results = list(pool.map(read, range(40)))
        self.assertTrue(all(r.value == b'abc' * 20000 for r in results))
        self.assertEqual(len(list(self.root.iterdir())), 1)
        self.assertEqual(read(0).status, 'hit')


if __name__ == '__main__':
    unittest.main()
