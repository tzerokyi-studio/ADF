#!/usr/bin/env python3
"""Controlled counting fixture for the metric-trial CLI, not a product benchmark."""
from collections import Counter
import hashlib
import inspect
import json
import os
from pathlib import Path
import platform
import subprocess
import sys
import tempfile
from time import perf_counter_ns

TOOL = Path(__file__).resolve().parents[2] / 'tools' / 'verify' / 'metric_trial.py'


def sha(value):
    return hashlib.sha256(json.dumps(value, sort_keys=True, separators=(',', ':')).encode()).hexdigest()


def baseline(data):
    return {key: data.count(key) for key in set(data)}


def candidate(data):
    return dict(Counter(data))


def broken(data):
    return {}


def run(fn):
    data = list(range(400)) * 50
    expected = {key: 50 for key in range(400)}
    scope = 'local isolated Python counting fixture'
    contract = dict(metric='counting wall time', unit='ns', direction='min', minimum_delta=100000,
                    samples_per_side=5, expected_work=len(data), expected_output_sha256=sha(expected),
                    required_gates=['counting.behavior'], scope=scope, harness_source='metric_trial_probe.py',
                    harness_sha256=hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
                    workload_sha256=sha(data), environment_sha256=sha([sys.version, platform.platform(), os.cpu_count()]))
    key = sha(contract)
    sides = []
    for label, impl in [('baseline', baseline), ('candidate', fn)]:
        rev = hashlib.sha256(inspect.getsource(impl).encode()).hexdigest()
        passed = all(impl(inp) == out for inp, out in [([], {}), ([1, 2, 1], {1: 2, 2: 1}), (data, expected)])
        verdict = 'PASS' if passed else 'FAIL'
        sides.append((label, impl, rev, dict(revision=rev, contract_sha256=key, source='probe:local execution',
                     gates=dict(revision=rev, scope=scope, verdict=verdict, close_allowed=passed,
                                obligations=[dict(gate='counting.behavior', verdict=verdict,
                                                  sources=['probe:three known-answer comparisons'])]))))
    pairs = []
    for _ in range(contract['samples_per_side']):
        pair = []
        for label, impl, rev, _ in sides:
            start = perf_counter_ns()
            output = impl(data)
            elapsed = perf_counter_ns() - start
            pair.append(dict(side=label, revision=rev, contract_sha256=key, value=elapsed,
                             work=sum(output.values()), output_sha256=sha(output), errors=0,
                             source='probe:timed function return'))
        pairs.append(pair)
    record = dict(schema='adf/metric-trial@1', contract=contract, baseline=sides[0][3], candidate=sides[1][3], pairs=pairs)
    with tempfile.TemporaryDirectory() as tmp:
        path = Path(tmp) / 'trial.json'
        path.write_text(json.dumps(record))
        p = subprocess.run([sys.executable, str(TOOL), str(path)], capture_output=True, text=True)
        return {'exit': p.returncode, 'result': json.loads(p.stdout), 'samples_ns': [[s['value'] for s in pair] for pair in pairs]}


if __name__ == '__main__':
    print(json.dumps({'equivalent': run(candidate), 'broken': run(broken)}, indent=2))
