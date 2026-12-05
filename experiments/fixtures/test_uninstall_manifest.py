import hashlib
import os
import stat
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory

from keyed_rows import compare_keyed_rows


def inventory(root):
    rows = []
    for p in sorted(root.iterdir()):
        st = p.lstat()
        if stat.S_ISREG(st.st_mode) and st.st_nlink == 1:
            rows.append((p.name, 'regular', hashlib.sha256(p.read_bytes()).digest()))
        else:
            rows.append((p.name, 'unsupported', None))
    return rows


class UninstallManifestTests(unittest.TestCase):
    def setUp(self):
        self.tmp = TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name) / 'app'
        self.root.mkdir()
        self.app = self.root / 'app.bin'
        self.config = self.root / 'config'
        self.app.write_bytes(b'installed')
        self.config.write_bytes(b'default')
        self.manifest = inventory(self.root)

    def eligible(self):
        current = inventory(self.root)
        delta = compare_keyed_rows(self.manifest, current)
        excluded = set(delta['missing'] + delta['changed'])
        return {key for key, kind, _ in self.manifest
                if kind == 'regular' and key not in excluded}, delta

    def test_unchanged(self):
        self.assertEqual(self.eligible()[0], {'app.bin', 'config'})

    def test_modified_and_user_added(self):
        self.config.write_bytes(b'custom!')
        (self.root / 'notes').write_bytes(b'user')
        eligible, delta = self.eligible()
        self.assertEqual(eligible, {'app.bin'})
        self.assertEqual(delta['changed'], ['config'])
        self.assertEqual(delta['unexpected'], ['notes'])
        for name in eligible:
            (self.root / name).unlink()
        self.assertEqual(self.config.read_bytes(), b'custom!')
        self.assertEqual((self.root / 'notes').read_bytes(), b'user')

    def test_missing(self):
        self.app.unlink()
        eligible, delta = self.eligible()
        self.assertEqual(eligible, {'config'})
        self.assertEqual(delta['missing'], ['app.bin'])

    def test_symlink_replacement(self):
        outside = self.root.parent / 'outside'
        outside.write_bytes(b'installed')
        self.app.unlink()
        self.app.symlink_to(outside)
        self.assertEqual(self.eligible()[0], {'config'})
        self.assertEqual(outside.read_bytes(), b'installed')

    def test_hardlink_replacement(self):
        outside = self.root.parent / 'outside'
        outside.write_bytes(b'installed')
        self.app.unlink()
        os.link(outside, self.app)
        self.assertEqual(self.eligible()[0], {'config'})
        self.assertEqual(outside.read_bytes(), b'installed')

    def test_directory_replacement(self):
        self.app.unlink()
        self.app.mkdir()
        (self.app / 'user').write_bytes(b'keep')
        self.assertEqual(self.eligible()[0], {'config'})
        self.assertEqual((self.app / 'user').read_bytes(), b'keep')
