import copy
import hashlib
import inspect
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from premise_review import analyze

CONTRACT = 'a' * 64


def attempt(rev, verdict='FAIL', *, premise='case-sensitive keys suffice', scope='fixture', contract=CONTRACT, sources=('fixture:observation',)):
    return dict(premise=premise, gate_contract_sha256=contract,
                result=dict(revision=rev, scope=scope, obligations=[dict(gate='behavior', verdict=verdict, sources=list(sources))]))


def record(*attempts):
    return dict(schema='adf/premise-review@1', scope='fixture', gate='behavior',
                premise='case-sensitive keys suffice', gate_contract_sha256=CONTRACT, attempts=list(attempts))


A, B, C, D = (x * 40 for x in 'bcde')


class PremiseReviewTests(unittest.TestCase):
    def test_distinct_fixes_trigger_not_duplicate_logs(self):
        self.assertEqual(analyze(record(attempt(A), attempt(A)))['decision'], 'NO_PATTERN')
        r = analyze(record(attempt(A), attempt(A), attempt(B)))
        self.assertEqual(r['decision'], 'PROBE_PREMISE')
        self.assertEqual(r['failed_revisions'], [A, B])

    def test_unknown_is_not_failure(self):
        r = analyze(record(attempt(A), attempt(B, 'UNKNOWN'), attempt(C, sources=())))
        self.assertEqual(r['decision'], 'NO_PATTERN')
        self.assertEqual(r['unknown_revisions'], [B, C])

    def test_scope_premise_and_contract_not_mixed(self):
        r = analyze(record(attempt(A), attempt(B, scope='elsewhere'), attempt(C, premise='other'), attempt(D, contract='f' * 64)))
        self.assertEqual(r['failed_revisions'], [A])

    def test_pass_resets_and_old_receipt_replay_does_not_reset(self):
        r = analyze(record(attempt(A), attempt(B, 'PASS'), attempt(C), attempt(D), attempt(B, 'PASS'), attempt(A)))
        self.assertEqual(r['failed_revisions'], [C, D])
        self.assertEqual(r['decision'], 'PROBE_PREMISE')
        self.assertEqual(analyze(record(attempt(A), attempt(B), attempt(C, 'PASS')))['decision'], 'NO_PATTERN')

    def test_conflicting_or_malformed_observations(self):
        with self.assertRaises(ValueError):
            analyze(record(attempt(A), attempt(A, 'PASS')))
        r = record(attempt(A)); r['attempts'][0]['result']['obligations'] *= 2
        with self.assertRaises(ValueError):
            analyze(r)

    def test_gate_identity_not_aggregate_verdict(self):
        r = record(attempt(A), attempt(B)); r['attempts'][1]['result']['obligations'][0]['gate'] = 'unrelated'
        self.assertEqual(analyze(r)['decision'], 'NO_PATTERN')
        self.assertEqual(analyze(r)['unknown_revisions'], [B])

    def test_actual_failed_fixes_and_discriminating_probe(self):
        def sorted_keys(data):
            return sorted(set(data))

        def trimmed_keys(data):
            return sorted(set(s.strip() for s in data))

        def normalized_keys(data):
            return sorted(set(s.strip().casefold() for s in data))

        def observe(fn):
            rev = hashlib.sha256(inspect.getsource(fn).encode()).hexdigest()
            verdict = 'PASS' if fn(['ALICE', 'alice']) == ['alice'] else 'FAIL'
            observation = attempt(rev, verdict, sources=(f'fixture:{fn.__name__}:known-answer',))
            data = dict(schema='adf/rust-gate@1', revision=rev, scope='fixture',
                        change_set_complete=True, policy_complete=True, changed_paths=[],
                        rust_impact='no', phase='iteration', required=['behavior'],
                        evidence=[dict(gate='behavior', revision=rev, scope='fixture', verdict=verdict,
                                       source=f'fixture:{fn.__name__}:known-answer')])
            with tempfile.TemporaryDirectory() as tmp:
                path = Path(tmp) / 'gate.json'; path.write_text(json.dumps(data))
                tool = Path(__file__).resolve().parents[1] / 'verify' / 'rust_gate.py'
                p = subprocess.run([sys.executable, str(tool), str(path)], capture_output=True, text=True)
                self.assertEqual(p.returncode, 0 if verdict == 'PASS' else 2, p.stderr)
                observation['result'] = json.loads(p.stdout)
            return observation

        a, b = map(observe, (sorted_keys, trimmed_keys))
        self.assertEqual(analyze(record(a, b))['decision'], 'PROBE_PREMISE')
        self.assertNotEqual('ALICE', 'alice')
        self.assertEqual('ALICE'.casefold(), 'alice'.casefold())
        fixed = observe(normalized_keys)
        self.assertEqual(fixed['result']['obligations'][0]['verdict'], 'PASS')
        self.assertEqual(analyze(record(a, b, fixed))['decision'], 'NO_PATTERN')

    def test_cli_and_nonmutation(self):
        r = record(attempt(A), attempt(B)); before = copy.deepcopy(r)
        self.assertEqual(analyze(r), analyze(r)); self.assertEqual(r, before)
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / 'record.json'
            for data, code, decision in [(r, 0, 'PROBE_PREMISE'), ({}, 3, 'UNKNOWN')]:
                path.write_text(json.dumps(data))
                p = subprocess.run([sys.executable, str(Path(__file__).with_name('premise_review.py')), str(path)], capture_output=True, text=True)
                self.assertEqual(p.returncode, code, p.stderr)
                self.assertEqual(json.loads(p.stdout)['decision'], decision)


if __name__ == '__main__':
    unittest.main()
