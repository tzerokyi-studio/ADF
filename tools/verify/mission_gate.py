#!/usr/bin/env python3
"""Resolve inherited obligations and project closure from supplied trusted facts.

Pure decision boundary: no tool dispatch, authority, evidence authentication,
semantic classification, or external effects. The language-neutral JSON
contract owns the conditional routes; this is the stdlib adapter.
"""
import argparse
import json
from pathlib import Path
from evidence_json import load, nonempty_text, hex_identity, contract_hash, scoped_gate_rows

CONTRACT = Path(__file__).with_name('inherited_obligations.json')
VERDICTS = ('PASS', 'FAIL', 'UNKNOWN')


def project(required, *, complete, ready, scope_ready=False):
    """Project existing mission state, never infer authority from readiness."""
    if type(complete) is not bool or type(scope_ready) is not bool or any(v not in VERDICTS for v in required.values()):
        raise ValueError('invalid projection input')
    pending = tuple(k for k, v in required.items() if v != 'PASS')
    counts = tuple(sum(v == s for v in required.values()) for s in VERDICTS)
    if complete and not pending:
        return counts, 'CLOSE', ()
    candidates = tuple(k for k in pending if k in ready)
    if not complete and scope_ready:
        return counts, 'RESOLVE_SCOPE', candidates
    return counts, 'ADVANCE' if candidates else 'STOP', candidates


def evaluate(record, contract):
    if not isinstance(contract, dict) or contract.get('schema') != 'adf/inherited-obligations@1':
        raise ValueError('unsupported obligation contract')
    rules = contract['rules']
    if not isinstance(rules, list) or not rules:
        raise ValueError('empty or invalid rules')
    fields = {'when', 'condition', 'owner', 'effect'}
    if any(not isinstance(r, dict) or not fields <= set(r)
           or not set(r) <= fields | {'mutation_requires'}
           or not all(nonempty_text(r[k]) for k in fields) for r in rules):
        raise ValueError('invalid obligation rule')
    seen = {}
    for rule in rules:
        deps = rule.get('mutation_requires', [])
        if (not isinstance(deps, list) or not all(nonempty_text(d) for d in deps)
                or len(set(deps)) != len(deps)
                or any(seen.get(d) != rule['when'] for d in deps)):
            raise ValueError('invalid mutation prerequisite')
        seen[rule['condition']] = rule['when']
    triggers = {r['when'] for r in rules}
    conditions = {r['condition'] for r in rules}
    if len(conditions) != len(rules):
        raise ValueError('duplicate condition identity')
    if not isinstance(record, dict) or record.get('schema') != 'adf/mission-gate@1':
        raise ValueError('unsupported mission record')
    revision, scope = record['revision'], record['scope']
    if not hex_identity(revision, (40, 64)) or not nonempty_text(scope):
        raise ValueError('revision and approved scope required')
    for field in ('policy_complete', 'scope_complete'):
        if type(record[field]) is not bool:
            raise ValueError('explicit scope and policy completeness required')
    facts = record['facts']
    if not isinstance(facts, dict) or not set(facts) <= triggers:
        raise ValueError('unknown applicability fact')
    if any(v not in ('yes', 'no', 'unknown') for v in facts.values()):
        raise ValueError('invalid applicability verdict')
    required = record['required']
    if not isinstance(required, list) or not all(nonempty_text(k) for k in required):
        raise ValueError('invalid mission conditions')
    active = [r for r in rules if facts.get(r['when']) == 'yes']
    unknown = [r for r in rules if facts.get(r['when'], 'unknown') == 'unknown']
    required = list(dict.fromkeys(required + [r['condition'] for r in active]))
    evidence = record['evidence']
    if not isinstance(evidence, list):
        raise ValueError('invalid evidence list')
    for e in evidence:
        if (not isinstance(e, dict)
                or not all(nonempty_text(e.get(k)) for k in ('gate', 'revision', 'scope', 'source'))
                or not hex_identity(e['revision'], (40, 64))
                or e.get('verdict') not in VERDICTS):
            raise ValueError('invalid evidence record')
    observations = scoped_gate_rows(required, evidence, revision, scope)
    complete = record['policy_complete'] and record['scope_complete'] and not unknown
    counts, decision, _ = project({r['gate']: r['verdict'] for r in observations},
                                  complete=complete, ready=set())
    verdict = 'FAIL' if counts[1] else 'PASS' if decision == 'CLOSE' else 'UNKNOWN'
    return dict(verdict=verdict, close_allowed=decision == 'CLOSE',
                revision=revision, scope=scope, contract_sha256=contract_hash(contract),
                scope_complete=complete, active_routes=active, unresolved_routes=unknown,
                obligations=observations, counts=dict(zip(VERDICTS, counts)),
                boundary='supplied classified facts and scoped evidence; owner validity and host enforcement separate')


def guard_effect(request, grants, *, host_allowed, prerequisites, budget_remaining):
    """Evaluate exact scoped trusted host observations; no authentication or locking."""
    fields = ('effect', 'target', 'revision', 'scope', 'payload_sha256')
    if (not isinstance(request, dict) or not all(nonempty_text(request.get(k)) for k in fields)
            or not hex_identity(request['revision'], (40, 64))
            or not hex_identity(request['payload_sha256'])
            or type(request.get('mutates')) is not bool
            or type(request.get('cost')) is not int or request['cost'] < 0):
        return 'UNKNOWN'
    if host_allowed is False:
        return 'DENIED'
    if host_allowed is not True or not isinstance(grants, list) or not grants:
        return 'UNKNOWN'
    if any(isinstance(g, dict) and g.get('status') in ('denied', 'expired') for g in grants):
        return 'DENIED'
    for grant in grants:
        if (not isinstance(grant, dict) or grant.get('status') != 'allowed'
                or not nonempty_text(grant.get('source'))
                or type(grant.get('mutates')) is not bool
                or type(grant.get('cost')) is not int
                or any(grant.get(k) != request[k] for k in (*fields, 'mutates', 'cost'))):
            return 'UNKNOWN'
    required = ('binding', 'authority', 'policy', 'resource_boundary', 'budget')
    if request['mutates']:
        required += ('conditional_write',)
    if (not isinstance(prerequisites, dict)
            or any(prerequisites.get(k) != 'PASS' for k in required)
            or any(v != 'PASS' for v in prerequisites.values())):
        return 'UNKNOWN'
    if type(budget_remaining) is not int or budget_remaining < 0:
        return 'UNKNOWN'
    return 'ALLOWED' if request['cost'] <= budget_remaining else 'DENIED'


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('record', type=Path, nargs='?')
    parser.add_argument('--contract', action='store_true', help='return canonical rule data without evaluation')
    parser.add_argument('--retirement-phase', choices=('before','after'), help='apply existing Disher eligibility conditions')
    args = parser.parse_args()
    try:
        contract = load(CONTRACT)
        if args.contract and args.record is None and args.retirement_phase is None:
            print(json.dumps(contract, ensure_ascii=False))
            return 0
        if args.contract or args.record is None:
            raise ValueError('choose record or --contract')
        record = load(args.record)
        if args.retirement_phase is None:
            result = evaluate(record, contract)
        else:
            import sys
            sys.path.insert(0,str(Path(__file__).resolve().parents[1]/'analyze'))
            from structural_path import retirement_check
            result = retirement_check(record,phase=args.retirement_phase)
            result['close_allowed'] = result['eligible']
    except (ValueError, OSError, TypeError, KeyError, AttributeError):
        result = {'verdict': 'UNKNOWN', 'close_allowed': False, 'error': 'unusable mission or contract'}
    print(json.dumps(result, ensure_ascii=False))
    return {'PASS': 0, 'FAIL': 2, 'UNKNOWN': 3}[result['verdict']]


if __name__ == '__main__':
    raise SystemExit(main())
