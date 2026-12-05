"""Local fixture for native Git bisection and causal repair; no product changes."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


GOOD = 'def canonical(value):\n    return value.strip().casefold()\n'
BAD = 'def canonical(value):\n    return value.strip()\n'
PROBE = '''import runpy
import sys
try:
    canonical = runpy.run_path("product.py")["canonical"]
    actual = [canonical(x) for x in [" ALICE ", "alice", " BOB "]]
except Exception:
    sys.exit(125)
sys.exit(0 if actual == ["alice", "alice", "bob"] else 1)
'''


class RegressionOriginTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        root = Path(self.tmp.name)
        self.repo = root / 'repo'
        self.repo.mkdir()
        self.probe = root / 'probe.py'
        self.probe.write_text(PROBE, encoding='utf-8')
        self.env = dict(os.environ, GIT_CONFIG_GLOBAL=os.devnull,
                        GIT_CONFIG_NOSYSTEM='1', GIT_TERMINAL_PROMPT='0')
        self.git('init', '-q', '-b', 'main')
        self.git('config', 'user.name', 'Fixture')
        self.git('config', 'user.email', 'fixture@example.invalid')
        self.git('config', 'commit.gpgsign', 'false')
        self.git('config', 'core.hooksPath', os.devnull)

    def git(self, *args, check=True):
        return subprocess.run(['git', '-C', str(self.repo), *args],
                              env=self.env, check=check, text=True,
                              capture_output=True, timeout=15)

    def head(self):
        return self.git('rev-parse', 'HEAD').stdout.strip()

    def commit(self, i, source):
        (self.repo / 'product.py').write_text(source, encoding='utf-8')
        (self.repo / 'unrelated.txt').write_text(str(i), encoding='utf-8')
        self.git('add', 'product.py', 'unrelated.txt')
        self.git('commit', '-qm', f'fixture step {i}')
        return self.head()

    def observe(self):
        return subprocess.run([sys.executable, str(self.probe)], cwd=self.repo,
                              timeout=5, capture_output=True).returncode

    def bisect(self, good, bad):
        self.git('bisect', 'start', bad, good)
        return self.git('bisect', 'run', sys.executable, str(self.probe), check=False)

    def test_exact_origin_and_causal_repair(self):
        commits = [self.commit(i, GOOD if i < 7 else BAD) for i in range(17)]
        tip = self.head()
        self.assertEqual(self.observe(), 1)
        self.git('checkout', '--detach', commits[0])
        self.assertEqual(self.observe(), 0)
        self.git('checkout', 'main')
        try:
            result = self.bisect(commits[0], tip)
            self.assertEqual(result.returncode, 0, result.stderr + result.stdout)
            self.assertEqual(self.git('rev-parse', 'refs/bisect/bad').stdout.strip(), commits[7])
            self.assertIn(f'{commits[7]} is the first bad commit', result.stdout)
            log = self.git('bisect', 'log').stdout
            print('exact origin:', commits[7], 'bisect classifications:',
                  sum(line.startswith(('git bisect good ', 'git bisect bad ')) for line in log.splitlines()))
        finally:
            self.git('bisect', 'reset')
        self.assertEqual(self.head(), tip)
        self.git('checkout', '--detach', commits[6])
        self.assertEqual(self.observe(), 0)
        self.git('checkout', '--detach', commits[7])
        self.assertEqual(self.observe(), 1)
        self.assertIn('-    return value.strip().casefold()', self.git('diff', commits[6], commits[7], '--', 'product.py').stdout)
        self.git('checkout', 'main')
        self.assertEqual(self.head(), tip)
        self.assertEqual(self.observe(), 1)
        self.commit(17, GOOD)
        self.assertEqual(self.observe(), 0)
        self.assertEqual(self.git('status', '--porcelain').stdout, '')
        print('adjacent replay: GOOD/BAD; repaired tip: GOOD')

    def test_unknown_neighbor_does_not_prove_unique_origin(self):
        good = self.commit(0, GOOD)
        unknown = self.commit(1, 'raise RuntimeError("unavailable fixture")\n')
        bad = self.commit(2, BAD)
        self.assertEqual(self.observe(), 1)
        self.git('checkout', '--detach', unknown)
        self.assertEqual(self.observe(), 125)
        self.git('checkout', 'main')
        try:
            result = self.bisect(good, bad)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn('first bad commit could be any of', result.stdout + result.stderr)
            self.assertIn(unknown, result.stdout + result.stderr)
            self.assertIn(bad, result.stdout + result.stderr)
            print('ambiguous history: exit', result.returncode, 'two possible origins, UNKNOWN')
        finally:
            self.git('bisect', 'reset')
        self.assertEqual(self.head(), bad)
        self.assertEqual(self.git('status', '--porcelain').stdout, '')


if __name__ == '__main__':
    unittest.main(verbosity=2)
