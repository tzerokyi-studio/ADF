#!/usr/bin/env python3
"""Compare trusted pinned batch planner versions; not a general execution oracle."""
import hashlib
import importlib.util
import json
from pathlib import Path
import platform
import random
import sys
from time import perf_counter_ns

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools' / 'verify'))
from metric_trial import contract_hash, decide


def sha(value):
    return hashlib.sha256(json.dumps(value, sort_keys=True, separators=(',', ':')).encode()).hexdigest()


def load(path, name):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module.plan


def unit(uid, **fields):
    return dict(id=uid, estimate_ms=10, depends_on=[], acceptance='known answer',
                reads=[], writes=[], footprint_complete=True) | fields


def record(units, budget=None):
    return dict(schema='adf/batch-plan@1', budget_ms=budget, units=units)


def observation(fn, data):
    try:
        return ('return', fn(data))
    except (ValueError, TypeError, KeyError, AttributeError) as exc:
        return ('error', type(exc).__name__, str(exc))


def corpus(old):
    rng = random.Random(27)
    resources = ['r0', 'r1', 'r2', 'r3']
    for i in range(500):
        units = []
        for j in range(rng.randint(1, 8)):
            units.append(unit(str(j), estimate_ms=rng.choice([None, 1, 5, 30]),
                              depends_on=[str(k) for k in range(j) if rng.random() < .25],
                              reads=rng.sample(resources, rng.randrange(5)),
                              writes=rng.sample(resources, rng.randrange(3)),
                              footprint_complete=rng.choice([True, False])))
        data = record(units, rng.choice([None, 5, 20, 100]))
        if i % 5 == 0:
            for u in units:
                u.update(writes=[], footprint_complete=True, reuse_allowed=rng.choice([True, False]))
            data['resume'] = dict(snapshot='a' * 64, scope='fixture', evidence=[])
            ctx = old(data)['resume']
            for u in units:
                if rng.random() < .7:
                    data['resume']['evidence'].append(dict(unit=u['id'], snapshot=ctx['snapshot'],
                        scope=ctx['scope'], contract_sha256=ctx['contract_sha256'], source='fixture',
                        verdict=rng.choice(['PASS', 'FAIL', 'UNKNOWN'])))
        if i % 7 == 0:
            units[-1][rng.choice(['estimate_ms', 'depends_on', 'acceptance', 'reads', 'footprint_complete'])] = False
        yield data


def run(baseline_path):
    candidate_path = ROOT / 'tools' / 'analyze' / 'batch_plan.py'
    old, new = load(baseline_path, 'old_plan'), load(candidate_path, 'new_plan')
    cases = list(corpus(old))
    for data in cases:
        before = sha(data)
        assert observation(old, data) == observation(new, data)
        assert before == sha(data)
    n = 180
    data = record([unit(str(i), reads=[f'shared-{j}' for j in range(80)], writes=[f'out-{i}']) for i in range(n)])
    expected = old(data)
    assert expected['batches'] == [[str(i) for i in range(n)]]
    assert expected['independent_pairs'] == [[str(i), str(j)] for i in range(n) for j in range(i + 1, n)]
    scope = 'local trusted batch-plan fixture; generated declared resources'
    contract = dict(metric='batch plan wall time', unit='ns', scope=scope, direction='min',
                    minimum_delta=1000000, samples_per_side=5, expected_work=n,
                    expected_output_sha256=sha(expected), required_gates=['fixture.parity'],
                    harness_source='batch_plan_refactor_probe.py',
                    harness_sha256=hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
                    workload_sha256=sha(data), environment_sha256=sha([sys.version, platform.platform()]))
    key = contract_hash(contract)
    sides = []
    for label, fn, path in [('baseline', old, baseline_path), ('candidate', new, candidate_path)]:
        rev = hashlib.sha256(path.read_bytes()).hexdigest()
        assert fn(data) == expected
        sides.append((label, fn, rev, dict(revision=rev, source='local fixture', contract_sha256=key,
            gates=dict(revision=rev, scope=scope, verdict='PASS', close_allowed=True,
                obligations=[dict(gate='fixture.parity', verdict='PASS', sources=['500 paired observations and known-answer workload'])]))))
    pairs = []
    for _ in range(5):
        pair = []
        for label, fn, rev, _ in sides:
            start = perf_counter_ns()
            result = fn(data)
            elapsed = perf_counter_ns() - start
            pair.append(dict(side=label, revision=rev, contract_sha256=key, value=elapsed, errors=0,
                             work=sum(map(len, result['batches'])), output_sha256=sha(result), source='local timed plan'))
        pairs.append(pair)
    result = decide(dict(schema='adf/metric-trial@1', contract=contract, baseline=sides[0][3], candidate=sides[1][3], pairs=pairs))
    print(json.dumps(dict(cases=len(cases), samples_ns=[[s['value'] for s in pair] for pair in pairs], result=result), indent=2))
    return 0 if result['recommendation'] == 'KEEP' else 2


if __name__ == '__main__':
    raise SystemExit(run(Path(sys.argv[1])))
