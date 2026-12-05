import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from skill_parity import contract_hash, decide

HERE = Path(__file__).resolve().parent
SENTINEL = 'FAKE_SENTINEL_FOR_TEST_ONLY_4b8d2f1a'
ORIGINAL = [(name, ['git', 'diff', flag, '-i', '-Gpassword|secret|api_key|token', '--name-only'])
            for name, flag in [('git-workflow', '--staged'), ('security-checklist', '--cached'),
                               ('hardening-patterns', '--cached')]]


def sha(data):
    return hashlib.sha256(data).hexdigest()


class StagedHintTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.repo = Path(self.tmp.name)
        self.env = dict(os.environ, GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM='1',
                        GIT_AUTHOR_NAME='Fixture', GIT_AUTHOR_EMAIL='fixture@example.invalid',
                        GIT_COMMITTER_NAME='Fixture', GIT_COMMITTER_EMAIL='fixture@example.invalid')
        self.git('init', '-q')
        self.git('config', 'core.hooksPath', os.devnull)
        self.git('config', 'commit.gpgsign', 'false')

    def git(self, *args):
        p = subprocess.run(['git', *args], cwd=self.repo, env=self.env, capture_output=True, check=True)
        return p.stdout

    def write(self, path, contents, stage=True):
        target = self.repo / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(contents, encoding='utf-8')
        if stage:
            self.git('add', '--', path)

    def candidate(self, paths=True, repo=None):
        return subprocess.run([sys.executable, str(HERE/'staged_secret_hint.py'), '--repo',
                               str(repo or self.repo), *(['--show-paths'] if paths else [])],
                              env=self.env, capture_output=True, text=True, timeout=10)

    def original(self, command):
        return subprocess.run(command,
                              cwd=self.repo, env=self.env, capture_output=True, text=True, timeout=10)

    def compare(self, expected):
        c = dict(source_sha256=sha(repr(ORIGINAL).encode()),
                 candidate_sha256=sha((HERE/'staged_secret_hint.py').read_bytes()),
                 environment_sha256=sha((sys.version + self.git('--version').decode()).encode()),
                 grader_sha256=sha(Path(__file__).read_bytes()), cases=[])
        head = subprocess.run(['git', 'rev-parse', '--verify', 'HEAD'], cwd=self.repo,
                              env=self.env, capture_output=True)
        snapshot = self.git('ls-files', '--stage', '-z') + b'\0' + head.stdout
        for name, _ in ORIGINAL:
            c['cases'].append(dict(id=name, task_sha256=sha(snapshot + repr(expected).encode()), trials=1,
                criteria=[dict(id='names', effect='staged-hints', requirement='expected matching paths'),
                          dict(id='no-value', effect='private-content', requirement='no sentinel in output')]))
        h = contract_hash(c)
        records = []
        for name, arg in ORIGINAL:
            a = self.original(arg)
            b = self.candidate()
            self.assertEqual(a.returncode, 0)
            self.assertEqual(b.returncode, 2 if expected else 0)
            self.assertEqual(a.stderr, '')
            self.assertEqual(b.stderr, '')
            self.assertEqual(json.loads(b.stdout)['decision'], 'REVIEW' if expected else 'NO_HINT')
            for arm, proc, paths in [('source', a, a.stdout.splitlines()),
                                     ('candidate', b, json.loads(b.stdout)['paths'])]:
                observed = [sorted(paths) == sorted(expected), SENTINEL not in proc.stdout + proc.stderr]
                records.append(dict(case=name, trial=1, arm=arm, contract_sha256=h, run_id=f'{name}:{arm}',
                    artifact=f'local-subprocess:{name}:{arm}', obligations=[dict(gate=g, verdict='PASS' if ok else 'FAIL',
                        sources=[f'actual-exit:{proc.returncode}:output-check']) for g, ok in zip(('names','no-value'),observed)]))
        after = subprocess.run(['git', 'rev-parse', '--verify', 'HEAD'], cwd=self.repo,
                               env=self.env, capture_output=True)
        self.assertEqual((after.returncode, after.stdout), (head.returncode, head.stdout))
        self.assertEqual(self.git('ls-files', '--stage', '-z') + b'\0' + after.stdout, snapshot)
        result = decide(dict(schema='adf/skill-parity@1', contract=c, observations=records))
        self.assertEqual(result['verdict'], 'PASS', result)
        self.assertEqual(len(result['comparisons']), 6)
        print('paired criterion cells:', len(result['comparisons']), 'expected paths:', len(expected))

    def test_upstream_hit(self):
        self.write('config.env', f'API_KEY={SENTINEL}\n')
        self.compare(['config.env'])
        self.assertEqual(json.loads(self.candidate(False).stdout), {'decision':'REVIEW','count':1})

    def test_upstream_clean(self):
        self.write('notes.txt', 'nothing sensitive here\n')
        self.compare([])

    def test_unstaged_and_deleted(self):
        self.write('old.env', f'password={SENTINEL}\n')
        self.git('commit', '-qm', 'base')
        self.write('worktree.env', f'token={SENTINEL}\n', stage=False)
        self.compare([])
        self.git('rm', 'old.env')
        self.compare(['old.env'])

    def test_path_escaping_and_default_privacy(self):
        self.write('nested/line\nbreak.env', f'token={SENTINEL}\n')
        self.assertEqual(json.loads(self.candidate().stdout)['paths'], ['nested/line\nbreak.env'])
        p = self.candidate(False)
        self.assertNotIn('break.env', p.stdout+p.stderr)
        self.assertNotIn(SENTINEL, p.stdout+p.stderr)

    def test_nonrepo_unknown(self):
        with tempfile.TemporaryDirectory() as d:
            p = self.candidate(repo=d)
            self.assertEqual(p.returncode, 3)
            self.assertEqual(json.loads(p.stdout)['decision'], 'UNKNOWN')
            self.assertEqual(p.stderr, '')

    def test_unmerged_unknown(self):
        self.write('f', 'base\n'); self.git('commit', '-qm', 'base')
        branch = self.git('branch','--show-current').decode().strip()
        self.git('checkout','-qb','other'); self.write('f','other\n'); self.git('commit','-qm','other')
        self.git('checkout','-q',branch); self.write('f','main\n'); self.git('commit','-qm','main')
        p = subprocess.run(['git','merge','other'],cwd=self.repo,env=self.env,capture_output=True)
        self.assertNotEqual(p.returncode,0)
        p = self.candidate(); self.assertEqual(p.returncode,3)
        self.assertEqual(json.loads(p.stdout)['decision'],'UNKNOWN')


if __name__ == '__main__':
    unittest.main()
