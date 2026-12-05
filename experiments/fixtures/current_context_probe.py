"""Show why historical success and current state are separate recall evidence."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0,str(ROOT/'tools/analyze'))
from structural_path import local_content_continuity
from git_delta import observe_tracked_content

BASE = b"def normalize(value):\n    return value.strip()\n"
FIX = b"def normalize(value):\n    return value.strip().lower()\n"
CHECK = "\nassert normalize(' A ') == 'a', 'case normalization missing'\n"


class CurrentContextTests(unittest.TestCase):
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
        self.app = self.repo / 'app.py'
        self.app.write_bytes(BASE)
        self.base = self.commit('initial bug')

    def git(self, *args, check=True):
        return subprocess.run(['git', '--no-optional-locks', *args], cwd=self.repo,
                              env=self.env, capture_output=True, check=check, timeout=10)

    def commit(self, message):
        self.git('add', 'app.py')
        self.git('commit', '-qm', message)
        return self.head()

    def head(self):
        return self.git('rev-parse', 'HEAD').stdout.strip().decode()

    def state(self):
        return (self.head(), self.git('show-ref').stdout,
                self.git('status', '--porcelain=v1', '-z').stdout, self.app.read_bytes())

    def check_code(self, code):
        self.assertIn(code, (BASE, FIX))
        return subprocess.run([sys.executable, '-c', code.decode() + CHECK],
                              cwd=self.repo, capture_output=True, timeout=5)

    def check_revision(self, revision):
        observed = self.git('show', revision + ':app.py').stdout
        return self.check_code(observed)

    def fix(self):
        self.app.write_bytes(FIX)
        revision = self.commit('fix normalization')
        self.assertEqual(self.check_revision(revision).returncode, 0)
        return revision

    def test_historical_pass_survives_revert_but_current_behavior_does_not(self):
        fix = self.fix()
        self.git('revert', '--no-edit', fix)
        before = self.state()
        self.assertEqual(self.git('merge-base', '--is-ancestor', fix, 'main').returncode, 0)
        self.assertEqual(self.check_revision(fix).returncode, 0)
        current = self.check_revision('main')
        self.assertNotEqual(current.returncode, 0)
        self.assertIn(b'case normalization missing', current.stderr)
        self.assertIn(fix.encode(), self.git('log', '-1', '--format=%B').stdout)
        self.assertEqual(self.state(), before)

    def test_same_head_dirty_repair_is_not_shipped(self):
        self.app.write_bytes(FIX)
        before = self.state()
        self.assertEqual(self.head(), self.base)
        self.assertTrue(before[2])
        self.assertEqual(self.check_code(self.app.read_bytes()).returncode, 0)
        self.assertNotEqual(self.check_revision('main').returncode, 0)
        self.assertEqual(self.state(), before)

    def test_branch_success_is_not_main_success(self):
        self.git('switch', '-qc', 'candidate')
        fix = self.fix()
        self.git('switch', '-q', 'main')
        before = self.state()
        self.assertEqual(self.git('merge-base', '--is-ancestor', fix, 'main', check=False).returncode, 1)
        self.assertEqual(self.check_revision('candidate').returncode, 0)
        self.assertNotEqual(self.check_revision('main').returncode, 0)
        self.assertEqual(self.state(), before)

    def test_cacher_consumes_actual_saved_content_and_observed_changes(self):
        import json
        observed = observe_tracked_content(self.repo,self.base,['app.py'])
        checkpoint = dict(project='fixture',mission='normalize',target='main',
                          revision=self.base,scope='app.py only',
                          observations={k:v['identity'] for k,v in observed['observations'].items()})
        saved = json.loads(json.dumps(checkpoint))
        def resume(record=saved, revision=self.base):
            return local_content_continuity(record,self.repo,current_revision=revision,
                                            required_paths=['app.py'])
        self.assertEqual(resume()['status'],'MATCHED')
        self.app.write_bytes(FIX)
        self.assertEqual(resume()['changed'],['file:app.py'])
        self.assertEqual(resume()['status'],'REOBSERVE')
        dirty = self.state()
        self.assertEqual(resume(saved | {'observations':saved['observations']|{'ci':'queued'}})['missing'],['ci'])
        self.assertEqual(self.state(),dirty)
        head = self.commit('new revision')
        self.assertEqual(resume(revision=head)['status'],'REOBSERVE')
        self.assertEqual(resume()['status'],'UNKNOWN')

    def test_missing_revision_is_not_negative_ancestry(self):
        before = self.state()
        result = self.git('merge-base', '--is-ancestor', 'missing-ref', 'main', check=False)
        self.assertNotIn(result.returncode, (0, 1))
        self.assertEqual(self.state(), before)


if __name__ == '__main__':
    unittest.main(verbosity=2)
