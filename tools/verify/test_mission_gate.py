import copy
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from itertools import product

from evidence_json import load
from mission_gate import CONTRACT, evaluate

RULES = load(CONTRACT)
REV = 'a' * 40
SCOPE = 'approved scope'
TRIGGERS = list(dict.fromkeys(r['when'] for r in RULES['rules']))
GATES = [r['condition'] for r in RULES['rules']]


def record(**changes):
    return dict(schema='adf/mission-gate@1', revision=REV, scope=SCOPE,
                policy_complete=True, scope_complete=True,
                facts=dict.fromkeys(TRIGGERS, 'no'), required=['mission.result'],
                evidence=[evidence('mission.result')]) | changes


def evidence(gate, verdict='PASS', revision=REV, scope=SCOPE):
    return dict(gate=gate, verdict=verdict, revision=revision, scope=scope,
                source='fixture-observation')


class MissionGateTests(unittest.TestCase):
    def test_every_applicability_combination(self):
        for values in product(('yes', 'no', 'unknown'), repeat=len(TRIGGERS)):
            facts = dict(zip(TRIGGERS, values))
            expected = [r['condition'] for r in RULES['rules'] if facts[r['when']] == 'yes']
            data = record(facts=facts, evidence=[evidence('mission.result')] +
                          [evidence(g) for g in expected])
            actual = evaluate(data, RULES)
            self.assertEqual([r['condition'] for r in actual['active_routes']], expected)
            self.assertEqual(actual['close_allowed'], 'unknown' not in values)
            self.assertEqual([r['gate'] for r in actual['obligations']],
                             ['mission.result'] + expected)

    def test_missing_classification_blocks(self):
        data = record()
        del data['facts']['ui_change']
        result = evaluate(data, RULES)
        self.assertFalse(result['close_allowed'])
        self.assertEqual(result['unresolved_routes'][0]['when'], 'ui_change')

    def test_missing_inherited_gate_cannot_be_omitted_from_required(self):
        for trigger in TRIGGERS:
            gates = [r['condition'] for r in RULES['rules'] if r['when'] == trigger]
            for missing in gates:
                data = record()
                data['facts'][trigger] = 'yes'
                data['evidence'] += [evidence(gate) for gate in gates if gate != missing]
                actual = evaluate(data, RULES)
                self.assertFalse(actual['close_allowed'])
                self.assertEqual(next(row['verdict'] for row in actual['obligations']
                                      if row['gate'] == missing), 'UNKNOWN')
                data['evidence'].append(evidence(missing))
                self.assertTrue(evaluate(data, RULES)['close_allowed'])

    def test_intake_coverage_and_record_are_independent_conditions(self):
        required = ['review.source-a', 'review.source-b', 'preserve.effect-a',
                    'preserve.peripheral-b', 'checkpoint.current']
        data = record(required=required, evidence=[evidence(g) for g in required])
        self.assertTrue(evaluate(data, RULES)['close_allowed'])
        for missing in required:
            partial = data | {'evidence':[e for e in data['evidence'] if e['gate'] != missing]}
            result = evaluate(partial, RULES)
            self.assertFalse(result['close_allowed'])
            self.assertEqual(result['verdict'], 'UNKNOWN')
        loss = data | {'evidence':[evidence(g, 'FAIL' if g == 'preserve.peripheral-b' else 'PASS')
                                   for g in required]}
        self.assertEqual(evaluate(loss, RULES)['verdict'], 'FAIL')
        self.assertFalse(evaluate(data | {'scope_complete':False}, RULES)['close_allowed'])

    def test_ui_design_inheritance_uses_existing_fact_and_design_only_scope(self):
        design = 'inherited.ui.design'
        self.assertEqual(set(TRIGGERS), {'ui_change', 'rust_effect', 'capability_change',
                                        'external_impact', 'preservation_claim'})
        self.assertTrue(evaluate(record(), RULES)['close_allowed'])
        only = record(required=[design], evidence=[])
        self.assertFalse(evaluate(only, RULES)['close_allowed'])
        only['evidence'] = [evidence(design)]
        self.assertTrue(evaluate(only, RULES)['close_allowed'])
        implementation = record()
        implementation['facts']['ui_change'] = 'yes'
        implementation['evidence'] += [evidence('inherited.ui'),
                                       evidence('inherited.ui.fixed-affordance')]
        self.assertFalse(evaluate(implementation, RULES)['close_allowed'])
        implementation['evidence'].append(evidence(design, revision='b'*40))
        self.assertFalse(evaluate(implementation, RULES)['close_allowed'])
        implementation['evidence'].append(evidence(design))
        self.assertTrue(evaluate(implementation, RULES)['close_allowed'])
        implementation['evidence'].append(evidence(design, 'FAIL'))
        self.assertEqual(evaluate(implementation, RULES)['verdict'], 'FAIL')

    def test_invalid_policy_dependency(self):
        for deps in (['unknown'], ['inherited.ui'], ['inherited.rust'],
                     ['inherited.ui.design', 'inherited.ui.design'], 'inherited.ui.design'):
            contract = copy.deepcopy(RULES)
            rule = next(r for r in contract['rules'] if r['condition'] == 'inherited.ui')
            rule['mutation_requires'] = deps
            with self.assertRaises(ValueError):
                evaluate(record(), contract)

    def test_missing_policy_or_scope(self):
        for field in ('policy_complete', 'scope_complete'):
            self.assertFalse(evaluate(record(**{field: False}), RULES)['close_allowed'])

    def test_stale_wrong_scope_and_conflicts(self):
        gate = 'inherited.rust'
        data = record()
        data['facts']['rust_effect'] = 'yes'
        data['evidence'] += [evidence(gate, revision='b' * 40),
                             evidence(gate, scope='other')]
        self.assertEqual(evaluate(data, RULES)['verdict'], 'UNKNOWN')
        data['evidence'].append(evidence(gate))
        self.assertTrue(evaluate(data, RULES)['close_allowed'])
        data['evidence'].append(evidence(gate, 'FAIL'))
        self.assertEqual(evaluate(data, RULES)['verdict'], 'FAIL')
        self.assertFalse(evaluate(data, RULES)['close_allowed'])

    def test_duplicate_obligations_and_known_empty(self):
        gate = 'inherited.rust'
        data = record(required=[gate, gate], evidence=[evidence(gate)])
        data['facts']['rust_effect'] = 'yes'
        result = evaluate(data, RULES)
        self.assertEqual(result['counts']['PASS'], 1)
        self.assertTrue(result['close_allowed'])
        self.assertTrue(evaluate(record(required=[], evidence=[]), RULES)['close_allowed'])

    def test_invalid_contract_and_fact(self):
        contract = copy.deepcopy(RULES)
        contract['rules'].append(contract['rules'][0])
        with self.assertRaises(ValueError):
            evaluate(record(), contract)
        with self.assertRaises(ValueError):
            evaluate(record(facts={'unregistered': 'yes'}), RULES)

    def test_retirement_cli_preserves_parent_and_history_conditions(self):
        root=CONTRACT.parents[2]
        conditions=load(root/'presets/disher.json')['retirement_conditions']
        data=record()
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp)/'mission.json'
            def run(phase):
                path.write_text(json.dumps(data))
                proc=subprocess.run([sys.executable,str(Path(__file__).with_name('mission_gate.py')),
                    str(path),'--retirement-phase',phase],capture_output=True,text=True)
                return proc.returncode,json.loads(proc.stdout)
            self.assertEqual(run('before')[0],3)
            data['evidence'] += [evidence(g) for g in conditions['before']]
            self.assertTrue(run('before')[1]['eligible'])
            self.assertEqual(run('after')[0],3)
            data['evidence'] += [evidence(g) for g in conditions['after']]
            self.assertEqual(run('after')[0],0)
            data['evidence'].append(evidence('retirement.history_retained','FAIL'))
            self.assertEqual(run('after')[0],2)
            data['revision']='b'*40
            self.assertEqual(run('after')[0],3)

    def test_cli_exit_and_actual_canonical_contract(self):
        script = Path(__file__).with_name('mission_gate.py')
        run = subprocess.run([sys.executable, str(script), '--contract'],
                             capture_output=True, text=True, check=True)
        self.assertEqual(json.loads(run.stdout), RULES)
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / 'record.json'
            data = record()
            for expected in (0, 3, 2):
                if expected == 3:
                    data['facts']['rust_effect'] = 'yes'
                if expected == 2:
                    data['evidence'].append(evidence('inherited.rust', 'FAIL'))
                path.write_text(json.dumps(data))
                run = subprocess.run([sys.executable, str(script), str(path)],
                                     capture_output=True, text=True)
                self.assertEqual(run.returncode, expected)
                self.assertEqual(json.loads(run.stdout)['close_allowed'], expected == 0)

if __name__ == '__main__':
    unittest.main()
