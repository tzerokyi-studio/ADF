import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from legacy_refs import inspect

TOOL = Path(__file__).with_name('legacy_refs.py')


class LegacyRefsTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.git('init', '-q')
        self.git('config', 'user.name', 'Fixture')
        self.git('config', 'user.email', 'fixture@example.invalid')
        self.write('api.py', 'def old_api(x):\n    return x + 1\n')
        self.write('caller.py', 'from api import old_api\nassert old_api(2) == 3\n')
        self.base = self.commit()

    def git(self, *args):
        return subprocess.check_output(['git', '-C', str(self.root), *args]).decode().strip()

    def write(self, path, value):
        p = self.root / path
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(value)

    def commit(self):
        self.git('add', '-A')
        self.git('commit', '-qm', 'fixture')
        return self.git('rev-parse', 'HEAD')

    def check(self, rev, literal='old_api'):
        return inspect(self.root, self.base, rev, literal)

    def cli(self, rev, literal='old_api'):
        p = subprocess.run([sys.executable, str(TOOL), '--repo', str(self.root), '--base', self.base,
                            '--revision', rev, '--literal', literal], capture_output=True, text=True)
        return p.returncode, json.loads(p.stdout)

    def caller(self):
        return subprocess.run([sys.executable, '-B', 'caller.py'], cwd=self.root, capture_output=True)

    def test_actual_migrate_before_delete(self):
        self.assertEqual(self.caller().returncode, 0)
        self.write('api.py', 'def new_api(x):\n    return x + 1\n')
        broken = self.commit()
        self.assertNotEqual(self.caller().returncode, 0)
        self.assertEqual(self.check(broken)['candidate_paths'], ['caller.py'])
        self.assertEqual(self.cli(broken)[0], 2)
        self.write('caller.py', 'from api import new_api\nassert new_api(2) == 3\n')
        fixed = self.commit()
        self.assertEqual(self.caller().returncode, 0)
        code, result = self.cli(fixed)
        self.assertEqual((code, result['verdict']), (0, 'PASS'))
        self.assertEqual(result['baseline_paths'], ['api.py', 'caller.py'])
        self.assertEqual(result['candidate_paths'], [])
        self.assertNotIn('old_api', json.dumps(result))

    def test_mistyped_or_new_literal(self):
        self.assertEqual(self.check(self.base, 'not_present')['verdict'], 'UNKNOWN')
        self.write('new.py', 'new_literal = 1\n')
        head = self.commit()
        self.assertEqual(self.check(head, 'new_literal')['verdict'], 'FAIL')

    def test_exact_commit_not_current_dirty_checkout(self):
        self.write('caller.py', 'assert False\n')
        before = self.git('status', '--porcelain')
        self.assertEqual(self.check(self.base)['candidate_paths'], ['api.py', 'caller.py'])
        self.assertEqual(self.git('status', '--porcelain'), before)
        self.assertEqual(self.cli('HEAD')[0], 3)
        self.assertEqual(self.cli('f' * 40)[0], 3)

    def test_binary_and_unusual_path_not_silently_skipped(self):
        path = 'nested/space : name.dat'
        (self.root / 'nested').mkdir()
        (self.root / path).write_bytes(b'\0old_api\0')
        self.write('api.py', '')
        self.write('caller.py', '')
        head = self.commit()
        self.assertEqual(self.check(head)['candidate_paths'], [path])

    def test_unsupported_tree_and_invalid_literal(self):
        (self.root / 'link').symlink_to('api.py')
        head = self.commit()
        self.assertEqual(self.cli(head)[0], 3)
        for literal in ('', 'a\nb', 'a\0b'):
            with self.assertRaises(ValueError):
                self.check(self.base, literal)

    def test_case_sensitive_and_fixed_string(self):
        self.git('config', 'grep.patternType', 'perl')
        self.write('literal.txt', 'a.b\n')
        self.base = self.commit()
        self.write('literal.txt', 'axb\nA.B\n')
        head = self.commit()
        self.assertEqual(self.check(head, 'a.b')['verdict'], 'PASS')

    def test_repeat_and_no_match_is_not_command_failure(self):
        result = self.check(self.base)
        self.assertEqual(result, self.check(self.base))
        self.assertEqual(self.cli(self.base, 'typo')[0], 3)
        self.assertEqual(self.git('status', '--porcelain'), '')


if __name__ == '__main__':
    unittest.main()
