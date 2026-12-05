import os
from pathlib import Path
import subprocess
import tempfile
import unittest

from git_change import stage, unstage, commit, create_branch, switch, merge_ff, merge_commit


class GitChangeTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.repo = Path(temp.name)
        self.env = dict(os.environ, GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM='1')
        self.git('init', '-q', '-b', 'main')
        self.git('config', 'user.name', 'Fixture')
        self.git('config', 'user.email', 'fixture@example.invalid')
        self.git('config', 'commit.gpgsign', 'false')
        self.git('config', 'core.hooksPath', os.devnull)
        self.a = self.repo / 'a file.txt'
        self.b = self.repo / 'b.txt'
        self.a.write_text('old\n')
        self.b.write_text('old\n')
        self.git('add', '--', self.a.name, self.b.name)
        self.git('commit', '-qm', 'baseline')
        self.base = self.head()
        self.branch = 'refs/heads/main'

    def git(self, *args):
        return subprocess.check_output(['git', '--no-optional-locks', *args],
                                       cwd=self.repo, env=self.env, timeout=10)

    def head(self):
        return self.git('rev-parse', 'HEAD').decode().strip()

    def snapshot(self):
        return (self.head(), self.git('show-ref'),
                self.git('status', '--porcelain=v1', '-z'),
                self.git('ls-files', '--stage', '-z'),
                self.a.read_bytes(), self.b.read_bytes())

    def test_stage_unstage_commit_exact_paths(self):
        self.a.write_text('new a\n')
        self.b.write_text('new b\n')
        stage(self.repo, self.branch, self.base, [self.b.name])
        result = stage(self.repo, self.branch, self.base, [self.a.name])
        self.assertEqual(set(result['staged']), {self.a.name, self.b.name})
        before = self.snapshot()
        with self.assertRaises(ValueError):
            commit(self.repo, self.branch, self.base, [self.a.name], 'wrong scope')
        self.assertEqual(self.snapshot(), before)
        unstage(self.repo, self.branch, self.base, [self.b.name])
        self.assertEqual(self.b.read_text(), 'new b\n')
        result = commit(self.repo, self.branch, self.base, [self.a.name], 'only a')
        self.assertEqual(self.head(), result['revision'])
        self.assertEqual(self.git('show', 'HEAD:b.txt'), b'old\n')
        self.assertEqual(self.b.read_text(), 'new b\n')
        self.assertEqual(self.git('show', 'HEAD:a file.txt'), b'new a\n')

    def test_branch_create_switch_merge(self):
        other = 'refs/heads/other'
        create_branch(self.repo, self.branch, self.base, other, self.base)
        before = self.snapshot()
        with self.assertRaises(subprocess.CalledProcessError):
            create_branch(self.repo, self.branch, self.base, other, self.base)
        self.assertEqual(self.snapshot(), before)
        switch(self.repo, self.branch, self.base, other, self.base)
        self.a.write_text('branch\n')
        stage(self.repo, other, self.base, [self.a.name])
        target = commit(self.repo, other, self.base, [self.a.name], 'branch')['revision']
        switch(self.repo, other, target, self.branch, self.base)
        self.git('config', 'branch.main.mergeOptions', '--squash --no-commit')
        result = merge_ff(self.repo, self.branch, self.base, target)
        self.assertEqual(result['revision'], target)
        self.assertEqual(self.a.read_text(), 'branch\n')
        self.assertEqual(result['outcome'], 'fast-forward')
        before = self.snapshot()
        for ancestor in (self.base, target):
            self.assertEqual(merge_ff(self.repo, self.branch, target, ancestor)['outcome'], 'already-contained')
            self.assertEqual(self.snapshot(), before)

    def test_dirty_and_stale_rejected(self):
        other = 'refs/heads/other'
        create_branch(self.repo, self.branch, self.base, other, self.base)
        self.a.write_text('user change\n')
        before = self.snapshot()
        with self.assertRaises(ValueError):
            switch(self.repo, self.branch, self.base, other, self.base)
        with self.assertRaises(ValueError):
            merge_ff(self.repo, self.branch, self.base, self.base)
        with self.assertRaises(ValueError):
            stage(self.repo, other, self.base, [self.a.name])
        with self.assertRaises(ValueError):
            stage(self.repo, self.branch, self.base, ['.'])
        self.assertEqual(self.snapshot(), before)

    def test_divergent_merge_rejected(self):
        other = 'refs/heads/other'
        create_branch(self.repo, self.branch, self.base, other, self.base)
        switch(self.repo, self.branch, self.base, other, self.base)
        self.a.write_text('other\n')
        stage(self.repo, other, self.base, [self.a.name])
        target = commit(self.repo, other, self.base, [self.a.name], 'other')['revision']
        switch(self.repo, other, target, self.branch, self.base)
        self.a.write_text('main\n')
        stage(self.repo, self.branch, self.base, [self.a.name])
        current = commit(self.repo, self.branch, self.base, [self.a.name], 'main')['revision']
        before = self.snapshot()
        with self.assertRaises(subprocess.CalledProcessError):
            merge_ff(self.repo, self.branch, current, target)
        self.assertEqual(self.snapshot(), before)

    def diverge(self, conflict=False):
        other = 'refs/heads/other'
        create_branch(self.repo, self.branch, self.base, other, self.base)
        switch(self.repo, self.branch, self.base, other, self.base)
        chosen = self.a if conflict else self.b
        chosen.write_text('other\n')
        stage(self.repo, other, self.base, [chosen.name])
        target = commit(self.repo, other, self.base, [chosen.name], 'other')['revision']
        switch(self.repo, other, target, self.branch, self.base)
        self.a.write_text('main\n')
        stage(self.repo, self.branch, self.base, [self.a.name])
        current = commit(self.repo, self.branch, self.base, [self.a.name], 'main')['revision']
        return current, target

    def test_divergent_merge_two_parents_and_preview(self):
        current, target = self.diverge()
        self.git('config', 'branch.main.mergeOptions', '--squash --no-commit')
        result = merge_commit(self.repo, self.branch, current, target)
        self.assertEqual(result['outcome'], 'merge-commit')
        self.assertEqual(result['parents'], [current, target])
        self.assertEqual(self.git('show', '-s', '--format=%P', 'HEAD').decode().split(),
                         [current, target])
        self.assertEqual(self.git('rev-parse', 'HEAD^{tree}').decode().strip(), result['tree'])
        self.assertEqual((self.a.read_text(), self.b.read_text()), ('main\n', 'other\n'))
        self.assertEqual(self.git('status', '--porcelain=v1'), b'')

    def test_conflict_preview_leaves_worktree_index_refs(self):
        current, target = self.diverge(conflict=True)
        before = self.snapshot()
        result = merge_commit(self.repo, self.branch, current, target)
        self.assertEqual(result['outcome'], 'conflict')
        self.assertEqual(result['conflicts'], [self.a.name])
        self.assertEqual(self.snapshot(), before)
        self.assertFalse((self.repo / '.git/MERGE_HEAD').exists())

    def test_ignored_files_block_divergent_merge(self):
        current, target = self.diverge()
        (self.repo / '.git/info/exclude').write_text('ignored\n')
        ignored = self.repo / 'ignored'
        ignored.write_text('preserve')
        before = self.snapshot()
        with self.assertRaises(ValueError):
            merge_commit(self.repo, self.branch, current, target)
        self.assertEqual(self.snapshot(), before)
        self.assertEqual(ignored.read_text(), 'preserve')

    def test_finish_explicit_resolved_merge(self):
        current, target = self.diverge(conflict=True)
        with self.assertRaises(subprocess.CalledProcessError):
            self.git('merge', '--no-ff', '--no-edit', target)
        self.a.write_text('resolved\n')
        self.git('add', '--', self.a.name)
        before = self.snapshot()
        with self.assertRaises(ValueError):
            commit(self.repo, self.branch, current, [self.a.name], 'bad', merge_target=current)
        with self.assertRaises(ValueError):
            commit(self.repo, self.branch, current, [self.a.name], 'no parent')
        self.assertEqual(self.snapshot(), before)
        result = commit(self.repo, self.branch, current, [self.a.name], 'resolve',
                        merge_target=target)
        self.assertEqual(result['parents'], [current, target])
        self.assertFalse((self.repo / '.git/MERGE_HEAD').exists())
        self.assertEqual(self.a.read_text(), 'resolved\n')
