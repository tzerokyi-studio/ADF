"""Disposable Git fixture: compare patches and check actual behavior after rebasing."""
import hashlib
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'tools' / 'verify'))
from skill_parity import contract_hash, decide
sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'tools' / 'analyze'))
from structural_path import rebase_reuse

BASE = 'from dependency import value\n\ndef render():\n    return value\n'
PATCH = BASE.replace('return value', 'return value + " !"')
PROBE = 'from product import render; print(render())'


def sha(data):
    return hashlib.sha256(data).hexdigest()


class RebaseEvidenceTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.repo = Path(tmp.name)
        self.env = dict(os.environ, GIT_CONFIG_GLOBAL=os.devnull,
                        GIT_CONFIG_NOSYSTEM='1', PYTHONDONTWRITEBYTECODE='1')
        self.git('init', '-q', '-b', 'main')
        self.git('config', 'user.name', 'Fixture')
        self.git('config', 'user.email', 'fixture@example.invalid')
        self.git('config', 'commit.gpgsign', 'false')
        self.git('config', 'core.hooksPath', os.devnull)
        self.base = self.commit({'product.py': BASE, 'dependency.py': 'value = "A"\n'})
        self.old = self.commit({'product.py': PATCH})
        self.assertEqual(self.behavior(), 'A !\n')

    def git(self, *args, data=None):
        return subprocess.run(['git', *args], cwd=self.repo, env=self.env, input=data,
                              capture_output=True, check=True, timeout=10).stdout

    def commit(self, files):
        for name, value in files.items():
            (self.repo / name).write_text(value, encoding='utf-8')
        self.git('add', '--all')
        self.git('commit', '-qm', 'fixture change')
        return self.git('rev-parse', 'HEAD').decode().strip()

    def patch_id(self, patch):
        result = self.git('patch-id', '--stable', data=patch).split()
        self.assertEqual(len(result), 2)
        return result[0]

    def source_id(self, head):
        return self.patch_id(self.git('show', '--format=', '--no-ext-diff', '--no-textconv', head))

    def range_id(self, base, head):
        return self.patch_id(self.git('diff', '--no-renames', '--no-ext-diff',
                                      '--no-textconv', base, head, '--'))

    def behavior(self):
        return subprocess.run([sys.executable, '-c', PROBE], cwd=self.repo, env=self.env,
                              capture_output=True, text=True, check=True, timeout=10).stdout

    def compare(self, new_base, new_head, expected_same):
        c = dict(source_sha256=sha(b'git show | git patch-id --stable'),
                 candidate_sha256=sha(Path(__file__).read_bytes()),
                 environment_sha256=sha(self.git('--version') + sys.version.encode()),
                 grader_sha256=sha(Path(__file__).read_bytes()), cases=[dict(
                     id='patch-relation', task_sha256=sha(repr((self.base, self.old, new_base, new_head, expected_same)).encode()),
                     trials=1, criteria=[dict(id='relation', effect='patch-comparison',
                                             requirement='expected native patch-ID equality relation')])])
        native = self.source_id(self.old) == self.source_id(new_head)
        composed = self.range_id(self.base, self.old) == self.range_id(new_base, new_head)
        observations = [dict(case='patch-relation', trial=1, arm=arm, contract_sha256=contract_hash(c),
                             run_id=arm, artifact=f'local:{self.old}:{new_head}:{arm}',
                             obligations=[dict(gate='relation', verdict='PASS' if actual == expected_same else 'FAIL',
                                               sources=['actual git patch-id subprocess'])])
                        for arm, actual in [('source', native), ('candidate', composed)]]
        self.assertEqual(decide(dict(schema='adf/skill-parity@1', contract=c,
                                     observations=observations))['verdict'], 'PASS')
        print('patch relation preserved:', expected_same)
        return composed

    def eligible(self, head, same_patch, *, reuse_allowed=True, complete=True):
        def observation(revision):
            return dict(condition='render output', subject='fixture repository', scope='fixture read-only',
                        source='actual git ls-tree '+revision, revision=revision,
                        kind='immutable-subject', contract_sha256=sha(PROBE.encode()),
                        method_sha256=sha(Path(__file__).read_bytes()),
                        environment_sha256=sha(self.git('--version') + sys.version.encode()),
                        inputs_sha256=sha(b'fixture fixed inputs'),
                        entries={path:sha(self.git('ls-tree',revision,'--',path))
                                 for path in ('product.py','dependency.py')})
        old = observation(self.old) | {'verdict':'PASS'}
        return rebase_reuse(old, observation(head), same_patch=same_patch,
                            reuse_allowed=reuse_allowed, footprint_complete=complete)['eligible']

    def rebase_onto(self, files):
        self.git('checkout', '-qb', 'new-base', self.base)
        new_base = self.commit(files)
        self.git('cherry-pick', self.old)
        return new_base, self.git('rev-parse', 'HEAD').decode().strip()

    def test_unrelated_base_change(self):
        base, head = self.rebase_onto({'notes.txt': 'unrelated\n'})
        self.assertNotEqual(self.old, head)
        self.assertTrue(self.compare(base, head, True))
        self.assertEqual(self.behavior(), 'A !\n')
        self.assertTrue(self.eligible(head, True))
        self.assertFalse(self.eligible(head, True, reuse_allowed=False))
        self.assertFalse(self.eligible(head, True, complete=False))
        for path in ('product.py', 'dependency.py'):
            self.assertEqual(self.git('rev-parse', f'{self.old}:{path}'),
                             self.git('rev-parse', f'{head}:{path}'))

    def test_same_patch_changed_dependency(self):
        base, head = self.rebase_onto({'dependency.py': 'value = "B"\n'})
        self.assertTrue(self.compare(base, head, True))
        self.assertNotEqual(self.git('rev-parse', f'{self.old}:dependency.py'),
                            self.git('rev-parse', f'{head}:dependency.py'))
        self.assertFalse(self.eligible(head, True))
        self.assertEqual(self.behavior(), 'B !\n')
        self.assertNotEqual(self.behavior(), 'A !\n')
        print('same patch, different dependency: previous behavior not preserved')

    def test_whitespace_collision(self):
        self.git('checkout', '-qb', 'collision', self.base)
        head = self.commit({'product.py': PATCH.replace('" !"', '"!"')})
        self.assertTrue(self.compare(self.base, head, True))
        self.assertNotEqual(self.git('rev-parse', f'{self.old}:product.py'),
                            self.git('rev-parse', f'{head}:product.py'))
        self.assertFalse(self.eligible(head, True))
        self.assertEqual(self.behavior(), 'A!\n')
        print('same patch ID, whitespace-sensitive result differs')

    def test_changed_patch(self):
        self.git('checkout', '-qb', 'different', self.base)
        head = self.commit({'product.py': PATCH.replace('" !"', '"?"')})
        self.assertFalse(self.compare(self.base, head, False))
        self.assertFalse(self.eligible(head, False))
        self.assertEqual(self.behavior(), 'A?\n')


    def test_range_diff_omits_merge_only_change(self):
        self.git('checkout', '-qb', 'side', self.base)
        self.commit({'side.txt': 'side\n'})
        self.git('checkout', 'main')
        self.git('merge', '--no-ff', '--no-commit', 'side')
        (self.repo / 'merge-only.txt').write_text('preserve me\n')
        self.git('add', 'merge-only.txt')
        self.git('commit', '-qm', 'merge with extra change')
        merged = self.git('rev-parse', 'HEAD').decode().strip()
        self.assertEqual(self.git('rev-list', '--merges', '--count',
                                  f'{self.base}..{merged}').strip(), b'1')
        self.git('checkout', '-qb', 'flattened', self.old)
        self.git('cherry-pick', 'side')
        flat = self.git('rev-parse', 'HEAD').decode().strip()
        delta = self.git('range-diff', f'{self.base}..{merged}', f'{self.base}..{flat}')
        self.assertEqual(delta.count(b' = '), 2)
        self.assertNotIn(b'preserve me', delta)
        self.assertNotEqual(self.git('rev-parse', merged + '^{tree}'),
                            self.git('rev-parse', flat + '^{tree}'))
        self.assertFalse((self.repo / 'merge-only.txt').exists())

    def test_explicit_lease_rejects_moved_remote_after_fetch(self):
        with tempfile.TemporaryDirectory() as tmp:
            remote = Path(tmp) / 'remote.git'
            self.git('init', '--bare', str(remote))
            self.git('remote', 'add', 'fixture', str(remote))
            self.git('push', 'fixture', 'HEAD:refs/heads/topic')
            observed = self.old
            newer = self.commit({'other.txt': 'another writer\n'})
            self.git('push', 'fixture', 'HEAD:refs/heads/topic')
            self.git('fetch', 'fixture')
            self.git('checkout', '-qb', 'rewrite', self.base)
            candidate = self.commit({'product.py': PATCH.replace('" !"', '"?"')})
            self.assertNotEqual(candidate, newer)
            result = subprocess.run(['git', 'push',
                                     '--force-with-lease=refs/heads/topic:' + observed,
                                     'fixture', 'HEAD:refs/heads/topic'],
                                    cwd=self.repo, env=self.env, capture_output=True, timeout=10)
            self.assertNotEqual(result.returncode, 0)
            self.assertEqual(self.git('ls-remote', 'fixture', 'refs/heads/topic').split()[0],
                             newer.encode())


if __name__ == '__main__':
    unittest.main(verbosity=2)
