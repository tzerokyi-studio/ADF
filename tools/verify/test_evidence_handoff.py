import copy
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

import rust_gate
from test_github_job import contract, bundle, REV, SCOPE, GATES


def record(**overrides):
    return dict(schema='adf/rust-gate@1', change_set_complete=True, policy_complete=True,
                revision=REV, scope=SCOPE, changed_paths=['src/lib.rs'], rust_impact='yes',
                phase='promotion', required=[], evidence=[]) | overrides


def proof(gate, verdict='PASS', **overrides):
    return dict(gate=gate, revision=REV, scope=SCOPE, verdict=verdict, source='fixture') | overrides


class EvidenceHandoffTests(unittest.TestCase):
    def test_ci_binding_does_not_mutate_parent(self):
        data = record(required=['ui.visual'], evidence=[proof('ui.visual')])
        before = copy.deepcopy(data)
        bound, observed = rust_gate.bind_ci(data, contract(), bundle())
        self.assertEqual(data, before)
        self.assertEqual(observed['status'], 'passed')
        self.assertTrue(rust_gate.evaluate(bound)['close_allowed'])
        self.assertEqual(bound['scope'], SCOPE)
        self.assertEqual(bound['required'], ['ui.visual', *GATES])

    def test_failed_or_stale_ci_cannot_reuse_pass(self):
        data = record(evidence=[proof(g) for g in GATES] + [proof('rust.test', 'FAIL')])
        for variant in (bundle() | {'workflow_blob': 'c' * 40},
                        bundle() | {'run': bundle()['run'] | {'conclusion': 'failure'}}):
            bound, observed = rust_gate.bind_ci(data, contract(), variant)
            self.assertNotEqual(observed['status'], 'passed')
            result = rust_gate.evaluate(bound)
            self.assertEqual(result['verdict'], 'FAIL')
            self.assertFalse(result['close_allowed'])
            self.assertEqual([g['gate'] for g in result['obligations'] if g['verdict'] == 'UNKNOWN'],
                             ['rust.fmt', 'rust.clippy', 'rust.build'])

    def test_invalid_mission_blocks_observers(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / 'record.json'
            for invalid in (record(policy_complete=False), record(scope=''), record(schema='other'),
                            record(evidence=[{'gate': 'unused'}]), record(required=[''])):
                path.write_text(json.dumps(invalid))
                with patch.object(sys, 'argv', ['rust_gate', str(path), '--repo', tmp, '--base', REV]), \
                     patch.object(rust_gate, 'observe_change') as observer, patch('builtins.print') as output:
                    self.assertEqual(rust_gate.main(), 3)
                    observer.assert_not_called()
                    self.assertFalse(json.loads(output.call_args.args[0])['close_allowed'])

    def test_selected_ci_lane_reaches_parent_cli(self):
        parent=dict(schema='adf/mission-gate@1',revision=REV,scope=SCOPE,
            policy_complete=True,scope_complete=True,
            facts=dict.fromkeys(('ui_change','rust_effect','capability_change',
                                 'external_impact','preservation_claim'),'no'),
            required=['delivery'],evidence=[proof('delivery'),proof('inherited.rust')])
        with tempfile.TemporaryDirectory() as tmp:
            paths=[Path(tmp)/n for n in ('rust.json','mission.json','contract.json','bundle.json')]
            for path,value in zip(paths,[record(rust_impact='no',changed_paths=['README.md'],
                                 evidence=[proof(g) for g in GATES]),parent,contract(),bundle()]):
                path.write_text(json.dumps(value))
            args=[sys.executable,str(Path(rust_gate.__file__)),str(paths[0]),
                  '--mission',str(paths[1]),'--ci-contract',str(paths[2]),
                  '--ci-bundle',str(paths[3])]
            run=subprocess.run(args,capture_output=True,text=True)
            self.assertEqual(run.returncode,0,run.stdout+run.stderr)
            result=json.loads(run.stdout)
            self.assertTrue(result['mission']['close_allowed'])
            self.assertIn('inherited.rust',[x['gate'] for x in result['mission']['obligations']])
            paths[3].write_text(json.dumps(bundle() | {'workflow_blob':'c'*40}))
            run=subprocess.run(args,capture_output=True,text=True)
            self.assertEqual(run.returncode,3)
            self.assertFalse(json.loads(run.stdout)['close_allowed'])

    def test_change_scope_and_revision_do_not_transfer_old_evidence(self):
        data = record(evidence=[proof(g) for g in GATES])
        for changes in ({'revision': 'b' * 40}, {'scope': 'different'}):
            self.assertFalse(rust_gate.evaluate(data | changes)['close_allowed'])


if __name__ == '__main__':
    unittest.main()
