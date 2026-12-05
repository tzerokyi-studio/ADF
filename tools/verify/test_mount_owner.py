import itertools
import unittest
from mount_owner import assess


class MountTests(unittest.TestCase):
    def check(self, mounts, queries):
        return assess(mounts, queries, complete=True)

    def test_nested_mount_overrides_readonly_parent(self):
        mounts = [['/', 'image', False], ['/app', 'host', False], ['/app/node_modules', 'deps', True]]
        result = self.check(mounts, [['/app/main.js', 'host', False], ['/app/node_modules/x', 'deps', True]])
        self.assertEqual(result['status'], 'PASS')
        self.assertEqual(self.check(mounts, [['/app/main.js', 'host', True]])['status'], 'FAIL')

    def test_component_boundary(self):
        mounts = [['/', 'image', True], ['/app', 'host', False]]
        self.assertEqual(self.check(mounts, [['/apple/x', 'image', True]])['status'], 'PASS')
        self.assertEqual(self.check(mounts, [['/app', 'image', True]])['status'], 'FAIL')

    def test_order_independence(self):
        mounts = [['/', 'image', False], ['/a', 'host', True], ['/a/b', 'nested', False]]
        for rows in itertools.permutations(mounts):
            self.assertEqual(self.check(list(rows), [['/a/b/c', 'nested', False]])['status'], 'PASS')

    def test_unknown(self):
        for mounts in ([], [['/', 'a', True], ['/', 'b', False]], [['/', 'a', 1]], [['/', 'a', True], ['/x', 'a', True]]):
            self.assertEqual(self.check(mounts, [])['status'], 'UNKNOWN')
        for target in ('relative', '/a/../b', '/a//b', '/a/', '/a/./b'):
            self.assertEqual(self.check([['/', 'a', True]], [[target, 'a', False]])['status'], 'UNKNOWN')
        self.assertEqual(assess([['/', 'a', True]], [], complete=False)['status'], 'UNKNOWN')

    def test_finite_oracle(self):
        paths = ['/a', '/a/b', '/ab', '/ab/c']
        queries = ['/', '/a', '/a/b', '/a/b/x', '/ab', '/ab/c', '/abc']
        for modes in itertools.product((None, False, True), repeat=4):
            mounts = [['/', 'root', False]] + [[p, p, mode] for p, mode in zip(paths, modes) if mode is not None]
            for target in queries:
                candidates = [row for row in mounts if row[0] == '/' or target == row[0] or target.startswith(row[0] + '/')]
                _, ident, writable = max(candidates, key=lambda row: len(row[0]))
                for needs_write in (False, True):
                    result = self.check(mounts, [[target, ident, needs_write]])
                    self.assertEqual(result['status'] == 'PASS', not needs_write or writable)
                    self.assertEqual(result['results'][0]['owner'], ident)


if __name__ == '__main__':
    unittest.main()
