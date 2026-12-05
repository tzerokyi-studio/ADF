"""Cross-owner CLI regression: ambiguous wire evidence must not change decisions."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

HERE = Path(__file__).resolve().parent


def call(owner, payload):
    with tempfile.TemporaryDirectory() as tmp:
        path = Path(tmp) / 'input.json'
        path.write_bytes(payload.encode() if isinstance(payload, str) else payload)
        proc = subprocess.run([sys.executable, str(HERE / owner), str(path)],
                              cwd=tmp, capture_output=True, text=True)
        if proc.stderr:
            raise AssertionError(proc.stderr)
        return proc.returncode, json.loads(proc.stdout)


def batch():
    return dict(schema='adf/batch-plan@1', budget_ms=30,
                units=[dict(id='a', estimate_ms=10, depends_on=[], acceptance='observed',
                            reads=[], writes=[], footprint_complete=True, reuse_allowed=True)],
                resume=dict(snapshot='a'*64, scope='fixture', evidence=[]))


def premise():
    contract = 'b'*64
    return dict(schema='adf/premise-review@1', scope='fixture', gate='behavior',
                premise='same assumption', gate_contract_sha256=contract,
                attempts=[dict(premise='same assumption', gate_contract_sha256=contract,
                               result=dict(revision=c*40, scope='fixture', obligations=[
                                   dict(gate='behavior', verdict='FAIL', sources=['fixture:observed'])]))
                          for c in 'cd'])


class InputBoundaryTests(unittest.TestCase):
    def assert_unknown(self, owner, payload):
        code, result = call(owner, payload)
        self.assertEqual((code, result['decision']), (3, 'UNKNOWN'))
        self.assertNotIn('private-marker', json.dumps(result))

    def test_resume_cannot_hide_failure_with_duplicate_verdict(self):
        owner = 'batch_plan.py'
        r = batch()
        code, initial = call(owner, json.dumps(r))
        self.assertEqual((code, initial['decision']), (0, 'SINGLE'))
        r['resume']['evidence'] = [dict(unit='a', snapshot=r['resume']['snapshot'],
                                        scope='fixture', contract_sha256=initial['resume']['contract_sha256'],
                                        verdict='FAIL', source='fixture:observed')]
        raw = json.dumps(r)
        self.assertEqual(call(owner, raw)[1]['resume']['reused'], [])
        self.assertEqual(call(owner, raw.replace('"FAIL"', '"PASS"'))[1]['decision'], 'NO_PENDING')
        self.assert_unknown(owner, raw.replace('"verdict": "FAIL"', '"verdict": "FAIL", "verdict": "PASS"'))

    def test_premise_cannot_reset_failure_with_duplicate_verdict(self):
        owner = 'premise_review.py'
        raw = json.dumps(premise())
        self.assertEqual(call(owner, raw)[1]['decision'], 'PROBE_PREMISE')
        head, tail = raw.rsplit('"verdict": "FAIL"', 1)
        self.assertEqual(call(owner, head + '"verdict": "PASS"' + tail)[1]['decision'], 'NO_PATTERN')
        self.assert_unknown(owner, head + '"verdict": "FAIL", "verdict": "PASS"' + tail)

    def test_other_ambiguous_inputs_at_both_boundaries(self):
        for owner, data in [('batch_plan.py', batch()), ('premise_review.py', premise())]:
            raw = json.dumps(data)
            for extra in ('"private-marker": NaN', '"private-marker": 1e999',
                          '"private-marker": ' + '['*129 + '0' + ']'*129,
                          '"private-marker": {"a": 1, "\\u0061": 2}'):
                with self.subTest(owner=owner, extra=extra[:60]):
                    self.assert_unknown(owner, raw[:-1] + ', ' + extra + '}')
            with self.subTest(owner=owner, extra='invalid UTF-8'):
                self.assert_unknown(owner, b'\xff')
            with self.subTest(owner=owner, extra='invalid JSON'):
                self.assert_unknown(owner, raw[:-1])


if __name__ == '__main__':
    unittest.main()
