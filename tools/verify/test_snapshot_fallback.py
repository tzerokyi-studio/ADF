import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

from git_delta import observe_snapshots, observe_typed_snapshots
from source_anchor import check_digest


class SnapshotFallbackTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.base, self.target = Path(tmp.name) / 'base', Path(tmp.name) / 'target'
        self.base.mkdir()
        (self.base / 'old.rs').write_text('fn main() {}\n')
        (self.base / 'api.py').write_text('def api():\n    return 1\n')
        shutil.copytree(self.base, self.target)
        self.digest = hashlib.sha256((self.base / 'api.py').read_bytes()).hexdigest()

    def test_deleted_history(self):
        subprocess.run(['git', 'init', '-q', str(self.target)], check=True)
        before = observe_snapshots(self.base, self.target)
        shutil.rmtree(self.target / '.git')
        self.assertEqual(before, observe_snapshots(self.base, self.target))
        self.assertEqual(before['changed_paths'], [])
        self.assertEqual(before['base'], before['revision'])
        self.assertEqual(check_digest(self.target, self.digest, 'api.py', 1, 2)['verdict'], 'PASS')

    def test_rename_and_change(self):
        (self.target / 'old.rs').rename(self.target / 'new.txt')
        (self.target / 'api.py').write_text('def api():\n    return 2\n')
        result = observe_snapshots(self.base, self.target)
        self.assertEqual(result['changed_paths'], ['api.py', 'new.txt', 'old.rs'])
        self.assertNotEqual(result['revision'], result['base'])
        self.assertEqual(check_digest(self.target, self.digest, 'api.py', 1, 1)['verdict'], 'FAIL')

    def test_missing_or_invalid_baseline(self):
        with self.assertRaises(OSError):
            observe_snapshots(self.base / 'missing', self.target)
        for digest in ('', 'main', 'a' * 40):
            with self.assertRaises(ValueError):
                check_digest(self.target, digest, 'api.py', 1, 2)
        with self.assertRaises(ValueError):
            check_digest(self.target, self.digest, 'api.py', 1, 3)
        (self.target / 'api.py').unlink()
        self.assertEqual(check_digest(self.target, self.digest, 'api.py', 1, 2)['verdict'], 'FAIL')

    def test_symlinks_rejected(self):
        (self.target / 'link').symlink_to(self.base, target_is_directory=True)
        with self.assertRaises(ValueError):
            observe_snapshots(self.base, self.target)
        with self.assertRaises(ValueError):
            check_digest(self.target, self.digest, 'link/api.py', 1, 2)
        (self.target / 'link').unlink()
        (self.target / 'api.py').unlink()
        (self.target / 'api.py').symlink_to(self.base / 'api.py')
        with self.assertRaises(ValueError):
            observe_snapshots(self.base, self.target)
        with self.assertRaises(ValueError):
            check_digest(self.target, self.digest, 'api.py', 1, 2)



class TypedTreeTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.base = Path(tmp.name) / 'base'
        self.base.mkdir()
        (self.base/'empty').mkdir()
        (self.base/'nested').mkdir()
        (self.base/'nested'/'f').write_bytes(b'abc')
        (self.base/'nested'/'f').chmod(0o644)
        (self.base/'link').symlink_to('nested', target_is_directory=True)
        (self.base/'dangling').symlink_to('missing')
        self.target = Path(tmp.name) / 'restored'
        shutil.copytree(self.base, self.target, symlinks=True)

    def test_native_restore_and_unchanged_input(self):
        result = observe_typed_snapshots(self.base, self.target)
        self.assertEqual(result['base'], result['revision'])
        self.assertEqual(result['changed_paths'], [])
        self.assertEqual(result['expected_count'], 5)
        self.assertEqual(os.readlink(self.target/'link'), 'nested')
        self.assertEqual(os.readlink(self.target/'dangling'), 'missing')
        (self.target/'nested'/'f').write_bytes(b'different')
        self.assertEqual((self.base/'nested'/'f').read_bytes(), b'abc')
        self.assertEqual(observe_typed_snapshots(self.base,self.target)['changed'],
                         ['nested/f'])

    def test_delete_empty_directory_link_and_mode_changes(self):
        (self.target/'empty').rmdir()
        (self.target/'new').mkdir()
        (self.target/'nested'/'f').chmod(0o755)
        (self.target/'link').unlink()
        (self.target/'link').symlink_to('elsewhere')
        result = observe_typed_snapshots(self.base, self.target)
        self.assertEqual(result['missing'], ['empty'])
        self.assertEqual(result['unexpected'], ['new'])
        self.assertEqual(result['changed'], ['link', 'nested/f'])
        self.assertNotEqual(result['base'], result['revision'])

    def test_type_replacement_and_no_follow(self):
        (self.target/'link').unlink()
        (self.target/'link').mkdir()
        (self.target/'link'/'child').write_bytes(b'new')
        result = observe_typed_snapshots(self.base, self.target)
        self.assertEqual(result['changed'], ['link'])
        self.assertEqual(result['unexpected'], ['link/child'])
        self.assertNotIn('link/f', result['changed_paths'])

    def test_scope_domain_and_unsupported_nodes(self):
        with tempfile.TemporaryDirectory() as tmp:
            a, b = Path(tmp)/'a', Path(tmp)/'b'
            a.mkdir()
            b.mkdir()
            (a/'file').write_bytes(b'x')
            shutil.copy2(a/'file', b/'file')
            self.assertNotEqual(observe_snapshots(a,b)['base'],
                                observe_typed_snapshots(a,b)['base'])
            (b/'.git').mkdir()
            (b/'.git'/'ignored').write_bytes(b'x')
            self.assertEqual(observe_typed_snapshots(a,b)['changed_paths'], [])
            os.link(b/'file', b/'hard')
            with self.assertRaises(ValueError):
                observe_typed_snapshots(a,b)
            (b/'hard').unlink()
            if hasattr(os,'mkfifo'):
                os.mkfifo(b/'fifo')
                with self.assertRaises(ValueError):
                    observe_typed_snapshots(a,b)

    def test_typed_cli_and_default_contract(self):
        import json
        import sys
        script = Path(__file__).with_name('git_delta.py')
        raw = subprocess.check_output([sys.executable, str(script), '--repo',
            str(self.target), '--snapshot-base', str(self.base), '--typed-tree'])
        self.assertEqual(json.loads(raw)['changed_paths'], [])
        with self.assertRaises(ValueError):
            observe_snapshots(self.base, self.target)

if __name__ == '__main__':
    unittest.main()
