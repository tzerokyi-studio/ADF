import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

TOOL = Path(__file__).with_name('counted_regression.py')
FINDING = {'file': 'panel.rs', 'id': 'UI014', 'fingerprint': 'abc', 'severity': 'migration'}
BASE = {'schema': 'rustify/ui-role-baseline@1', 'policy_sha256': 'p',
        'debt': [{k: FINDING[k] for k in ('file', 'id', 'fingerprint')} | {'count': 1}]}
REPORT = {'schema': 'rustify/ui-role-report@1', 'policy_sha256': 'p'}


class RegressionTests(unittest.TestCase):
    def run_case(self, findings, expected, *, base=None, report=None, scope=True, live=False):
        with tempfile.TemporaryDirectory() as tmp:
            b, r = Path(tmp) / 'base.json', Path(tmp) / 'report.json'
            b.write_text(json.dumps(BASE if base is None else base))
            r.write_text(json.dumps(REPORT | {'findings': findings} | (report or {})))
            cmd = [sys.executable, str(TOOL), str(b), str(r)]
            result = subprocess.run(cmd + (['--same-scope'] if scope else []) + (['--require-live-debt'] if live else []),
                                    capture_output=True, text=True, check=False)
            data = json.loads(result.stdout)
            self.assertEqual((result.returncode, data['verdict']), expected)
            return data

    def test_unchanged(self):
        self.run_case([FINDING], (0, 'PASS'))

    def test_removed(self):
        self.run_case([], (0, 'PASS'))

    def test_live_debt_ratchet(self):
        self.assertNotIn('stale_debt', self.run_case([], (0, 'PASS')))
        self.assertEqual(self.run_case([FINDING], (0, 'PASS'), live=True)['stale_debt'], [])
        self.assertEqual(self.run_case([], (2, 'FAIL'), live=True)['stale_debt'], BASE['debt'])
        changed = FINDING | {'fingerprint': 'other'}
        result = self.run_case([changed], (2, 'FAIL'), live=True)
        self.assertEqual(result['stale_debt'], BASE['debt'])
        self.assertEqual(result['new_findings'][0]['fingerprint'], 'other')
        base = BASE | {'debt': [BASE['debt'][0] | {'count': 3}]}
        self.assertEqual(self.run_case([FINDING], (2, 'FAIL'), base=base, live=True)
                         ['stale_debt'][0]['count'], 2)
        self.run_case([], (3, 'UNKNOWN'), live=True, scope=False)
        self.run_case([], (3, 'UNKNOWN'), live=True, report={'policy_sha256': 'other'})
        result = self.run_case([FINDING | {'severity': 'hard'}], (2, 'FAIL'), live=True)
        self.assertEqual(result['stale_debt'], BASE['debt'])
        self.assertEqual(result['new_findings'][0]['count'], 1)

    def test_duplicate(self):
        data = self.run_case([FINDING, FINDING], (2, 'FAIL'))
        self.assertEqual(data['new_findings'][0]['count'], 1)

    def test_replaced_finding(self):
        self.run_case([FINDING | {'fingerprint': 'other'}], (2, 'FAIL'))

    def test_review_and_owner_exemption(self):
        self.run_case([FINDING, FINDING | {'severity': 'review'},
                       FINDING | {'owner_reason': 'reviewed'}], (0, 'PASS'))

    def test_policy_mismatch(self):
        self.run_case([], (3, 'UNKNOWN'), report={'policy_sha256': 'different'})

    def test_owner_manifest_mismatch(self):
        self.run_case([], (3, 'UNKNOWN'), report={'owner_manifest_sha256': 'changed'})

    def test_duplicate_baseline(self):
        self.run_case([], (3, 'UNKNOWN'), base=BASE | {'debt': BASE['debt'] * 2})

    def test_unconfirmed_scope(self):
        self.run_case([], (3, 'UNKNOWN'), scope=False)

    def test_invalid_severity(self):
        self.run_case([FINDING | {'severity': 'other'}], (3, 'UNKNOWN'))


    def test_hard_findings_cannot_be_grandfathered_or_exempted(self):
        hard = FINDING | {'severity': 'hard'}
        for findings in ([hard], [hard | {'owner_reason': 'reviewed'}], [hard, hard]):
            with self.subTest(findings=findings):
                data = self.run_case(findings, (2, 'FAIL'))
                self.assertEqual(data['new_findings'][0]['count'], len(findings))

    def test_ambiguous_wire_inputs(self):
        base = json.dumps(BASE)
        report = json.dumps(REPORT | {'findings': [FINDING, FINDING]})
        bad_report = report[:-1] + ', "findings": []}'
        bad_base = base.replace('"count": 1', '"count": 1, "count": 2')
        clean_report = json.dumps(REPORT | {'findings': []})
        cases = [
            (base, bad_report),
            (bad_base, report),
            (base, report[:-1] + r', "find\u0069ngs": []}'),
            (base, clean_report[:-1] + ', "extra": NaN}'),
            (base, clean_report[:-1] + ', "extra": 1e999}'),
            (base[:-1] + ', "extra": ' + '[' * 140 + '0' + ']' * 140 + '}', clean_report),
        ]
        with tempfile.TemporaryDirectory() as tmp:
            b, r = Path(tmp) / 'base.json', Path(tmp) / 'report.json'
            for index, (raw_base, raw_report) in enumerate(cases):
                with self.subTest(case=index):
                    b.write_text(raw_base, encoding='utf-8')
                    r.write_text(raw_report, encoding='utf-8')
                    result = subprocess.run([sys.executable, str(TOOL), str(b), str(r), '--same-scope'],
                                            capture_output=True, text=True, timeout=10)
                    self.assertEqual((result.returncode, json.loads(result.stdout)['verdict']), (3, 'UNKNOWN'))

if __name__ == '__main__':
    unittest.main()
