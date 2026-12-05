"""Bounded experiment: a Git receipt can point at private reusable evidence."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


SENTINEL = 'SYNTHETIC_PRIVATE_VALUE_FOR_EUREKA_TEST'


def digest(data):
    return hashlib.sha256(data).hexdigest()


class EurekaRecordProbe(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        root = Path(tmp.name)
        self.repo = root / 'repo'
        self.repo.mkdir()
        self.private = root / 'private'
        self.private.mkdir(mode=0o700)
        self.env = dict(os.environ, GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM='1')
        self.git('init', '-q', '-b', 'main')
        self.git('config', 'user.name', 'Fixture')
        self.git('config', 'user.email', 'fixture@example.invalid')
        self.git('config', 'commit.gpgsign', 'false')
        self.git('config', 'core.hooksPath', os.devnull)
        self.runs = 0

    def git(self, *args, data=None):
        return subprocess.run(['git', *args], cwd=self.repo, env=self.env, input=data,
                              capture_output=True, check=True, timeout=10).stdout

    def commit(self, message):
        self.git('add', '--all')
        self.git('commit', '-qm', message)
        return self.git('rev-parse', 'HEAD').decode().strip()

    def run_once(self):
        program = 'import json; print(json.dumps(dict(result=sum([1, 3]), note=' + repr(SENTINEL) + ')))'
        task = digest(json.dumps({'program': program, 'python': sys.version}).encode())
        self.runs += 1
        observation = subprocess.run([sys.executable, '-c', program], capture_output=True,
                                     check=True, timeout=10).stdout
        return task, observation

    def test_raw_git_history_outlives_removal(self):
        _, raw = self.run_once()
        f = self.repo / 'raw.json'
        f.write_bytes(raw)
        old = self.commit('store raw synthetic observation')
        f.unlink()
        self.commit('remove raw observation from current tree')
        self.assertFalse(f.exists())
        self.assertEqual(self.git('show', f'{old}:raw.json'), raw)
        self.assertIn(SENTINEL.encode(), self.git('show', f'{old}:raw.json'))

    def test_pointer_only_regrade_and_invalidation(self):
        task, raw = self.run_once()
        identity = digest(raw)
        evidence = self.private / identity
        with os.fdopen(os.open(evidence, os.O_CREAT | os.O_EXCL | os.O_WRONLY, 0o600), 'wb') as f:
            f.write(raw)
        receipt = {'task_sha256': task, 'artifact_sha256': identity, 'status': 'historical'}
        (self.repo / 'receipt.json').write_text(json.dumps(receipt), encoding='utf-8')
        commit = self.commit('record scoped evidence identity only')
        stored = json.loads(self.git('show', f'{commit}:receipt.json'))
        self.assertEqual(stored, receipt)
        self.assertNotIn(SENTINEL.encode(), self.git('show', f'{commit}:receipt.json'))
        raw_blob = self.git('hash-object', '--stdin', data=raw).strip().decode()
        objects = self.git('rev-list', '--objects', '--all').decode().splitlines()
        self.assertNotIn(raw_blob, [line.split(' ', 1)[0] for line in objects])
        self.assertNotIn(SENTINEL.encode(), self.git('log', '-p', '--all'))

        def regrade(required_task, field, expected):
            if stored['task_sha256'] != required_task:
                return 'UNKNOWN'
            try:
                data = evidence.read_bytes()
                if digest(data) != stored['artifact_sha256']:
                    return 'UNKNOWN'
                observed = json.loads(data)
                if field not in observed:
                    return 'UNKNOWN'
                return 'PASS' if observed[field] == expected else 'FAIL'
            except (OSError, ValueError):
                return 'UNKNOWN'

        self.assertEqual(regrade(task, 'result', 4), 'PASS')
        self.assertEqual(regrade(task, 'note', SENTINEL), 'PASS')
        self.assertEqual(regrade(task, 'result', 5), 'FAIL')
        self.assertEqual(regrade(task, 'elapsed_ns', 1), 'UNKNOWN')
        self.assertEqual(regrade('0' * 64, 'result', 4), 'UNKNOWN')
        self.assertEqual(self.runs, 1)
        self.assertEqual(evidence.read_bytes(), raw)
        self.assertEqual(self.git('rev-parse', 'HEAD').decode().strip(), commit)
        self.assertEqual(self.git('status', '--porcelain'), b'')
        evidence.write_bytes(b'{}')
        self.assertEqual(regrade(task, 'result', 4), 'UNKNOWN')
        evidence.unlink()
        self.assertEqual(regrade(task, 'result', 4), 'UNKNOWN')
        self.assertEqual(self.runs, 1)


if __name__ == '__main__':
    unittest.main(verbosity=2)
