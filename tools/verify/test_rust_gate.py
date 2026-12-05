import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from rust_gate import evaluate

REV = 'a' * 40
SCOPE = 'crate-a/default/linux/pinned-toolchain'


def record(**overrides):
    return dict(schema='adf/rust-gate@1', change_set_complete=True, policy_complete=True,
                revision=REV, scope=SCOPE, changed_paths=['src/lib.rs'], rust_impact='no',
                phase='iteration', required=[], evidence=[]) | overrides


def proof(gate, **overrides):
    return dict(gate=gate, revision=REV, scope=SCOPE, verdict='PASS', source='trusted-test-fixture') | overrides


def proofs(*gates):
    return [proof(g) for g in gates]


BASE = ('rust.fmt', 'rust.clippy', 'rust.test')


class GateTests(unittest.TestCase):
    def test_source_cannot_opt_out(self):
        r = evaluate(record())
        self.assertEqual([x['gate'] for x in r['obligations']], list(BASE))
        self.assertFalse(r['close_allowed'])

    def test_document_only(self):
        r = evaluate(record(changed_paths=['README.md']))
        self.assertEqual(r['obligations'], [])
        self.assertTrue(r['close_allowed'])

    def test_rust_configuration_and_other_inputs(self):
        for path in ['crate/Cargo.toml', 'Cargo.lock', '.cargo/config.toml', 'rust-toolchain.toml', 'clippy.toml']:
            self.assertEqual(evaluate(record(changed_paths=[path]))['rust_impact'], 'yes')
        self.assertEqual(evaluate(record(changed_paths=['shader.glsl'], rust_impact='yes'))['rust_impact'], 'yes')

    def test_fmt_clippy_alone_insufficient(self):
        self.assertFalse(evaluate(record(evidence=proofs(*BASE[:2])))['close_allowed'])
        self.assertTrue(evaluate(record(evidence=proofs(*BASE)))['close_allowed'])

    def test_promotion_delivery_require_build(self):
        for phase in ['promotion', 'delivery']:
            self.assertFalse(evaluate(record(phase=phase, evidence=proofs(*BASE)))['close_allowed'])
            self.assertTrue(evaluate(record(phase=phase, evidence=proofs(*BASE, 'rust.build')))['close_allowed'])

    def test_mission_extra_and_dedup(self):
        r = evaluate(record(required=['rust.fmt', 'ui.visual', 'perf.compare'], evidence=proofs(*BASE, 'ui.visual')))
        self.assertEqual(len(r['obligations']), 5)
        self.assertFalse(r['close_allowed'])
        self.assertTrue(evaluate(record(required=['ui.visual'], evidence=proofs(*BASE, 'ui.visual')))['close_allowed'])

    def test_stale_and_wrong_scope(self):
        for bad in [proof('rust.clippy', revision='b' * 40), proof('rust.clippy', scope='other')]:
            self.assertFalse(evaluate(record(evidence=[proof('rust.fmt'), bad, proof('rust.test')]))['close_allowed'])

    def test_failure_and_unknown(self):
        for state in ['FAIL', 'UNKNOWN']:
            r = evaluate(record(evidence=proofs(*BASE) + [proof('rust.clippy', verdict=state)]))
            self.assertEqual(r['verdict'], state)
            self.assertFalse(r['close_allowed'])

    def test_incomplete_or_unknown(self):
        for changes in [dict(change_set_complete=False), dict(policy_complete=False),
                        dict(revision='main'), dict(scope=''), dict(changed_paths=['asset'], rust_impact='unknown'),
                        dict(evidence=[proof('rust.fmt', source='')])]:
            with self.assertRaises(ValueError):
                evaluate(record(**changes))

    def test_cli(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / 'record.json'
            for data, code, verdict in [(record(), 3, 'UNKNOWN'), (record(evidence=proofs(*BASE)), 0, 'PASS'),
                    (record(evidence=[proof('rust.fmt', verdict='FAIL')]), 2, 'FAIL'), ({}, 3, 'UNKNOWN')]:
                path.write_text(json.dumps(data))
                p = subprocess.run([sys.executable, str(Path(__file__).with_name('rust_gate.py')), str(path)],
                                   capture_output=True, text=True)
                self.assertEqual(p.returncode, code)
                self.assertEqual(json.loads(p.stdout)['verdict'], verdict)


if __name__ == '__main__':
    unittest.main()
