#!/usr/bin/env python3
"""Replay a deliberate fault and equivalent rewrite of ADF's source anchor in isolation."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
OWNER = ROOT / 'tools' / 'verify'
FILES = ('source_anchor.py', 'git_delta.py', 'test_source_anchor.py')
TEST = 'test_source_anchor.SourceAnchorTests.test_change_outside_cited_range'
NEEDLE = b'same = original == candidate'
FAULT = b'same = candidate is not None and text_lines(original)[start - 1:end] == text_lines(candidate)[start - 1:end]'
EQUIVALENT = b'same = not (original != candidate)'


def run():
    original = {name: (OWNER / name).read_bytes() for name in FILES}
    if original[FILES[0]].count(NEEDLE) != 1:
        raise ValueError('fixture mutation no longer fits source; inspect and update deliberately')
    env = dict(os.environ, PYTHONDONTWRITEBYTECODE='1')
    with tempfile.TemporaryDirectory(prefix='adf-sensitivity-') as tmp:
        root = Path(tmp)

        def command(*args):
            return subprocess.run(args, cwd=root, env=env, capture_output=True, text=True, timeout=30)

        def git(*args):
            result = command('git', *args)
            result.check_returncode()
            return result.stdout.strip()

        def commit(label):
            git('add', '--', *FILES)
            git('commit', '-qm', label)
            return git('rev-parse', 'HEAD')

        def set_source(data):
            (root / FILES[0]).write_bytes(data)

        def test(*names):
            result = command(sys.executable, '-B', '-m', 'unittest', '-v', *names)
            return dict(exit=result.returncode, log=result.stdout + result.stderr)

        def anchor(rev, path):
            result = command(sys.executable, '-B', str(OWNER / 'source_anchor.py'),
                             '--repo', str(root), '--base', base, '--revision', rev,
                             '--path', path, '--start', '1', '--end', '1')
            return dict(exit=result.returncode, observation=json.loads(result.stdout))

        git('init', '-q', '--template=')
        git('config', 'user.name', 'Fixture')
        git('config', 'user.email', 'fixture@example.invalid')
        git('config', 'commit.gpgsign', 'false')
        for name, data in original.items():
            (root / name).write_bytes(data)
        base = commit('baseline')
        baseline = test(TEST)
        if baseline['exit'] != 0 or 'Ran 1 test' not in baseline['log']:
            raise RuntimeError('baseline focused test did not pass')
        set_source(original[FILES[0]].replace(NEEDLE, FAULT))
        broken = commit('deliberate fault: only compare cited lines')
        changed = anchor(broken, FILES[0])
        same_test = anchor(broken, FILES[2])
        negative = test(TEST)
        if (changed['exit'] != 2 or same_test['exit'] != 0 or negative['exit'] != 1
                or 'Ran 1 test' not in negative['log']
                or 'AssertionError: \'PASS\' != \'FAIL\'' not in negative['log']
                or 'FAILED (failures=1)' not in negative['log']):
            raise RuntimeError('the intended behavior failure was not observed')
        set_source(original[FILES[0]].replace(NEEDLE, EQUIVALENT))
        equivalent = commit('behavior-preserving expression rewrite')
        neutral = test(TEST)
        if neutral['exit'] != 0 or 'Ran 1 test' not in neutral['log']:
            raise RuntimeError('equivalent rewrite did not pass the same focused test')
        set_source(original[FILES[0]])
        restored = commit('restore exact original')
        final = test(TEST)
        restored_anchor = anchor(restored, FILES[0])
        if (restored_anchor['exit'] != 0 or final['exit'] != 0 or 'Ran 1 test' not in final['log']
                or git('rev-parse', base + '^{tree}') != git('rev-parse', restored + '^{tree}')
                or any((root / name).read_bytes() != data for name, data in original.items())
                or any((OWNER / name).read_bytes() != data for name, data in original.items())):
            raise RuntimeError('exact restoration or final verification failed')
        return dict(verdict='PASS', revisions=dict(baseline=base, broken=broken, equivalent=equivalent, restored=restored),
                    sources={name: hashlib.sha256(data).hexdigest() for name, data in original.items()},
                    baseline=baseline, fault=negative, equivalent=neutral, restored=final,
                    fault_anchor=changed, test_anchor=same_test,
                    restored_anchor=restored_anchor)


if __name__ == '__main__':
    try:
        result = run()
    except (OSError, ValueError, RuntimeError, subprocess.SubprocessError) as exc:
        print(json.dumps({'verdict': 'UNKNOWN', 'reason': str(exc)}))
        raise SystemExit(3)
    print(json.dumps(result, indent=2))
