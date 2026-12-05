#!/usr/bin/env python3
"""Decide one measured optimization attempt; never edit, run or revert a product."""
import argparse
import json
from evidence_json import (load, nonempty_text as text, hex_identity as digest,
                           bounded_integer as integer, contract_hash)
from pathlib import Path
from statistics import median


def revision_id(value):
    return digest(value, (40, 64))


def gate_verdict(result, revision, scope, required):
    """Consume the existing gate-result shape, not a second evidence store."""
    if result['revision'] != revision or result['scope'] != scope:
        return 'UNKNOWN'
    rows = result['obligations']
    if not isinstance(rows, list):
        raise ValueError('invalid gate obligations')
    found = {}
    for row in rows:
        gate, verdict, sources = row['gate'], row['verdict'], row['sources']
        if not text(gate) or gate in found or verdict not in ('PASS', 'FAIL', 'UNKNOWN'):
            raise ValueError('invalid gate row')
        if not isinstance(sources, list) or not all(text(s) for s in sources):
            raise ValueError('invalid gate sources')
        found[gate] = verdict if sources else 'UNKNOWN'
    if any(v == 'FAIL' for v in found.values()):
        return 'FAIL'
    if (not set(required) <= found.keys() or any(v != 'PASS' for v in found.values())
            or result['verdict'] != 'PASS' or result['close_allowed'] is not True):
        return 'UNKNOWN'
    return 'PASS'


def decide(record):
    if record['schema'] != 'adf/metric-trial@1':
        raise ValueError('unsupported schema')
    c = record['contract']
    for k in ('metric', 'unit', 'scope', 'harness_source'):
        if not text(c[k]):
            raise ValueError('incomplete contract')
    for k in ('harness_sha256', 'workload_sha256', 'environment_sha256', 'expected_output_sha256'):
        if not digest(c[k]):
            raise ValueError('missing contract identity')
    if (c['direction'] not in ('min', 'max') or not integer(c['minimum_delta'], 1)
            or not integer(c['samples_per_side'], 5) or not integer(c['expected_work'], 1)):
        raise ValueError('invalid metric contract')
    required = c['required_gates']
    if (not isinstance(required, list) or not required or not all(text(g) for g in required)
            or len(set(required)) != len(required)):
        raise ValueError('required regression gates missing')
    key = contract_hash(c)
    before, after = record['baseline'], record['candidate']
    if (not revision_id(before['revision']) or not revision_id(after['revision'])
            or before['revision'] == after['revision']):
        raise ValueError('distinct immutable snapshot identities required')

    def outcome(verdict, recommendation, reason, **extra):
        return dict(verdict=verdict, recommendation=recommendation, reason=reason,
                    contract_sha256=key, **extra)

    for side in (before, after):
        if side['contract_sha256'] != key or not text(side['source']):
            return outcome('UNKNOWN', 'HOLD', 'measurement contract or source mismatch')
    old_gate = gate_verdict(before['gates'], before['revision'], c['scope'], required)
    new_gate = gate_verdict(after['gates'], after['revision'], c['scope'], required)
    if old_gate != 'PASS':
        return outcome('UNKNOWN', 'HOLD', 'baseline regression proof unavailable')
    if new_gate == 'FAIL':
        return outcome('FAIL', 'DISCARD', 'candidate regression failed')
    if new_gate != 'PASS':
        return outcome('UNKNOWN', 'HOLD', 'candidate regression proof unavailable')

    pairs = record['pairs']
    if not isinstance(pairs, list) or len(pairs) != c['samples_per_side']:
        return outcome('UNKNOWN', 'HOLD', 'incomplete repeated measurements')
    values = {'baseline': [], 'candidate': []}
    for pair in pairs:
        if not isinstance(pair, list) or len(pair) != 2:
            raise ValueError('expected alternating measurement pair')
        for sample, label, side in zip(pair, ('baseline', 'candidate'), (before, after)):
            if (sample['side'] != label or sample['revision'] != side['revision']
                    or sample['contract_sha256'] != key or not integer(sample['value'])
                    or not integer(sample['errors']) or not integer(sample['work'])
                    or not digest(sample['output_sha256']) or not text(sample['source'])):
                return outcome('UNKNOWN', 'HOLD', 'invalid or mismatched sample')
            if (sample['errors'] != 0 or sample['work'] != c['expected_work']
                    or sample['output_sha256'] != c['expected_output_sha256']):
                return outcome('UNKNOWN', 'HOLD', 'measurement did not establish equivalent successful work')
            values[label].append(sample['value'])
    a, b = values['baseline'], values['candidate']
    separation = min(a) - max(b) if c['direction'] == 'min' else min(b) - max(a)
    summary = {label: {'median': median(v), 'min': min(v), 'max': max(v), 'count': len(v)}
               for label, v in values.items()}
    extra = dict(metric=c['metric'], unit=c['unit'], measurements=summary, separation=separation)
    if separation >= c['minimum_delta']:
        return outcome('PASS', 'KEEP', 'observed gain exceeds fixed margin and regressions pass', **extra)
    return outcome('FAIL', 'DISCARD', 'required improvement not demonstrated', **extra)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('record', type=Path)
    args = p.parse_args()
    try:
        result = decide(load(args.record))
    except (OSError, ValueError, TypeError, KeyError, AttributeError, OverflowError):
        result = {'verdict': 'UNKNOWN', 'recommendation': 'HOLD', 'reason': 'invalid trial record'}
    print(json.dumps(result))
    return {'PASS': 0, 'FAIL': 2, 'UNKNOWN': 3}[result['verdict']]


if __name__ == '__main__':
    raise SystemExit(main())
