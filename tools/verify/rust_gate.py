#!/usr/bin/env python3
"""Resolve and close Rust verification obligations from trusted change/evidence records."""
import argparse
import json
from evidence_json import load, nonempty_text as nonempty, hex_identity, scoped_gate_rows
from pathlib import Path, PurePosixPath
import re
import subprocess

from git_delta import ChangeObservation, observe_change, observe_snapshot_change
from mission_gate import evaluate as mission_evaluate, CONTRACT

SCHEMA = 'adf/rust-gate@1'


def rust_path(path):
    p = PurePosixPath(path)
    return (p.suffix == '.rs' or p.name in {'Cargo.toml', 'Cargo.lock',
            'rust-toolchain', 'rust-toolchain.toml', 'rustfmt.toml',
            '.rustfmt.toml', 'clippy.toml', '.clippy.toml'} or '.cargo' in p.parts)


def validate_mission(data):
    """Validate caller-owned scope and inputs before observing or binding effects."""
    if not isinstance(data, dict) or data['schema'] != SCHEMA:
        raise ValueError('unsupported schema')
    if data['policy_complete'] is not True:
        raise ValueError('applicable project policy required')
    revision, scope = data['revision'], data['scope']
    if not hex_identity(revision, (40, 64)):
        raise ValueError('immutable revision required')
    if not nonempty(scope):
        raise ValueError('approved target/environment scope required')
    if data['rust_impact'] not in ('yes', 'no', 'unknown') or data['phase'] not in ('iteration', 'promotion', 'delivery'):
        raise ValueError('invalid impact or phase')
    required, evidence = data['required'], data['evidence']
    if not isinstance(required, list) or not all(nonempty(x) for x in required):
        raise ValueError('invalid project or mission requirements')
    if not isinstance(evidence, list):
        raise ValueError('invalid evidence list')
    for e in evidence:
        if (not isinstance(e, dict) or not all(nonempty(e.get(k)) for k in ('gate', 'revision', 'scope', 'source'))
                or not hex_identity(e['revision'], (40, 64))
                or e.get('verdict') not in ('PASS', 'FAIL', 'UNKNOWN')):
            raise ValueError('invalid evidence record')


def evaluate(data):
    validate_mission(data)
    if data['change_set_complete'] is not True:
        raise ValueError('complete change set required')
    revision, scope = data['revision'], data['scope']
    paths = data['changed_paths']
    if not isinstance(paths, list) or not all(nonempty(p) for p in paths):
        raise ValueError('invalid changed paths')
    impact, phase = data['rust_impact'], data['phase']
    if any(rust_path(p) for p in paths):
        impact = 'yes'
    if impact == 'unknown':
        raise ValueError('Rust impact unresolved')
    required = data['required']
    gates = ['rust.fmt', 'rust.clippy', 'rust.test'] if impact == 'yes' else []
    if impact == 'yes' and phase in ('promotion', 'delivery'):
        gates.append('rust.build')
    gates = list(dict.fromkeys(gates + required))
    evidence = data['evidence']
    results = scoped_gate_rows(gates, evidence, revision, scope)
    states = {r['verdict'] for r in results}
    verdict = 'FAIL' if 'FAIL' in states else 'UNKNOWN' if 'UNKNOWN' in states else 'PASS'
    return {'verdict': verdict, 'rust_impact': impact, 'revision': revision,
            'scope': scope, 'obligations': results, 'close_allowed': verdict == 'PASS',
            'boundary': 'declared scope and supplied evidence only; provenance not independently verified'}


def bind_change(data: dict, observation: ChangeObservation) -> dict:
    """Bind only the observed change fields; mission policy and evidence stay owned by the caller."""
    if not isinstance(observation, ChangeObservation):
        raise ValueError('typed change observation required')
    if data['revision'] != observation.revision:
        raise ValueError('record revision differs from observed change')
    return data | {'changed_paths': list(observation.changed_paths), 'change_set_complete': True}


def bind_ci(data, contract, bundle):
    """Directly assess the selected lane; only add its obligations and supported evidence."""
    from github_job import assess

    validate_mission(data)
    ci = assess(contract, bundle, data['revision'], data['scope'])
    gates = contract['gates']
    evidence = [e for e in data['evidence'] if e['gate'] not in gates or e['verdict'] != 'PASS']
    return data | {'required': data['required'] + gates, 'evidence': evidence + ci['evidence']}, ci


def validate_parent(record, rust_record, contract=None):
    """Validate both scopes before observing a change or selected CI lane."""
    contract = load(CONTRACT) if contract is None else contract
    mission_evaluate(record,contract)
    validate_mission(rust_record)
    if any(rust_record[k]!=record[k] for k in ('revision','scope')):
        raise ValueError('Rust owner scope does not match mission')
    return contract


def mission_with_rust(record, rust_record, *, owner_source, root=None):
    """Compose actual owner evaluation with its same-scope parent.
    Other obligations and unresolved negatives remain independent. No
    compiler invocation, evidence authentication or execution permission.
    """
    if not nonempty(owner_source):
        raise ValueError('owner evidence reference required')
    contract = validate_parent(record,rust_record,
        None if root is None else load(Path(root)/'tools/verify/inherited_obligations.json'))
    owner = evaluate(rust_record)
    facts = dict(record['facts'])
    if owner['rust_impact']=='yes':
        facts['rust_effect']='yes'
    elif facts.get('rust_effect')!='yes':
        facts.setdefault('rust_effect','unknown')
    gate='inherited.rust'
    required=list(record['required'])
    if owner['obligations'] and gate not in required:
        required.append(gate)
    evidence=[e for e in record['evidence']
              if e['gate']!=gate or e['verdict']!='PASS']
    if facts.get('rust_effect')=='yes' or gate in required:
        supported = owner['rust_impact']=='yes' or (
            facts.get('rust_effect')=='no' and bool(owner['obligations']))
        evidence.append(dict(gate=gate,revision=owner['revision'],
                             scope=owner['scope'],
                             verdict=owner['verdict'] if supported else 'UNKNOWN',
                             source=owner_source))
    result=mission_evaluate(record | {'facts':facts,'evidence':evidence,
                                     'required':required},contract)
    return {'mission':result,'rust_owner':owner,
            'boundary':'existing owner verdict composed; no compiler invocation or evidence authentication'}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('record', type=Path)
    parser.add_argument('--repo', type=Path)
    parser.add_argument('--base')
    parser.add_argument('--snapshot-base', type=Path)
    parser.add_argument('--ci-contract', type=Path)
    parser.add_argument('--ci-bundle', type=Path)
    parser.add_argument('--mission', type=Path, help='same-revision/scope parent mission evidence record')
    args = parser.parse_args()
    try:
        data = load(args.record)
        validate_mission(data)
        parent = load(args.mission) if args.mission is not None else None
        if args.mission is not None:
            validate_parent(parent,data)
        if (args.ci_contract is None) != (args.ci_bundle is None):
            raise ValueError('--ci-contract and --ci-bundle must be used together')
        if args.snapshot_base is not None:
            if args.repo is None or args.base is not None:
                raise ValueError('snapshot mode requires --repo and excludes --base')
            delta = observe_snapshot_change(args.snapshot_base, args.repo)
            data = bind_change(data, delta)
        else:
            if (args.repo is None) != (args.base is None):
                raise ValueError('--repo and --base must be used together')
            if args.repo is not None:
                delta = observe_change(args.repo, args.base, data['revision'])
                data = bind_change(data, delta)
        if args.ci_contract is not None:
            data, ci = bind_ci(data, load(args.ci_contract), load(args.ci_bundle))
        if args.mission is None:
            result = evaluate(data)
        else:
            from evidence_json import contract_hash
            bound = mission_with_rust(parent,data,
                    owner_source='Rust owner input '+contract_hash(data))
            result = bound | {'verdict':bound['mission']['verdict'],
                              'close_allowed':bound['mission']['close_allowed']}
        if args.ci_contract is not None:
            result['ci_observation'] = {k: v for k, v in ci.items() if k != 'evidence'}
        if args.repo is not None:
            result['observed_delta'] = delta.record()
    except (OSError, ValueError, TypeError, KeyError, AttributeError, subprocess.CalledProcessError) as exc:
        result = {'verdict': 'UNKNOWN', 'close_allowed': False, 'error': str(exc)}
    print(json.dumps(result, ensure_ascii=True))
    return {'PASS': 0, 'FAIL': 2, 'UNKNOWN': 3}[result['verdict']]


if __name__ == '__main__':
    raise SystemExit(main())
