import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


class ParallelIntegrationProbe(unittest.TestCase):
    def test_clean_merge_can_break_shared_invariant(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            repo = root / 'repo'
            repo.mkdir()
            env = {k: v for k, v in os.environ.items() if not k.upper().startswith('GIT_')}
            env.update(GIT_CONFIG_NOSYSTEM='1', GIT_CONFIG_GLOBAL=os.devnull,
                       GIT_NO_REPLACE_OBJECTS='1')

            def git(path, *args):
                return subprocess.check_output(['git', '-C', str(path), *args], env=env,
                                               stderr=subprocess.STDOUT, text=True).strip()

            def check(path):
                return subprocess.run([sys.executable, 'check.py'], cwd=path,
                                      capture_output=True, text=True, check=False)

            git(repo, 'init', '-b', 'main')
            git(repo, 'config', 'user.name', 'Fixture')
            git(repo, 'config', 'user.email', 'fixture@example.invalid')
            (repo / 'price.txt').write_text('4\n')
            (repo / 'quantity.txt').write_text('4\n')
            (repo / 'check.py').write_text('from pathlib import Path\n'
                'total = int(Path("price.txt").read_text()) * int(Path("quantity.txt").read_text())\n'
                'print(total)\nassert total <= 25\n')
            git(repo, 'add', '.')
            git(repo, 'commit', '-m', 'base')
            base = git(repo, 'rev-parse', 'HEAD')
            self.assertEqual((check(repo).returncode, check(repo).stdout.strip()), (0, '16'))
            for name, filename in [('worker-a', 'price.txt'), ('worker-b', 'quantity.txt')]:
                worker = root / name
                git(repo, 'worktree', 'add', '-b', name, str(worker), base)
                (worker / filename).write_text('6\n')
                git(worker, 'add', filename)
                git(worker, 'commit', '-m', name)
                result = check(worker)
                self.assertEqual((result.returncode, result.stdout.strip()), (0, '24'))
                self.assertEqual(git(worker, 'status', '--porcelain'), '')
            git(repo, 'merge', '--no-edit', 'worker-a')
            git(repo, 'merge', '--no-edit', 'worker-b')
            self.assertEqual(git(repo, 'status', '--porcelain'), '')
            for name in ('worker-a', 'worker-b'):
                git(repo, 'merge-base', '--is-ancestor', name, 'HEAD')
            result = check(repo)
            self.assertEqual((result.returncode, result.stdout.strip()), (1, '36'))
            self.assertIn('AssertionError', result.stderr)


if __name__ == '__main__':
    unittest.main(verbosity=2)
