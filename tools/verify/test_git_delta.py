import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from git_delta import observe, observe_tracked_content


class GitDeltaTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.repo = Path(self.tmp.name)
        self.git('init', '-q')
        self.git('config', 'user.name', 'Fixture')
        self.git('config', 'user.email', 'fixture@example.invalid')
        (self.repo / 'old.rs').write_text('fn main() {}\n')
        self.base = self.commit()

    def git(self, *args):
        return subprocess.check_output(['git', '-C', str(self.repo), *args]).decode().strip()

    def commit(self):
        self.git('add', '-A')
        self.git('commit', '-qm', 'fixture')
        return self.git('rev-parse', 'HEAD')

    def test_rename_preserves_both_paths(self):
        (self.repo / 'old.rs').rename(self.repo / 'new name.txt')
        head = self.commit()
        result = observe(self.repo, self.base, head)
        self.assertEqual(set(result['changed_paths']), {'old.rs', 'new name.txt'})
        self.assertTrue(result['change_set_complete'])

    def test_empty_delta(self):
        self.assertEqual(observe(self.repo, self.base, self.base)['changed_paths'], [])

    def test_dirty_worktree(self):
        (self.repo / 'old.rs').write_text('changed')
        with self.assertRaises(ValueError):
            observe(self.repo, self.base, self.base)
        self.git('add', 'old.rs')
        with self.assertRaises(ValueError):
            observe(self.repo, self.base, self.base)

    def test_untracked_and_hidden(self):
        p = self.repo / 'new.rs'
        p.write_text('untracked')
        with self.assertRaises(ValueError):
            observe(self.repo, self.base, self.base)
        p.unlink()
        self.git('update-index', '--assume-unchanged', 'old.rs')
        with self.assertRaises(ValueError):
            observe(self.repo, self.base, self.base)
        self.git('update-index', '--no-assume-unchanged', 'old.rs')
        self.git('update-index', '--skip-worktree', 'old.rs')
        with self.assertRaises(ValueError):
            observe(self.repo, self.base, self.base)

    def test_scoped_content_observes_changes_under_identical_status(self):
        path = self.repo / 'old.rs'
        def read():
            return observe_tracked_content(self.repo,self.base,['old.rs'])['observations']['file:old.rs']['identity']
        original = read()
        path.write_text('one')
        status = self.git('status','--porcelain')
        first = read()
        path.write_text('two')
        self.assertEqual(status,self.git('status','--porcelain'))
        self.assertNotEqual(first,read())
        self.assertNotEqual(original,first)
        path.unlink()
        self.assertEqual(read(),'missing')
        for paths in ([],['../old.rs'],['.git/config'],['unknown'],['old.rs','old.rs']):
            with self.assertRaises(ValueError):
                observe_tracked_content(self.repo,self.base,paths)
        path.symlink_to('/dev/null')
        with self.assertRaises(ValueError):
            read()

    def test_wrong_head_and_base(self):
        (self.repo / 'README.md').write_text('docs')
        head = self.commit()
        with self.assertRaises(ValueError):
            observe(self.repo, self.base, self.base)
        with self.assertRaises(ValueError):
            observe(self.repo, 'HEAD', head)
        with self.assertRaises(subprocess.CalledProcessError):
            observe(self.repo, head, self.base)

    def test_rust_gate_uses_observed_paths(self):
        (self.repo / 'old.rs').rename(self.repo / 'new.txt')
        head = self.commit()
        record = dict(schema='adf/rust-gate@1', revision=head, scope='fixture',
                      changed_paths=[], change_set_complete=True, policy_complete=True,
                      rust_impact='no', phase='promotion', required=[], evidence=[])
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / 'record.json'
            path.write_text(json.dumps(record))
            args = [sys.executable, str(Path(__file__).with_name('rust_gate.py')), str(path),
                    '--repo', str(self.repo), '--base', self.base]
            p = subprocess.run(args, capture_output=True, text=True)
            self.assertEqual(p.returncode, 3)
            result = json.loads(p.stdout)
            self.assertEqual([g['gate'] for g in result['obligations']],
                             ['rust.fmt', 'rust.clippy', 'rust.test', 'rust.build'])
            self.assertFalse(result['close_allowed'])
            (self.repo / 'dirty').touch()
            p = subprocess.run(args, capture_output=True, text=True)
            self.assertEqual(p.returncode, 3)
            self.assertFalse(json.loads(p.stdout)['close_allowed'])

    def test_cli(self):
        args = [sys.executable, str(Path(__file__).with_name('git_delta.py')),
                '--repo', str(self.repo), '--base', self.base, '--revision', self.base]
        p = subprocess.run(args, capture_output=True, text=True)
        self.assertEqual(p.returncode, 0)
        self.assertEqual(json.loads(p.stdout)['changed_paths'], [])
        (self.repo / 'dirty').touch()
        p = subprocess.run(args, capture_output=True, text=True)
        self.assertEqual(p.returncode, 3)
        self.assertFalse(json.loads(p.stdout)['change_set_complete'])


if __name__ == '__main__':
    unittest.main()
