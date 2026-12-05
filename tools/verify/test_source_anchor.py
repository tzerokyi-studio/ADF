import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from source_anchor import check


class SourceAnchorTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.git('init', '-q')
        self.git('config', 'user.name', 'Fixture')
        self.git('config', 'user.email', 'fixture@example.invalid')
        self.source = self.root / 'api.py'
        self.source.write_text('def api():\n    return 1\n')
        self.base = self.commit()

    def git(self, *args):
        return subprocess.check_output(['git', '-C', str(self.root), *args]).decode().strip()

    def commit(self):
        self.git('add', '-A')
        self.git('commit', '-qm', 'fixture')
        return self.git('rev-parse', 'HEAD')

    def check(self, revision, path='api.py', start=1, end=2):
        return check(self.root, self.base, revision, path, start, end)

    def cli(self, revision, path='api.py', end=2):
        p = subprocess.run([sys.executable, str(Path(__file__).with_name('source_anchor.py')),
                            '--repo', str(self.root), '--base', self.base, '--revision', revision,
                            '--path', path, '--start', '1', '--end', str(end)], capture_output=True, text=True)
        return p.returncode, json.loads(p.stdout)

    def test_unrelated_change_and_dirty_checkout(self):
        (self.root / 'other').write_text('other')
        target = self.commit()
        self.source.write_text('uncommitted')
        status = self.git('status', '--porcelain')
        result = self.check(target)
        self.assertEqual(result['verdict'], 'PASS')
        self.assertEqual(result['baseline_sha256'], result['candidate_sha256'])
        self.assertEqual(result, self.check(target))
        self.assertEqual(status, self.git('status', '--porcelain'))
        self.assertEqual(self.cli(target)[0], 0)

    def test_change_outside_cited_range(self):
        self.source.write_text('def api():\n    return 2\n')
        target = self.commit()
        self.assertEqual(self.check(target, end=1)['verdict'], 'FAIL')
        self.assertEqual(self.cli(target)[0], 2)

    def test_deleted_and_renamed(self):
        self.source.rename(self.root / 'renamed.py')
        target = self.commit()
        self.assertIsNone(self.check(target)['candidate_sha256'])
        self.assertEqual(self.check(target)['verdict'], 'FAIL')

    def test_missing_anchor_bad_range_and_ref(self):
        for path, end in [('missing', 1), ('api.py', 3), ('../api.py', 1), ('api.py', 0)]:
            self.assertEqual(self.cli(self.base, path, end)[0], 3)
        self.assertEqual(self.cli('HEAD')[0], 3)
        self.assertEqual(self.cli('f' * 40)[0], 3)

    def test_unsupported_source(self):
        self.source.unlink()
        self.source.symlink_to('other')
        target = self.commit()
        self.assertEqual(self.cli(target)[0], 3)

    def test_binary_baseline(self):
        self.source.write_bytes(b'\0not text')
        self.base = self.commit()
        self.assertEqual(self.cli(self.base)[0], 3)

    def test_actual_api_behavior_and_claim_boundary(self):
        def value():
            return subprocess.check_output([sys.executable, '-B', '-c', 'from api import api; print(api())'], cwd=self.root).strip()
        self.assertEqual(value(), b'1')
        self.source.write_text('def api():\n    return 2\n')
        target = self.commit()
        self.assertEqual(self.check(target)['verdict'], 'FAIL')
        self.assertEqual(value(), b'2')
        self.assertEqual(check(self.root, target, target, 'api.py', 1, 2)['verdict'], 'PASS')


if __name__ == '__main__':
    unittest.main()
