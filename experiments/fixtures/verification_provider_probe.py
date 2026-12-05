"""Disposable CLI example: prove a project-owned verification recipe, not a generic runner."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

APP = '''import json, sys
from pathlib import Path
root = Path(sys.argv[1])
command = sys.argv[2]
if command == 'init':
    root.mkdir()
    (root / 'state.json').write_text('{}')
    print('READY')
elif command == 'doctor':
    state = json.loads((root / 'state.json').read_text())
    assert isinstance(state, dict)
    print('fixture-v1 usable')
elif command == 'put':
    key, value = sys.argv[3:5]
    state = json.loads((root / 'state.json').read_text())
    if '--dry-run' not in sys.argv:
        state[key] = value
        (root / 'state.json').write_text(json.dumps(state))
    print('accepted', key)
elif command == 'get':
    print(json.loads((root / 'state.json').read_text())[sys.argv[3]])
'''
FAULT = "if '--dry-run' not in sys.argv:"


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


class ProviderProof(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.app = self.root / 'app.py'
        self.evidence = self.root / 'evidence'
        self.evidence.mkdir()
        self.app.write_text(APP)
        self.expected = sha(self.app)

    def call(self, state, *args):
        return subprocess.run([sys.executable, str(self.app), str(state), *args],
                              capture_output=True, text=True, timeout=5)

    def launch(self, state):
        self.assertFalse(state.exists())
        p = self.call(state, 'init')
        self.assertEqual((p.returncode, p.stdout.strip()), (0, 'READY'))

    def doctor(self, state, expected):
        self.assertEqual(sha(self.app), expected)
        p = self.call(state, 'doctor')
        self.assertEqual((p.returncode, p.stdout.strip()), (0, 'fixture-v1 usable'))

    def drive(self, state, evidence_name):
        target = state / 'state.json'
        before = target.read_bytes()
        put = self.call(state, 'put', 'example', '42', '--dry-run')
        after = target.read_bytes()
        receipt = dict(action=['put', 'example', '42', '--dry-run'],
                       exit=put.returncode, stdout=put.stdout,
                       before=before.decode(), after=after.decode(),
                       subject_sha256=sha(self.app))
        try:
            self.assertEqual(put.returncode, 0)
            self.assertEqual(after, before, 'dry-run unexpectedly changed state')
            put = self.call(state, 'put', 'example', '42')
            get = self.call(state, 'get', 'example')
            receipt['write_readback'] = dict(put_exit=put.returncode, get_exit=get.returncode,
                                              get_stdout=get.stdout, state=target.read_text())
            self.assertEqual((put.returncode, get.returncode, get.stdout.strip()), (0, 0, '42'))
            self.assertEqual(json.loads(target.read_text()), {'example': '42'})
        finally:
            with (self.evidence / evidence_name).open('x') as stream:
                json.dump(receipt, stream)

    def run_recipe(self, evidence_name, expected):
        with tempfile.TemporaryDirectory(dir=self.root) as scratch:
            state = Path(scratch) / 'data'
            self.launch(state)
            self.doctor(state, expected)
            self.drive(state, evidence_name)

    def test_real_cli_and_cleanup(self):
        self.run_recipe('good.json', self.expected)
        self.assertEqual(sorted(p.name for p in self.root.iterdir()), ['app.py', 'evidence'])
        proof = json.loads((self.evidence / 'good.json').read_text())
        self.assertEqual(proof['write_readback']['get_stdout'].strip(), '42')
        self.assertEqual(json.loads(proof['write_readback']['state']), {'example': '42'})

    def test_dry_run_red_then_repair(self):
        self.app.write_text(APP.replace(FAULT, 'if True:'))
        with self.assertRaisesRegex(AssertionError, 'dry-run unexpectedly changed state'):
            self.run_recipe('red.json', sha(self.app))
        self.assertTrue((self.evidence / 'red.json').is_file())
        self.assertEqual(sorted(p.name for p in self.root.iterdir()), ['app.py', 'evidence'])
        red = json.loads((self.evidence / 'red.json').read_text())
        self.assertEqual(red['exit'], 0)
        self.assertNotEqual(red['before'], red['after'])
        self.app.write_text(APP)
        self.run_recipe('green.json', self.expected)
        self.assertTrue((self.evidence / 'red.json').is_file())
        self.assertTrue((self.evidence / 'green.json').is_file())

    def test_ready_marker_is_not_doctor(self):
        state = self.root / 'state'
        self.launch(state)
        (state / 'state.json').unlink()
        with self.assertRaises(AssertionError):
            self.doctor(state, self.expected)

    def test_wrong_revision_is_not_doctor(self):
        state = self.root / 'state'
        self.launch(state)
        self.app.write_text(APP + '\n# another build\n')
        with self.assertRaises(AssertionError):
            self.doctor(state, self.expected)


if __name__ == '__main__':
    unittest.main(verbosity=2)
