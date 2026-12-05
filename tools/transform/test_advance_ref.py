import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from tools.transform.advance_ref import advance

ROOT = Path(__file__).resolve().parents[2]
REF = 'refs/heads/intake'


class AdvanceTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.repo = Path(tmp.name) / 'bare'
        self.git('init', '--bare', '-q', str(self.repo), repo=Path(tmp.name))
        self.git('config', 'user.name', 'Fixture')
        self.git('config', 'user.email', 'fixture@example.invalid')
        tree = self.git('mktree', data='')
        self.a = self.git('commit-tree', tree, '-m', 'base')
        self.b = self.git('commit-tree', tree, '-p', self.a, '-m', 'candidate B')
        self.c = self.git('commit-tree', tree, '-p', self.a, '-m', 'candidate C')
        self.git('update-ref', REF, self.a)

    def git(self, *args, repo=None, data=None):
        return subprocess.run(['git', '-C', str(repo or self.repo), *args], input=data,
                              text=True, capture_output=True, check=True).stdout.strip()

    def run_update(self, expected=None, desired=None, ref=REF):
        return advance(self.repo, ref, expected or self.a, desired or self.b)

    def command(self, desired):
        return [sys.executable, '-m', 'tools.transform.advance_ref', '--repo', str(self.repo),
                '--ref', REF, '--expected', self.a, '--desired', desired]

    def test_apply_then_repeat(self):
        self.assertEqual(self.run_update()['state'], 'AT_TARGET')
        self.assertEqual(self.run_update()['reason'], 'target already observed; no write')
        self.assertEqual(self.git('show-ref', '--hash', REF), self.b)

    def test_lost_response_after_update(self):
        self.git('update-ref', REF, self.b, self.a)
        self.assertEqual(self.run_update()['reason'], 'target already observed; no write')

    def test_stale_expected_or_changed_payload(self):
        self.git('update-ref', REF, self.c, self.a)
        self.assertEqual(self.run_update()['state'], 'CONFLICT')
        self.assertEqual(self.git('show-ref', '--hash', REF), self.c)

    def test_reject_non_fast_forward_and_invalid_ref(self):
        self.git('update-ref', REF, self.b, self.a)
        for expected, desired in [(self.b, self.a), (self.b, self.c), (self.b, self.b)]:
            with self.assertRaises((ValueError, subprocess.CalledProcessError)):
                self.run_update(expected, desired)
        with self.assertRaises(ValueError):
            self.run_update(ref='refs/tags/intake')
        self.assertEqual(self.git('show-ref', '--hash', REF), self.b)

    def test_same_target_concurrent_retries(self):
        ps = [subprocess.Popen(self.command(self.b), cwd=ROOT, stdout=subprocess.PIPE,
                               stderr=subprocess.PIPE, text=True) for _ in range(4)]
        results = [json.loads(p.communicate(timeout=10)[0]) for p in ps]
        self.assertTrue(all(p.returncode in (0, 3) for p in ps))
        self.assertTrue(all(r['state'] in ('AT_TARGET', 'UNKNOWN') for r in results))
        self.assertEqual(self.run_update()['state'], 'AT_TARGET')
        self.assertEqual(sum(r['reason'].startswith('compare-and-swap succeeded') for r in results), 1)

    def test_competing_targets_one_wins(self):
        ps = [subprocess.Popen(self.command(rev), cwd=ROOT, stdout=subprocess.PIPE,
                               stderr=subprocess.PIPE, text=True) for rev in (self.b, self.c)]
        results = [json.loads(p.communicate(timeout=10)[0]) for p in ps]
        self.assertIn(sorted(p.returncode for p in ps), ([0, 2], [0, 3]))
        winner = next(r for r in results if r['state'] == 'AT_TARGET')
        self.assertEqual(self.git('show-ref', '--hash', REF), winner['desired'])
        loser = self.c if winner['desired'] == self.b else self.b
        self.assertEqual(self.run_update(desired=loser)['state'], 'CONFLICT')

    def test_lock_conflict_then_observe_again(self):
        lock = self.repo / (REF + '.lock')
        lock.touch()
        self.assertEqual(self.run_update()['state'], 'UNKNOWN')
        self.assertEqual(self.git('show-ref', '--hash', REF), self.a)
        self.assertTrue(lock.exists())
        lock.unlink()
        self.assertEqual(self.run_update()['state'], 'AT_TARGET')

    def test_missing_and_symbolic_branch(self):
        self.git('update-ref', '-d', REF)
        p = subprocess.run(self.command(self.b), cwd=ROOT, capture_output=True, text=True)
        self.assertEqual((p.returncode, json.loads(p.stdout)['state']), (3, 'UNKNOWN'))
        self.git('update-ref', 'refs/heads/other', self.a)
        self.git('symbolic-ref', REF, 'refs/heads/other')
        with self.assertRaises(ValueError):
            self.run_update()
        self.assertEqual(self.git('show-ref', '--hash', 'refs/heads/other'), self.a)

    def test_reject_checkout_and_linked_worktree(self):
        checkout = self.repo.parent / 'checkout'
        self.git('worktree', 'add', '-q', str(checkout), 'intake')
        with self.assertRaises(ValueError):
            self.run_update()
        with self.assertRaises(ValueError):
            advance(checkout, REF, self.a, self.b)
        self.assertEqual(self.git('show-ref', '--hash', REF), self.a)


if __name__ == '__main__':
    unittest.main()
