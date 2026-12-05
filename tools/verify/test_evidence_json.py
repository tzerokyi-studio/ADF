import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

from test_rust_gate import BASE, record, proofs
from test_report_gate import semgrep
from test_metric_trial import trial
from test_github_job import contract, bundle


class EvidenceJsonTests(unittest.TestCase):
    def run_cli(self, tool, raw, extra=()):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            path = root / 'input.json'
            path.write_bytes(raw)
            args = []
            for flag, data in extra:
                if isinstance(data, bytes):
                    p = root / (flag[2:] + '.json')
                    p.write_bytes(data)
                    data = str(p)
                args.extend((flag, data))
            command = [sys.executable, str(Path(__file__).with_name(tool + '.py'))]
            if tool == 'report_gate':
                command.append('semgrep')
            p = subprocess.run(command + [str(path)] + args, capture_output=True, text=True, timeout=10)
            return p.returncode, json.loads(p.stdout)

    def test_duplicate_verdict_rust(self):
        good = json.dumps(record(evidence=proofs(*BASE))).encode()
        self.assertEqual(self.run_cli('rust_gate', good)[0], 0)
        ambiguous = good.replace(b'"verdict": "PASS"', b'"verdict": "FAIL", "verdict": "PASS"', 1)
        code, result = self.run_cli('rust_gate', ambiguous)
        self.assertEqual((code, result['verdict'], result['close_allowed']), (3, 'UNKNOWN', False))

    def test_duplicate_findings_report(self):
        good = json.dumps(semgrep()).encode()
        extra = (('--targets', b'["app.py"]'), ('--scanner-exit', '0'))
        self.assertEqual(self.run_cli('report_gate', good, extra)[0], 0)
        ambiguous = good.replace(b'"results": []', b'"results": [{"extra":{"severity":"CRITICAL"}}], "results": []')
        self.assertEqual(self.run_cli('report_gate', ambiguous, extra)[0], 3)

    def test_duplicate_errors_metric(self):
        good = json.dumps(trial()).encode()
        self.assertEqual(self.run_cli('metric_trial', good)[0], 0)
        ambiguous = good.replace(b'"errors": 0', b'"errors": 1, "errors": 0', 1)
        code, result = self.run_cli('metric_trial', ambiguous)
        self.assertEqual((code, result['recommendation']), (3, 'HOLD'))

    def test_ci_contract_and_bundle_inputs(self):
        c, b = contract(), bundle()
        raw = json.dumps(record(scope=c['scope'], phase='promotion')).encode()
        cr, br = json.dumps(c).encode(), json.dumps(b).encode()
        self.assertEqual(self.run_cli('rust_gate', raw, (('--ci-contract', cr), ('--ci-bundle', br)))[0], 0)
        bad_c = cr.replace(b'"workflow_id": 1', b'"workflow_id": 2, "workflow_id": 1')
        bad_b = br.replace(b'"conclusion": "success"', b'"conclusion": "failure", "conclusion": "success"', 1)
        for cc, bb in ((bad_c, br), (cr, bad_b)):
            self.assertEqual(self.run_cli('rust_gate', raw, (('--ci-contract', cc), ('--ci-bundle', bb)))[0], 3)

    def test_invalid_json_and_redaction(self):
        good = json.dumps(record(evidence=proofs(*BASE))).encode()
        for value in (b'NaN', b'Infinity', b'-Infinity', b'1e999', b'[' * 2000 + b']' * 2000, b'"\xff"'):
            with self.subTest(value=value[:20]):
                code, result = self.run_cli('rust_gate', good[:-1] + b', "private-fixture": ' + value + b'}')
                self.assertEqual((code, result['verdict']), (3, 'UNKNOWN'))
                self.assertNotIn('private-fixture', json.dumps(result))

    def test_parser_preserves_valid_data_and_rejects_ambiguous(self):
        from evidence_json import load
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / 'data.json'
            for value in ([], {'a': [1, True, None, 1.5, '한글']}, -5):
                path.write_text(json.dumps(value), encoding='utf-8')
                self.assertEqual(load(path), value)
            for raw in (b'{"a": 1, "\\u0061": 2}', b'[{"a": 1,"a": 1}]', b'{} {}', b'\xff'):
                path.write_bytes(raw)
                with self.assertRaises(ValueError):
                    load(path)
            path.write_bytes(b'{}')
            with patch('evidence_json.MAX_BYTES', 1):
                with self.assertRaises(ValueError):
                    load(path)


if __name__ == '__main__':
    unittest.main()
