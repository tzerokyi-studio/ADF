"""Check factual boundaries used in a manually simplified technical explanation."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
PLANNER = ROOT / 'tools/analyze/batch_plan.py'
HELPER = ROOT / 'tools/verify/evidence_json.py'


def blob(path):
    raw = path.read_bytes()
    return hashlib.sha1(f'blob {len(raw)}\0'.encode() + raw).hexdigest()


class ExplanationTests(unittest.TestCase):
    def plan(self, read, complete=True):
        def unit(name, reads, writes, known):
            return dict(id=name, depends_on=[], acceptance=name, estimate_ms=None,
                        reads=reads, writes=writes, footprint_complete=known)
        record = dict(schema='adf/batch-plan@1', budget_ms=None, units=[
            unit('writer', [], ['dir'], True), unit('reader', [read], [], complete)])
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / 'plan.json'
            path.write_text(json.dumps(record))
            proc = subprocess.run([sys.executable, str(PLANNER), str(path)],
                                  capture_output=True, text=True, check=True, timeout=10)
            return json.loads(proc.stdout)

    def test_exact_resource_names_not_path_inference(self):
        self.assertEqual(blob(PLANNER), 'f054d338c598657aba37876d2133eb3a6b3c6aa5')
        self.assertEqual(blob(HELPER), '2f1fbc3dcc03317f25d33c79f73ecb786bb73609')
        self.assertEqual(self.plan('dir')['independent_pairs'], [])
        result = self.plan('dir/file')
        self.assertEqual(result['independent_pairs'], [['writer', 'reader']])
        self.assertIn('no execution or acceptance proof', result['boundary'])

    def test_unknown_footprint_is_not_independence(self):
        self.assertEqual(self.plan('unrelated', complete=False)['independent_pairs'], [])
        self.assertEqual(self.plan('unrelated', complete=True)['independent_pairs'],
                         [['writer', 'reader']])

    def test_comment_can_be_machine_input(self):
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / 'sample.py'
            raw = b'# coding: latin-1\nprint("caf\xe9")\n'
            path.write_bytes(raw)
            def invoke():
                return subprocess.run([sys.executable, str(path)], capture_output=True,
                                      timeout=5)
            original = invoke()
            self.assertEqual(original.returncode, 0)
            self.assertEqual(original.stdout.decode('utf-8').strip(), 'caf\u00e9')
            path.write_bytes(raw.split(b'\n', 1)[1])
            broken = invoke()
            self.assertNotEqual(broken.returncode, 0)
            self.assertIn(b'SyntaxError', broken.stderr)
            path.write_bytes(raw)
            self.assertEqual(invoke().stdout, original.stdout)


if __name__ == '__main__':
    unittest.main(verbosity=2)
