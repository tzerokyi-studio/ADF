"""Regression for ambiguous geometry inputs at the actual CLI boundary."""
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[3]
REL = Path('packages/tzaim/verify/geometry.py')
TOKENS = Path('packages/tzaim/design/tokens.json')
HELPER = Path('tools/verify/evidence_json.py')
GOOD = '{"schema":"adf/tzaim-geometry-observation@1","checks":[{"kind":"scroll_lane","reserved_width":14}]}'


class GeometryBoundaryTests(unittest.TestCase):
    def invoke(self, root, raw):
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / 'input.json'
            path.write_bytes(raw.encode() if isinstance(raw, str) else raw)
            p = subprocess.run([sys.executable, str(root / REL), str(path)],
                               capture_output=True, text=True, timeout=10)
            self.assertEqual(p.stderr, '')
            return p.returncode, json.loads(p.stdout)['verdict']

    def test_duplicate_measurements(self):
        for raw in (GOOD.replace('"reserved_width":14', '"reserved_width":13,"reserved_width":14'),
                    GOOD.replace('"reserved_width":14', r'"reserved_width":13,"reserved_\u0077idth":14'),
                    GOOD.replace('"checks":', '"checks":[{"kind":"scroll_lane","reserved_width":13}],"checks":')):
            with self.subTest(raw=raw):
                self.assertEqual(self.invoke(ROOT, raw), (3, 'UNKNOWN'))

    def test_ignored_invalid_values(self):
        for value in ('NaN', '1e999', '[' * 140 + '0' + ']' * 140):
            with self.subTest(value=value[:30]):
                self.assertEqual(self.invoke(ROOT, GOOD[:-1] + ',"extra":' + value + '}'), (3, 'UNKNOWN'))

    def test_duplicate_token_key(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            for rel in (REL, TOKENS, HELPER):
                (root / rel).parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(ROOT / rel, root / rel)
            tokens = root / TOKENS
            raw = tokens.read_text()
            self.assertEqual(raw.count('"width": 4'), 1)
            tokens.write_text(raw.replace('"width": 4', '"width": 5, "width": 4'))
            self.assertEqual(self.invoke(root, GOOD), (3, 'UNKNOWN'))

    def test_valid_controls(self):
        self.assertEqual(self.invoke(ROOT, GOOD), (0, 'PASS'))
        self.assertEqual(self.invoke(ROOT, GOOD.replace('14', '13')), (2, 'FAIL'))
        self.assertEqual(self.invoke(ROOT, GOOD.replace('14', 'true')), (3, 'UNKNOWN'))
        self.assertEqual(self.invoke(ROOT, b'\xff'), (3, 'UNKNOWN'))


if __name__ == '__main__':
    unittest.main()
