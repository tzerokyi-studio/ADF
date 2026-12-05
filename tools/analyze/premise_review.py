#!/usr/bin/env python3
"""Detect repeated failed fixes under one declared premise; read-only advice."""
import argparse
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'verify'))
from evidence_json import load, nonempty_text as text, hex_identity as digest


def analyze(record):
    if record['schema'] != 'adf/premise-review@1':
        raise ValueError('unsupported schema')
    scope, gate, premise, contract = (record[k] for k in ('scope', 'gate', 'premise', 'gate_contract_sha256'))
    if not all(text(v) for v in (scope, gate, premise)) or not digest(contract):
        raise ValueError('incomplete review identity')
    attempts = record['attempts']
    if not isinstance(attempts, list):
        raise ValueError('invalid attempts')
    failures, seen, unknown = {}, {}, set()
    for a in attempts:
        if not text(a['premise']) or not digest(a['gate_contract_sha256']):
            raise ValueError('invalid attempt identity')
        if a['premise'] != premise or a['gate_contract_sha256'] != contract:
            continue
        result = a['result']
        if not text(result['scope']) or not digest(result['revision'], (40, 64)):
            raise ValueError('invalid observed target')
        if result['scope'] != scope:
            continue
        rev = result['revision']
        rows = result['obligations']
        if not isinstance(rows, list):
            raise ValueError('invalid obligations')
        matches = [r for r in rows if r['gate'] == gate]
        if len(matches) > 1:
            raise ValueError('duplicate gate')
        verdict, sources = 'UNKNOWN', []
        if matches:
            row = matches[0]
            verdict, sources = row['verdict'], row['sources']
            if verdict not in ('PASS', 'FAIL', 'UNKNOWN') or not isinstance(sources, list) or not all(text(s) for s in sources):
                raise ValueError('invalid gate evidence')
            if not sources:
                verdict = 'UNKNOWN'
        if verdict == 'UNKNOWN':
            unknown.add(rev)
            continue
        if rev in seen:
            if seen[rev] != verdict:
                raise ValueError('conflicting verdicts at one snapshot')
            continue
        seen[rev] = verdict
        unknown.discard(rev)
        if verdict == 'PASS':
            failures.clear()
        else:
            failures[rev] = sources
    return {'decision': 'PROBE_PREMISE' if len(failures) >= 2 else 'NO_PATTERN',
            'gate': gate, 'premise': premise, 'failed_revisions': list(failures),
            'failure_sources': failures, 'unknown_revisions': sorted(unknown - seen.keys()),
            'boundary': 'declared premise and trusted ordered observations only; not root-cause proof or permission to retry'}


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('record', type=Path)
    args = p.parse_args()
    try:
        result = analyze(load(args.record))
    except (OSError, ValueError, TypeError, KeyError, AttributeError):
        result = {'decision': 'UNKNOWN', 'reason': 'invalid or conflicting review evidence'}
    print(json.dumps(result))
    return 3 if result['decision'] == 'UNKNOWN' else 0


if __name__ == '__main__':
    raise SystemExit(main())
