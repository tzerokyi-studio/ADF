import copy
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from github_job import assess

REV = 'a' * 40
SCOPE = 'fixture/native-linux'
HEADER = '\n'.join(['##[group]Run set -euo pipefail', 'set -euo pipefail',
                    'cargo fmt --all -- --check', 'cargo clippy -- -D warnings',
                    'cargo test', 'cargo build', 'echo "DONE=$REV"', '##[endgroup]'])
GATES = ['rust.fmt', 'rust.clippy', 'rust.test', 'rust.build']


def contract():
    return dict(schema='adf/github-job@1', repository='fixture/native', workflow_path='.github/workflows/ci.yml',
                workflow_id=1, workflow_blob='b' * 40, event='pull_request', job='native', checkout_step='Checkout',
                verify_step='Verify', scope=SCOPE, revision_prefix='CHECKOUT=', pass_prefix='DONE=',
                reject_markers=['FORMAT_ONLY'], script_group_start=HEADER.splitlines()[0],
                script_sha256=hashlib.sha256(HEADER.encode()).hexdigest(), gates=GATES.copy())


def bundle():
    repository = {'full_name': 'fixture/native'}
    run = dict(id=10, run_attempt=2, head_sha=REV, repository=repository, head_repository=repository,
               path='.github/workflows/ci.yml', workflow_id=1, event='pull_request', status='completed', conclusion='success')
    steps = [dict(name=n, status='completed', conclusion='success') for n in ('Checkout', 'Verify')]
    job = dict(id=20, run_id=10, run_attempt=2, head_sha=REV, name='native', status='completed', conclusion='success', steps=steps)
    log = HEADER + '\nCHECKOUT=' + REV + '\nDONE=' + REV + '\n'
    return dict(run=run, jobs={'total_count': 1, 'jobs': [job]}, workflow_blob='b' * 40, log_job_id=20, log=log)


class GithubJobTests(unittest.TestCase):
    def assertBlocked(self, data, c=None, revision=REV, scope=SCOPE):
        result = assess(contract() if c is None else c, data, revision, scope)
        self.assertNotEqual(result['status'], 'passed')
        self.assertEqual(result['evidence'], [])

    def test_exact_completed_lane(self):
        b = bundle()
        b['log'] = '\n'.join('2026-11-27T01:00:00.000Z \x1b[32m' + line + '\x1b[0m' for line in b['log'].splitlines())
        result = assess(contract(), b, REV, SCOPE)
        self.assertEqual(result['status'], 'passed')
        self.assertEqual([e['gate'] for e in result['evidence']], GATES)
        self.assertTrue(all(e['revision'] == REV and e['scope'] == SCOPE and e['verdict'] == 'PASS'
                            and e['source'].endswith('/runs/10/attempts/2') for e in result['evidence']))

    def test_wrong_scope_or_revision(self):
        self.assertBlocked(bundle(), scope='other')
        self.assertBlocked(bundle(), revision='c' * 40)

    def test_workflow_and_run_identity(self):
        for key, value in [('event', 'push'), ('workflow_id', 2), ('path', 'other'),
                           ('head_repository', {'full_name': 'fork/native'}), ('head_sha', 'c' * 40)]:
            with self.subTest(key=key):
                b = bundle(); b['run'][key] = value; self.assertBlocked(b)
        b = bundle(); b['workflow_blob'] = 'c' * 40; self.assertBlocked(b)

    def test_pending_failed_skipped_cancelled(self):
        for status, conclusion in [('in_progress', None), ('completed', 'failure'),
                                   ('completed', 'skipped'), ('completed', 'cancelled')]:
            with self.subTest(conclusion=conclusion):
                b = bundle(); b['run'].update(status=status, conclusion=conclusion); self.assertBlocked(b)
        b = bundle(); b['jobs']['jobs'][0]['steps'][1]['conclusion'] = 'skipped'; self.assertBlocked(b)

    def test_job_scope_and_completeness(self):
        for key, val in [('id', 21), ('run_id', 11), ('run_attempt', 1), ('head_sha', 'c' * 40), ('name', 'other')]:
            with self.subTest(key=key):
                b = bundle(); b['jobs']['jobs'][0][key] = val; self.assertBlocked(b)
        b = bundle(); b['jobs']['total_count'] = 2; self.assertBlocked(b)
        b = bundle(); b['jobs']['jobs'].append(copy.deepcopy(b['jobs']['jobs'][0])); b['jobs']['total_count'] = 2; self.assertBlocked(b)

    def test_marker_only_format_and_script_drift(self):
        variants = [HEADER, HEADER + '\nCHECKOUT=' + REV + '\nFORMAT_ONLY',
                    bundle()['log'] + 'FORMAT_ONLY\n', bundle()['log'].replace('cargo test', 'true'),
                    bundle()['log'] + 'DONE=' + 'c' * 40 + '\n',
                    HEADER + '\nDONE=' + REV + '\nCHECKOUT=' + REV,
                    HEADER + '\nCHECKOUT=' + REV + '\nprintf DONE=' + REV,
                    bundle()['log'].replace('##[endgroup]', 'missing')]
        for log in variants:
            with self.subTest(log=log):
                b = bundle(); b['log'] = log; self.assertBlocked(b)

    def test_incomplete_or_malformed(self):
        for b in ({}, {'run': None}, bundle() | {'log': None}):
            self.assertBlocked(b)
        c = contract(); c['gates'] = []
        with self.assertRaises(ValueError):
            assess(c, bundle(), REV, SCOPE)

    def run_gate(self, data, b, c=None, omit_contract=False):
        with tempfile.TemporaryDirectory() as tmp:
            paths = [Path(tmp) / n for n in ('record.json', 'contract.json', 'bundle.json')]
            for path, value in zip(paths, (data, contract() if c is None else c, b)):
                path.write_text(json.dumps(value))
            args = [sys.executable, str(Path(__file__).with_name('rust_gate.py')), str(paths[0]), '--ci-bundle', str(paths[2])]
            if not omit_contract:
                args += ['--ci-contract', str(paths[1])]
            p = subprocess.run(args, capture_output=True, text=True)
            return p.returncode, json.loads(p.stdout)

    def test_cli_replaces_self_report_and_preserves_mission_checks(self):
        data = dict(schema='adf/rust-gate@1', change_set_complete=True, policy_complete=True, revision=REV,
                    scope=SCOPE, changed_paths=['src/lib.rs'], rust_impact='yes', phase='promotion', required=[], evidence=[])
        code, result = self.run_gate(data, bundle())
        self.assertEqual(code, 0); self.assertTrue(result['close_allowed'])
        data['evidence'] = [dict(gate=g, revision=REV, scope=SCOPE, verdict='PASS', source='self-report') for g in GATES]
        b = bundle(); b['log'] = HEADER + '\nCHECKOUT=' + REV + '\nFORMAT_ONLY'
        code, result = self.run_gate(data, b)
        self.assertEqual(code, 3); self.assertFalse(result['close_allowed'])
        data['required'] = ['ui.visual']
        code, result = self.run_gate(data, bundle())
        self.assertEqual(code, 3); self.assertFalse(result['close_allowed'])
        self.assertIn('ui.visual', [e['gate'] for e in result['obligations'] if e['verdict'] == 'UNKNOWN'])
        data['required'] = []; data['evidence'] = [dict(gate='rust.test', revision=REV, scope=SCOPE, verdict='FAIL', source='unresolved')]
        code, result = self.run_gate(data, bundle())
        self.assertEqual(code, 2); self.assertFalse(result['close_allowed'])
        code, result = self.run_gate(data, bundle(), omit_contract=True)
        self.assertEqual(code, 3); self.assertFalse(result['close_allowed'])

    def test_ci_requested_even_when_record_claims_no_rust_impact(self):
        data = dict(schema='adf/rust-gate@1', change_set_complete=True, policy_complete=True, revision=REV,
                    scope=SCOPE, changed_paths=[], rust_impact='no', phase='iteration', required=[], evidence=[])
        code, result = self.run_gate(data, {})
        self.assertEqual(code, 3)
        self.assertEqual([e['gate'] for e in result['obligations']], GATES)


if __name__ == '__main__':
    unittest.main()
