from contextlib import redirect_stdout
import io
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

from report_gate import assess, main

TOOL = Path(__file__).with_name('report_gate.py')
URL = 'https://example.test/'


def semgrep(*levels):
    return {'results': [{'extra': {'severity': level}} for level in levels],
            'errors': [], 'paths': {'scanned': ['app.py']}}


def axe(*levels):
    return [{'url': URL, 'violations': [{'impact': level} for level in levels]}]


CASES = [
    ('semgrep', semgrep(), 0), ('semgrep', semgrep('INFO', 'WARNING', 'LOW', 'MEDIUM'), 0),
    ('axe', axe(), 0), ('axe', axe('minor', 'moderate'), 0),
    *[('semgrep', semgrep('WARNING', level), 2) for level in ('ERROR', 'HIGH', 'CRITICAL')],
    *[('axe', axe('minor', 'moderate') + axe(level), 2) for level in ('serious', 'critical')],
    ('semgrep', semgrep() | {'errors': [{'message': 'Scan failed'}]}, 3),
    ('semgrep', semgrep() | {'paths': {'scanned': []}}, 3),
    ('semgrep', {'results': [], 'errors': []}, 3),
    ('semgrep', semgrep() | {'errors': None}, 3),
    ('semgrep', semgrep() | {'results': None}, 3),
    ('semgrep', semgrep('UNKNOWN'), 3),
    ('semgrep', semgrep() | {'results': [None]}, 3),
    *[('axe', report, 3) for report in ([], [{}], [None], {'violations': []},
       [{'violations': None}], [{'violations': [None]}], axe(None), axe('UNKNOWN'),
       axe('critical') + [{}], [{'url': 'chrome-error://chromewebdata/', 'violations': []}],
       [{'url': 'not a URL', 'violations': []}], [{'violations': []}])],
    *[(tool, raw, 3) for tool in ('semgrep', 'axe') for raw in ('', '{', 'null', '{}')],
]


class ReportGateTests(unittest.TestCase):
    def run_case(self, tool, report, expected, *, targets=None, scanner_exit=0):
        if targets is None:
            targets = ['app.py'] if tool == 'semgrep' else [URL]
        with tempfile.TemporaryDirectory() as tmp:
            r, t = Path(tmp) / 'report.json', Path(tmp) / 'targets.json'
            r.write_text(report if isinstance(report, str) else json.dumps(report))
            t.write_text(json.dumps(targets))
            output = io.StringIO()
            with patch.object(sys, 'argv', [str(TOOL), tool, str(r), '--targets', str(t),
                                             '--scanner-exit', str(scanner_exit)]), redirect_stdout(output):
                code = main()
            self.assertEqual(code, expected)
            result = json.loads(output.getvalue())
            self.assertEqual(result['verdict'], {0: 'PASS', 2: 'FAIL', 3: 'UNKNOWN'}[expected])
            return result

    def test_upstream_cases(self):
        for tool, report, expected in CASES:
            with self.subTest(tool=tool, report=report):
                self.run_case(tool, report, expected)

    def test_counts_and_redaction(self):
        report = semgrep('WARNING', 'HIGH', 'ERROR')
        report['results'][1]['extra']['message'] = 'secret-fixture-value'
        result = self.run_case('semgrep', report, 2)
        self.assertEqual((result['finding_count'], result['blocking_count']), (3, 2))
        self.assertNotIn('secret-fixture-value', json.dumps(result))

    def test_coverage_and_nonzero_scanner(self):
        for targets in ([], ['other.py'], ['app.py', 'other.py'], ['app.py', 'app.py']):
            self.run_case('semgrep', semgrep(), 3, targets=targets)
        self.run_case('axe', axe(), 3, targets=[URL, 'https://example.test/checkout'])
        self.run_case('semgrep', semgrep(), 3, scanner_exit=1)
        self.run_case('semgrep', semgrep() | {'paths': {'scanned': [None]}}, 3)
        self.run_case('axe', [{'url': 'https://', 'violations': []}], 3, targets=['https://'])
        self.run_case('axe', axe() + [{'url': 'https://example.test/checkout', 'violations': []}], 0,
                      targets=[URL, 'https://example.test/checkout'])

    def test_repeat_is_read_only(self):
        report = semgrep('HIGH')
        before = json.dumps(report)
        self.assertEqual(assess('semgrep', report, ['app.py'], 0), assess('semgrep', report, ['app.py'], 0))
        self.assertEqual(json.dumps(report), before)

    def test_invocation_errors(self):
        for args in ([], ['axe'], ['other', 'report.json'], ['axe', 'missing.json', '--targets', 'missing.json', '--scanner-exit', '0']):
            output = io.StringIO()
            with patch.object(sys, 'argv', [str(TOOL), *args]), redirect_stdout(output):
                code = main()
            self.assertEqual(code, 3)
            self.assertEqual(json.loads(output.getvalue())['verdict'], 'UNKNOWN')

    def test_process_exit_codes(self):
        with tempfile.TemporaryDirectory() as tmp:
            r, t = Path(tmp) / 'report.json', Path(tmp) / 'targets.json'
            t.write_text(json.dumps(['app.py']))
            for report, code in [(semgrep(), 0), (semgrep('HIGH'), 2), ({}, 3)]:
                r.write_text(json.dumps(report))
                p = subprocess.run([sys.executable, str(TOOL), 'semgrep', str(r), '--targets', str(t),
                                    '--scanner-exit', '0'], capture_output=True, text=True)
                self.assertEqual(p.returncode, code, p.stderr)
                self.assertEqual(json.loads(p.stdout)['verdict'], {0: 'PASS', 2: 'FAIL', 3: 'UNKNOWN'}[code])


if __name__ == '__main__':
    unittest.main()
