import json
from dataclasses import FrozenInstanceError
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

from git_delta import ChangeObservation, observe, observe_change, observe_snapshots, observe_snapshot_change
from rust_gate import bind_change, evaluate


class ChangeHandoffTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.base = self.root / 'base'
        self.target = self.root / 'target'
        self.base.mkdir()
        (self.base / 'old.rs').write_text('fn main() {}\n')
        shutil.copytree(self.base, self.target)

    def git(self, *args):
        return subprocess.check_output(['git', '-C', str(self.target), *args]).decode().strip()

    def commit(self):
        self.git('add', '-A')
        self.git('commit', '-qm', 'fixture')
        return self.git('rev-parse', 'HEAD')

    def record(self, revision, **overrides):
        return dict(schema='adf/rust-gate@1', revision=revision, scope='fixture',
                    changed_paths=[], change_set_complete=False, policy_complete=True,
                    rust_impact='no', phase='promotion', required=['ui.visual'], evidence=[]) | overrides

    def cli(self, data, *args):
        path = self.root / 'record.json'
        path.write_text(json.dumps(data))
        p = subprocess.run([sys.executable, str(Path(__file__).with_name('rust_gate.py')),
                            str(path), *args], capture_output=True, text=True)
        return p.returncode, json.loads(p.stdout)

    def test_git_producer_to_gate(self):
        self.git('init', '-q')
        self.git('config', 'user.name', 'Fixture')
        self.git('config', 'user.email', 'fixture@example.invalid')
        base = self.commit()
        (self.target / 'old.rs').rename(self.target / 'new.txt')
        head = self.commit()
        delta = observe_change(self.target, base, head)
        self.assertIsInstance(delta, ChangeObservation)
        self.assertEqual(delta.record(), observe(self.target, base, head))
        self.assertEqual(set(delta.changed_paths), {'old.rs', 'new.txt'})
        code, result = self.cli(self.record(head), '--repo', str(self.target), '--base', base)
        self.assertEqual(code, 3)
        self.assertEqual(result['observed_delta'], delta.record())
        self.assertEqual([g['gate'] for g in result['obligations']],
                         ['rust.fmt', 'rust.clippy', 'rust.test', 'rust.build', 'ui.visual'])

    def test_actual_git_change_reaches_parent_cli_without_manual_gate_copy(self):
        self.git('init','-q')
        self.git('config','user.name','Fixture')
        self.git('config','user.email','fixture@example.invalid')
        base=self.commit()
        (self.target/'old.rs').rename(self.target/'new.txt')
        head=self.commit()
        parent=dict(schema='adf/mission-gate@1',revision=head,scope='fixture',
            policy_complete=True,scope_complete=True,
            facts=dict.fromkeys(('ui_change','rust_effect','capability_change',
                                 'external_impact','preservation_claim'),'no'),
            required=['delivery'],evidence=[])
        mission=self.root/'mission.json'
        mission.write_text(json.dumps(parent))
        code,result=self.cli(self.record(head),'--repo',str(self.target),
                             '--base',base,'--mission',str(mission))
        self.assertEqual(code,3)
        self.assertEqual(result['rust_owner']['rust_impact'],'yes')
        self.assertEqual(set(result['observed_delta']['changed_paths']),{'old.rs','new.txt'})
        self.assertEqual({x['gate']:x['verdict'] for x in result['mission']['obligations']},
                         {'delivery':'UNKNOWN','inherited.rust':'UNKNOWN'})
        parent['scope']='wrong'
        mission.write_text(json.dumps(parent))
        code,result=self.cli(self.record(head),'--repo',str(self.target),
                             '--base',base,'--mission',str(mission))
        self.assertEqual(code,3)
        self.assertNotIn('observed_delta',result)

    def test_snapshot_producer_to_gate_without_git(self):
        (self.target / 'old.rs').unlink()
        self.assertFalse((self.target / '.git').exists())
        delta = observe_snapshot_change(self.base, self.target)
        self.assertEqual(delta.record(), observe_snapshots(self.base, self.target))
        self.assertEqual(delta.kind, 'file-snapshot')
        code, result = self.cli(self.record(delta.revision), '--repo', str(self.target),
                                '--snapshot-base', str(self.base))
        self.assertEqual(code, 3)
        self.assertEqual(result['observed_delta'], delta.record())
        self.assertEqual(result['rust_impact'], 'yes')
        self.assertEqual(len(result['obligations']), 5)
        code, result = self.cli(self.record('a' * 64), '--repo', str(self.target),
                                '--snapshot-base', str(self.base))
        self.assertEqual(code, 3)
        self.assertFalse(result['close_allowed'])

    def test_immutable_observation_and_explicit_boundary(self):
        delta = observe_snapshot_change(self.base, self.target)
        data = self.record(delta.revision, policy_complete=False)
        with self.assertRaises(FrozenInstanceError):
            delta.revision = 'a' * 64
        serialized = delta.record()
        serialized['changed_paths'].append('fake.rs')
        self.assertEqual(delta.changed_paths, ())
        bound = bind_change(data, delta)
        self.assertFalse(data['change_set_complete'])
        self.assertTrue(bound['change_set_complete'])
        self.assertFalse(bound['policy_complete'])
        self.assertEqual(bound['required'], data['required'])
        self.assertEqual(bound['evidence'], data['evidence'])
        with self.assertRaises(ValueError):
            evaluate(bound)
        with self.assertRaises(ValueError):
            bind_change(data, serialized | {'policy_complete': True})

    def test_reject_wrong_revision_and_malformed_observation(self):
        delta = observe_snapshot_change(self.base, self.target)
        with self.assertRaises(ValueError):
            bind_change(self.record('a' * 64), delta)
        for args in [('main', 'a' * 40, ()), ('a' * 40, 'b' * 40, []),
                     ('a' * 40, 'b' * 40, ('',)), ('a' * 40, 'b' * 40, (), 'file-snapshot'),
                     ('a' * 40, 'b' * 40, (), 'untrusted')]:
            with self.subTest(args=args), self.assertRaises(ValueError):
                ChangeObservation(*args)

    def test_matching_evidence_retains_failure(self):
        (self.target / 'old.rs').unlink()
        delta = observe_snapshot_change(self.base, self.target)
        gates = ['rust.fmt', 'rust.clippy', 'rust.test', 'rust.build', 'ui.visual']
        proof = [dict(gate=gate, revision=delta.revision, scope='fixture', verdict='PASS', source='synthetic-fixture')
                 for gate in gates]
        data = self.record(delta.revision, evidence=proof)
        self.assertTrue(evaluate(bind_change(data, delta))['close_allowed'])
        data['evidence'].append(proof[0] | {'verdict': 'FAIL'})
        self.assertFalse(evaluate(bind_change(data, delta))['close_allowed'])


if __name__ == '__main__':
    unittest.main()
