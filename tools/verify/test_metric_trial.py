import copy
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from metric_trial import contract_hash, decide

A, B, OUTPUT = 'a' * 40, 'b' * 64, 'c' * 64


def trial(direction='min', before=(100, 101, 99, 102, 98), after=(70, 71, 69, 72, 68)):
    contract = dict(metric='latency', unit='us', scope='fixture', harness_source='fixture:harness',
                    harness_sha256='d' * 64, workload_sha256='e' * 64, environment_sha256='f' * 64,
                    expected_output_sha256=OUTPUT, direction=direction, minimum_delta=10,
                    samples_per_side=5, expected_work=100, required_gates=['behavior'])
    key = contract_hash(contract)

    def side(revision):
        return dict(revision=revision, source='fixture:observed', contract_sha256=key,
                    gates=dict(revision=revision, scope='fixture', verdict='PASS', close_allowed=True,
                               obligations=[dict(gate='behavior', verdict='PASS', sources=['fixture:test'])]))

    def sample(label, revision, value):
        return dict(side=label, revision=revision, value=value, errors=0, work=100,
                    output_sha256=OUTPUT, contract_sha256=key, source='fixture:measurement')

    return dict(schema='adf/metric-trial@1', contract=contract, baseline=side(A), candidate=side(B),
                pairs=[[sample('baseline', A, a), sample('candidate', B, b)] for a, b in zip(before, after)])


class MetricTrialTests(unittest.TestCase):
    def test_min_and_max(self):
        for r in (trial(), trial('max', before=(10, 11, 12, 13, 14), after=(25, 26, 27, 28, 29))):
            self.assertEqual(decide(r)['recommendation'], 'KEEP')
        self.assertEqual(decide(trial())['measurements']['baseline']['median'], 100)

    def test_noise_neutral_worse_and_outlier(self):
        for after in ((98, 99, 100, 101, 102), (120, 121, 119, 122, 118), (70, 71, 69, 72, 101)):
            self.assertEqual(decide(trial(after=after))['recommendation'], 'DISCARD')

    def test_margin_boundary(self):
        self.assertEqual(decide(trial(before=(100,) * 5, after=(90,) * 5))['verdict'], 'PASS')
        self.assertEqual(decide(trial(before=(100,) * 5, after=(91,) * 5))['verdict'], 'FAIL')

    def test_different_work_error_wrong_output(self):
        for changes in ({'work': 99}, {'errors': 1}, {'output_sha256': '0' * 64}, {'value': True}, {'value': -1}):
            r = trial(); r['pairs'][0][1].update(changes)
            self.assertEqual(decide(r)['recommendation'], 'HOLD')

    def test_contract_scope_revision_and_order(self):
        for field, value in [('harness_sha256', '0' * 64), ('environment_sha256', '0' * 64),
                             ('workload_sha256', '0' * 64), ('minimum_delta', 1)]:
            r = trial(); r['contract'][field] = value
            self.assertEqual(decide(r)['verdict'], 'UNKNOWN')
        for field, value in [('revision', A), ('contract_sha256', '0' * 64), ('side', 'baseline')]:
            r = trial(); r['pairs'][0][1][field] = value
            self.assertEqual(decide(r)['verdict'], 'UNKNOWN')
        r = trial(); r['candidate']['gates']['scope'] = 'other'
        self.assertEqual(decide(r)['verdict'], 'UNKNOWN')
        r = trial(); r['pairs'][0].reverse()
        self.assertEqual(decide(r)['verdict'], 'UNKNOWN')
        r = trial(); r['pairs'].pop()
        self.assertEqual(decide(r)['verdict'], 'UNKNOWN')

    def test_regression_beats_speedup(self):
        r = trial(); r['candidate']['gates']['obligations'][0]['verdict'] = 'FAIL'
        self.assertEqual(decide(r)['recommendation'], 'DISCARD')
        r = trial(); r['baseline']['gates']['obligations'][0]['verdict'] = 'FAIL'
        self.assertEqual(decide(r)['recommendation'], 'HOLD')
        for v in ('UNKNOWN', 'PASS'):
            r = trial(); row = r['candidate']['gates']['obligations'][0]
            row['verdict'] = v; row['sources'] = []
            self.assertEqual(decide(r)['recommendation'], 'HOLD')
        r = trial(); r['candidate']['gates']['obligations'] = []
        self.assertEqual(decide(r)['recommendation'], 'HOLD')
        r = trial(); r['candidate']['gates']['close_allowed'] = False
        self.assertEqual(decide(r)['recommendation'], 'HOLD')

    def test_invalid_and_read_only(self):
        r = trial(); before = copy.deepcopy(r)
        self.assertEqual(decide(r), decide(r))
        self.assertEqual(r, before)
        for changes in ({'samples_per_side': 1}, {'expected_work': 0}, {'minimum_delta': True}, {'required_gates': []}):
            r = trial(); r['contract'].update(changes)
            with self.assertRaises(ValueError):
                decide(r)

    def test_actual_cli(self):
        with tempfile.TemporaryDirectory() as tmp:
            p = Path(tmp) / 'trial.json'
            for r, code in [(trial(), 0), (trial(after=(100,) * 5), 2), ({}, 3)]:
                p.write_text(json.dumps(r))
                result = subprocess.run([sys.executable, str(Path(__file__).with_name('metric_trial.py')), str(p)],
                                        capture_output=True, text=True)
                self.assertEqual(result.returncode, code, result.stderr)
                self.assertEqual(json.loads(result.stdout)['verdict'], {0: 'PASS', 2: 'FAIL', 3: 'UNKNOWN'}[code])


if __name__ == '__main__':
    unittest.main()
