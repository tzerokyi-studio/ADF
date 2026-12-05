"""Native Git counterexamples in disposable, independently authored repositories."""
import os
from pathlib import Path
import subprocess
import tempfile
import unittest


def git(root, *args, inherited=None, check=True):
    env = {k: v for k, v in (os.environ if inherited is None else inherited).items()
           if not k.upper().startswith('GIT_')}
    env.update(GIT_CONFIG_NOSYSTEM='1', GIT_CONFIG_GLOBAL=os.devnull,
               GIT_CONFIG_SYSTEM=os.devnull, GIT_NO_REPLACE_OBJECTS='1',
               GIT_AUTHOR_NAME='Fixture', GIT_AUTHOR_EMAIL='fixture@example.invalid',
               GIT_COMMITTER_NAME='Fixture', GIT_COMMITTER_EMAIL='fixture@example.invalid')
    return subprocess.run(['git', '-c', 'core.fsmonitor=false', '-C', str(root), *args],
                          env=env, check=check, capture_output=True, text=True)


def write_commit(root, value, message):
    (root/'behavior.txt').write_text(value+'\n')
    git(root, 'add', 'behavior.txt')
    git(root, 'commit', '-qm', message)
    return git(root, 'rev-parse', 'HEAD').stdout.strip()


def contains(root, fix, target):
    result = git(root, 'merge-base', '--is-ancestor', fix, target, check=False)
    if result.returncode not in (0, 1):
        raise RuntimeError(result.stderr)
    return result.returncode == 0


def observed(root, revision):
    return git(root, 'show', revision+':behavior.txt').stdout.strip()


def tracked_gate(root, target):
    if git(root, 'rev-parse', 'HEAD').stdout.strip() != target:
        return False
    entries = git(root, 'ls-files', '-v', '-z').stdout.split('\0')
    if any(e and (e[0].islower() or e[0]=='S') for e in entries):
        return False
    for flags in ((), ('--cached',)):
        r = git(root, 'diff', *flags, '--quiet', '--no-ext-diff', '--no-textconv', '--', check=False)
        if r.returncode not in (0, 1):
            raise RuntimeError(r.stderr)
        if r.returncode == 1:
            return False
    return True


class Probe(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)/'repo'
        self.root.mkdir()
        git(self.root, 'init', '-q', '-b', 'main')
        self.bad = write_commit(self.root, 'broken', 'reported version')
        git(self.root, 'tag', 'released-v1', self.bad)
        self.fix = write_commit(self.root, 'fixed', 'repair')

    def test_source_fix_not_released(self):
        self.assertEqual(observed(self.root, self.fix), 'fixed')
        release = git(self.root, 'rev-parse', 'released-v1^{commit}').stdout.strip()
        self.assertFalse(contains(self.root, self.fix, release))
        self.assertEqual(observed(self.root, release), 'broken')

    def test_revert_retains_ancestry_not_behavior(self):
        git(self.root, 'revert', '--no-edit', self.fix)
        target = git(self.root, 'rev-parse', 'HEAD').stdout.strip()
        self.assertTrue(contains(self.root, self.fix, target))
        self.assertEqual(observed(self.root, target), 'broken')

    def test_cherry_pick_retains_behavior_not_original_sha(self):
        git(self.root, 'switch', '-qc', 'maintenance', self.bad)
        (self.root/'other.txt').write_text('independent change\n')
        git(self.root, 'add', 'other.txt')
        git(self.root, 'commit', '-qm', 'maintenance change')
        git(self.root, 'cherry-pick', self.fix)
        target = git(self.root, 'rev-parse', 'HEAD').stdout.strip()
        self.assertFalse(contains(self.root, self.fix, target))
        self.assertEqual(observed(self.root, target), 'fixed')

    def test_hidden_tracked_edit(self):
        self.assertTrue(tracked_gate(self.root, self.fix))
        git(self.root, 'update-index', '--assume-unchanged', 'behavior.txt')
        (self.root/'behavior.txt').write_text('broken\n')
        self.assertEqual(git(self.root, 'diff', '--quiet', check=False).returncode, 0)
        self.assertFalse(tracked_gate(self.root, self.fix))
        self.assertEqual(observed(self.root, self.fix), 'fixed')

    def test_wrong_target_and_staged_edit(self):
        self.assertFalse(tracked_gate(self.root, self.bad))
        (self.root/'behavior.txt').write_text('broken\n')
        git(self.root, 'add', 'behavior.txt')
        self.assertFalse(tracked_gate(self.root, self.fix))

    def test_inherited_routing_and_replacement(self):
        other = Path(self.tmp.name)/'other'
        other.mkdir()
        git(other, 'init', '-q', '-b', 'main')
        wrong = write_commit(other, 'other', 'other repo')
        inherited = dict(os.environ, GIT_DIR=str(other/'.git'), GIT_WORK_TREE=str(other))
        self.assertNotEqual(wrong, self.fix)
        self.assertEqual(git(self.root, 'rev-parse', 'HEAD', inherited=inherited).stdout.strip(), self.fix)
        git(self.root, 'replace', self.fix, self.bad)
        self.assertEqual(observed(self.root, self.fix), 'fixed')


if __name__ == '__main__':
    unittest.main()
