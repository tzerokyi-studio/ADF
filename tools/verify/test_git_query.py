import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from git_query import history, status, branches, patch, show, remotes

TOOL = Path(__file__).with_name('git_query.py')


class GitQueryTests(unittest.TestCase):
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
        self.file = self.repo / 'a file.txt'
        self.file.write_text('one\n')
        self.git('add', '--', self.file.name)
        self.git('commit', '-qm', 'first', env_date='2020-01-01T00:00:00+00:00')
        self.base = self.git('rev-parse', 'HEAD').decode().strip()
        self.git('branch', 'old')
        self.file.write_text('two\n')
        self.git('add', '--', self.file.name)
        self.git('commit', '-qm', 'second\n\nbody', env_date='2020-01-02T00:00:00+00:00')
        self.head = self.git('rev-parse', 'HEAD').decode().strip()

    def git(self, *args, env_date=None):
        env = dict(self.env)
        if env_date:
            env.update(GIT_AUTHOR_DATE=env_date, GIT_COMMITTER_DATE=env_date)
        return subprocess.check_output(['git', '--no-optional-locks', *args],
                                       cwd=self.repo, env=env, timeout=10)

    def snapshot(self):
        return (self.git('rev-parse', 'HEAD'), self.git('show-ref'),
                self.git('status', '--porcelain=v1', '-z'), self.file.read_bytes())

    def test_history_native_comparison_and_bounds(self):
        before = self.snapshot()
        result = history(self.repo, limit=1)
        self.assertEqual(result['revision'], self.head)
        self.assertTrue(result['has_more'])
        self.assertEqual(result['items'][0]['message'], 'second\n\nbody')
        all_rows = history(self.repo, path=self.file.name)
        native = self.git('log', '--format=%H', 'HEAD', '--', self.file.name).decode().splitlines()
        self.assertEqual([x['sha'] for x in all_rows['items']], native)
        self.assertEqual(all_rows['items'][0]['parents'], [self.base])
        self.assertFalse(all_rows['has_more'])
        self.assertEqual(history(self.repo, 'refs/heads/old')['items'][0]['sha'], self.base)
        self.assertEqual([x['sha'] for x in history(self.repo, since='2020-01-02T00:00:00Z')['items']], [self.head])
        self.assertEqual(history(self.repo, until='2019-01-01T00:00:00Z')['items'], [])
        self.assertEqual(self.snapshot(), before)

    def test_status_preserves_index_and_worktree(self):
        self.assertTrue(status(self.repo)['clean'])
        self.file.write_text('staged\n')
        self.git('add', '--', self.file.name)
        self.file.write_text('unstaged\n')
        (self.repo / 'untracked\nfile').write_text('x')
        before = self.snapshot()
        result = status(self.repo)
        self.assertFalse(result['clean'])
        self.assertIn(dict(index='M', worktree='M', path=self.file.name), result['items'])
        self.assertIn(dict(index='?', worktree='?', path='untracked\nfile'), result['items'])
        self.assertTrue(status(self.repo, limit=1)['has_more'])
        self.assertEqual(self.snapshot(), before)

    def test_branch_inventory_and_filters(self):
        self.git('update-ref', 'refs/remotes/origin/main', self.head)
        before = self.snapshot()
        result = branches(self.repo)
        native = self.git('for-each-ref', '--format=%(refname)', 'refs/heads/', 'refs/remotes/').decode().splitlines()
        self.assertEqual([x['ref'] for x in result['items']], native)
        self.assertEqual([x['ref'] for x in branches(self.repo, 'local', contains=self.head)['items']], ['refs/heads/main'])
        self.assertEqual([x['ref'] for x in branches(self.repo, 'local', not_contains=self.head)['items']], ['refs/heads/old'])
        self.assertTrue(branches(self.repo, limit=1)['has_more'])
        self.assertEqual(self.snapshot(), before)

    def test_rejects_bad_inputs_without_mutation(self):
        before = self.snapshot()
        for kwargs in ({'ref':'--all'}, {'limit':0}, {'ref':'refs/heads/absent'},
                       {'path':'../outside'}, {'since':'2020-01-01'}):
            with self.assertRaises((ValueError, subprocess.CalledProcessError)):
                history(self.repo, **kwargs)
        out = subprocess.run([sys.executable, str(TOOL), '--repo', str(self.repo),
                              'history', '--ref=--all'], capture_output=True)
        self.assertEqual(out.returncode, 3)
        self.assertEqual(json.loads(out.stdout)['observation'], 'UNKNOWN')
        self.assertEqual(self.snapshot(), before)

    def test_hidden_index_is_not_clean_proof(self):
        self.git('update-index', '--assume-unchanged', self.file.name)
        self.file.write_text('hidden')
        result = status(self.repo)
        self.assertTrue(result['hidden_index_entries'])
        self.assertIsNone(result['clean'])

    def test_partial_clone_rejected(self):
        self.git('config', 'remote.origin.promisor', 'true')
        with self.assertRaises(ValueError):
            history(self.repo)

    def test_patch_modes_native_comparison(self):
        self.file.write_text('staged\n')
        self.git('add', '--', self.file.name)
        self.file.write_text('unstaged\n')
        before = self.snapshot()
        self.assertIn('+staged', patch(self.repo, 'staged')['patch'])
        self.assertIn('+unstaged', patch(self.repo, 'unstaged')['patch'])
        self.assertIn('+two', patch(self.repo, 'range', self.base, self.head)['patch'])
        self.assertIn('+two', patch(self.repo, 'merge-base', self.base, self.head)['patch'])
        self.assertIn('+unstaged', patch(self.repo, 'worktree', self.head)['patch'])
        self.assertEqual(patch(self.repo, 'staged')['patch'],
                         self.git('diff', '--no-renames', '--cached').decode())
        self.assertEqual(self.snapshot(), before)

    def test_show_and_remote_names(self):
        self.git('remote', 'add', 'origin', 'https://user:private-token@example.invalid/repo?q=secret')
        before = self.snapshot()
        self.assertEqual(show(self.repo, self.base, self.file.name)['text'], 'one\n')
        self.assertIn(self.head, show(self.repo, self.head)['text'])
        result = remotes(self.repo)
        self.assertEqual(result['items'], [{'name': 'origin'}])
        self.assertNotIn('private-token', json.dumps(result))
        self.assertNotIn('secret', json.dumps(result))
        self.assertEqual(self.snapshot(), before)
