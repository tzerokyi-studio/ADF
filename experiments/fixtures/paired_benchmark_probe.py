"""Actual bounded composition probe; deterministic lookup work, not agent performance."""
import hashlib
import inspect
import json
from pathlib import Path
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path[:0] = [str(ROOT / 'tools' / name) for name in ('analyze', 'verify')]
from skill_parity import contract_hash
from structural_path import paired_benchmark


def linear(values, target):
    for i, value in enumerate(values):
        if value == target:
            return i, i + 1
    return -1, len(values)


def binary(values, target):
    lo, hi, probes = 0, len(values), 0
    while lo < hi:
        mid = (lo + hi) // 2
        value = values[mid]
        probes += 1
        if value == target:
            return mid, probes
        if value < target:
            lo = mid + 1
        else:
            hi = mid
    return -1, probes


def broken(values, target):
    return (0 if values[0] == target else -1), 1


def digest(value):
    return hashlib.sha256(value.encode()).hexdigest()


def probe(candidate, *, omit=None):
    values = list(range(32))
    tasks = {'middle': (15, 15), 'end': (31, 31), 'absent': (40, -1)}
    c = {'source_sha256': digest(inspect.getsource(linear)),
         'candidate_sha256': digest(inspect.getsource(candidate)),
         'environment_sha256': digest(sys.version),
         'grader_sha256': digest(inspect.getsource(probe)),
         'cases': [{'id': k, 'task_sha256': digest(json.dumps([values, target, expected])),
                    'trials': 1, 'criteria': [{'id': 'lookup', 'effect': 'lookup-result',
                    'requirement': 'Return the independently specified index or -1'}]}
                   for k, (target, expected) in tasks.items()]}
    observations, measurements = [], {}
    observed_costs = {}
    with tempfile.TemporaryDirectory() as temp:
        for name, (target, expected) in tasks.items():
            measurements[name] = []
            for arm, fn in [('source', linear), ('candidate', candidate)]:
                if (name, arm) == omit:
                    continue
                result, probes = fn(values, target)
                verdict = 'PASS' if result == expected else 'FAIL'
                artifact = Path(temp) / f'{name}-{arm}.json'
                artifact.write_text(json.dumps({'target': target, 'expected': expected,
                                                'result': result, 'probes': probes}))
                evidence = json.loads(artifact.read_text())
                observations.append({'case': name, 'trial': 1, 'arm': arm,
                    'contract_sha256': contract_hash(c), 'run_id': artifact.stem,
                    'artifact': str(artifact), 'obligations': [{'gate': 'lookup',
                    'verdict': verdict, 'sources': [str(artifact)]}]})
                measurements[name].append([evidence['probes']])
                observed_costs[artifact.stem] = evidence['probes']
        record = {'schema': 'adf/skill-parity@1', 'contract': c,
                  'observations': observations}
        result = paired_benchmark(record, observed_costs, metric='lookup probes',
                                  unit='probes', parity_contract_sha256=contract_hash(c))
        with unittest.TestCase().assertRaises(ValueError):
            paired_benchmark(record, observed_costs | {'foreign': 1},
                             metric='lookup probes', unit='probes',
                             parity_contract_sha256=contract_hash(c))
        with unittest.TestCase().assertRaises(ValueError):
            paired_benchmark(record, observed_costs, metric='lookup probes',
                             unit='probes', parity_contract_sha256='0'*64)
        if observed_costs:
            partial = dict(observed_costs)
            partial.pop(next(iter(partial)))
            unknown = paired_benchmark(record, partial, metric='lookup probes',
                                       unit='probes', parity_contract_sha256=contract_hash(c))
            assert unknown['ratios'] is None and unknown['parity'] == result['parity']
    return result | {'measurements': measurements}


class CompositionTests(unittest.TestCase):
    def test_preserved_candidate(self):
        result = probe(binary)
        self.assertEqual(result['parity'], 'PASS')
        self.assertLess(result['ratios']['share'], 1)
        self.assertLess(result['costs']['candidate']['cost_per_pass'],
                        result['costs']['source']['cost_per_pass'])

    def test_fast_wrong_candidate_not_rewarded(self):
        result = probe(broken)
        self.assertEqual(result['parity'], 'FAIL')
        self.assertTrue(all(b[0] < a[0] for a, b in result['measurements'].values()))
        self.assertIsNone(result['ratios'])
        self.assertEqual(result['costs']['candidate']['failed'], 2)

    def test_missing_arm_not_rewarded(self):
        result = probe(binary, omit=('end', 'candidate'))
        self.assertEqual(result['parity'], 'UNKNOWN')
        self.assertIsNone(result['ratios'])
        self.assertIsNone(result['costs'])

    def test_confirmed_loss_survives_missing_arm(self):
        result = probe(broken, omit=('absent', 'candidate'))
        self.assertEqual(result['parity'], 'FAIL')
        self.assertIsNone(result['ratios'])


if __name__ == '__main__':
    unittest.main()
