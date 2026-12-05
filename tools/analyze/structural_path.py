#!/usr/bin/env python3
"""Conditional owner paths and a guarded read-only composition; no arbitrary dispatch."""
import argparse
import json
from pathlib import Path

from capability_lookup import ROOT, read_catalog, resolve_effect, route_contract, route_conditions
from evidence_json import load, nonempty_text, hex_identity, contract_hash
from mission_gate import guard_effect, evaluate as mission_evaluate, project
from rust_gate import mission_with_rust
from batch_plan import plan as batch_plan
from source_intake import lookup as source_lookup
from skill_parity import decide as parity_decide
from task_ratio import summarize as task_ratios
from run_cost import summarize as attempt_cost

def routes(owner, facts, root=ROOT, *, catalog=None):
    catalog, rules, names = route_contract(owner, root, catalog=catalog)
    if (not isinstance(facts, dict) or not facts.keys() <= names
            or any(v not in ('yes', 'no', 'unknown') for v in facts.values())):
        raise ValueError('invalid applicability')
    chosen, unresolved = [], []
    for rule in rules:
        state = facts.get(rule['when'], 'unknown')
        if state == 'yes':
            chosen.extend(rule['select'])
        elif state == 'unknown':
            unresolved.append(rule['when'])
    return {'status': 'UNKNOWN' if unresolved else 'READY' if chosen else 'DIRECT',
            'candidates': [catalog[key] for key in dict.fromkeys(chosen)],
            'unresolved': unresolved, 'boundary': 'candidate effects only; no dispatch or authority'}


def continuity(checkpoint, current, *, required_observations=None):
    """Compare supplied trusted identities; unchanged SHA is not current state."""
    keys = ('project', 'mission', 'target', 'revision', 'scope')
    for row in (checkpoint, current):
        if (not isinstance(row, dict) or not all(nonempty_text(row.get(k)) for k in keys)
                or not hex_identity(row['revision'], (40, 64))
                or not isinstance(row.get('observations'), dict)):
            raise ValueError('unusable continuity identity')
    if any(checkpoint[k] != current[k] for k in ('project', 'mission', 'target', 'scope')):
        return {'status': 'UNKNOWN', 'reason': 'different owner or scope'}
    if checkpoint['revision'] != current['revision']:
        return {'status': 'REOBSERVE', 'reason': 'revision changed'}
    historical = checkpoint['observations']
    if any(not nonempty_text(k) or not nonempty_text(v) for k,v in historical.items()):
        raise ValueError('invalid historical observation')
    if required_observations is None:
        required_observations = list(historical)
    if (not isinstance(required_observations, list)
            or not all(nonempty_text(k) for k in required_observations)
            or len(set(required_observations)) != len(required_observations)):
        raise ValueError('invalid approved observation population')
    keys = set(historical) | set(required_observations)
    if not keys:
        return {'status':'UNKNOWN','changed':[],'missing':[],
                'reason':'no independently scoped observations to compare'}
    changed, missing = [], []
    for key in keys:
        prior = historical.get(key)
        now = current['observations'].get(key)
        if prior is None:
            missing.append(key)
            continue
        if (not isinstance(now, dict) or now.get('current') is not True
                or not nonempty_text(now.get('identity')) or not nonempty_text(now.get('source'))):
            missing.append(key)
        elif now['identity'] != prior:
            changed.append(key)
    return {'status': 'REOBSERVE' if changed else 'UNKNOWN' if missing else 'MATCHED',
            'changed': sorted(changed), 'missing': sorted(missing),
            'boundary': 'supplied identity comparison only; not freshness or liveness proof'}


def local_content_continuity(checkpoint, repo, *, current_revision, required_paths):
    """Connect actual scoped Git content to Cacher's existing checkpoint.
    The host supplies the independently bound repo, target and current revision.
    Other historical owner observations remain missing until actually observed.
    """
    from git_delta import observe_tracked_content
    import subprocess
    try:
        observed = observe_tracked_content(repo,current_revision,required_paths)
    except (OSError,ValueError,subprocess.SubprocessError):
        return {'status':'UNKNOWN','reason':'scoped local content unavailable'}
    current = checkpoint | {'revision':observed['revision'],
                            'observations':observed['observations']}
    return continuity(checkpoint,current,
                      required_observations=['file:'+path for path in required_paths])


def recover(event, *, progress, new_evidence, transient_retry_remaining, side_effect_unknown, repeated=True, root=ROOT):
    if (any(type(v) is not bool for v in (progress, new_evidence, side_effect_unknown, repeated))
            or type(transient_retry_remaining) is not int or transient_retry_remaining < 0):
        raise ValueError('invalid recovery facts')
    data = load(Path(root) / 'tools/verify/recovery.json')
    if data.get('schema') != 'adf/recovery@1' or event not in data['events']:
        return 'UNKNOWN'
    if side_effect_unknown:
        return 'REOBSERVE_EFFECT'
    if repeated and not progress and not new_evidence:
        if event != 'execution_error' or not transient_retry_remaining:
            return 'STOP'
    return data['events'][event]


def taster_preflight(payload, *, revision, scope, trusted_grants, host_allowed,
                     prerequisites, budget_remaining, root=ROOT, index_loader=None):
    """Trusted host grants; an optional host reader binds immutable index bytes."""
    if index_loader is not None and not callable(index_loader):
        raise ValueError('invalid trusted index reader')
    root = Path(root)
    catalog = read_catalog(root)
    data = load(root / 'presets/skill-taster.json')
    if (data.get('schema') != 'adf/source-preflight@1'
            or data.get('owner') != 'preset.skill-taster'
            or data.get('quark') != 'experiments/source-intake.json'
            or data['quark'] not in catalog[data['owner']].get('quarks', [])):
        raise ValueError('invalid preflight binding')
    if (not isinstance(payload, dict) or set(payload) != set(data['input'])
            or not nonempty_text(payload['source']) or not isinstance(payload['slice'], str)
            or (payload['revision'] is not None and not hex_identity(payload['revision'], (40,)))
            or type(payload['reopen']) is not bool):
        raise ValueError('invalid preflight payload')
    effect = 'preset.skill-taster:source-preflight'
    binding = resolve_effect(catalog, effect)
    if binding is None or binding[1] is None or binding[1]['symbol'] != 'taster_preflight':
        raise ValueError('missing scoped preflight effect')
    request = dict(effect=effect,
                   target=data['quark'], revision=revision, scope=scope,
                   payload_sha256=contract_hash(payload), mutates=False, cost=1)
    decision = guard_effect(request, trusted_grants, host_allowed=host_allowed,
                            prerequisites=prerequisites, budget_remaining=budget_remaining)
    if decision != 'ALLOWED':
        return {'status': decision, 'executed': False}
    index = (load(root / data['quark']) if index_loader is None
             else index_loader(data['quark']))
    result = source_lookup(index, payload['source'], payload['slice'],
                           payload['reopen'], payload['revision'])
    return {'status': 'OBSERVED', 'executed': True, 'result': result,
            'next': data['decisions'][result['decision']],
            'boundary': 'source-review routing only; not absorption proof'}


def resume_verification(record, *, current_snapshot, current_scope, root=ROOT):
    """Directly compose the existing batch-plan atom; no scheduler or run grant.
    The host independently observes current snapshot, scope and reuse policy.
    """
    root = Path(root)
    binding = load(root / 'presets/resume-verification.json')
    catalog = read_catalog(root)
    if (binding.get('schema') != 'adf/resume-connection@1'
            or binding.get('owner') != 'preset.resume-verification'
            or 'presets/resume-verification.json' not in catalog[binding['owner']].get('quarks', [])
            or binding.get('atom') != 'analyze.batch-plan'
            or binding['atom'] not in catalog):
        raise ValueError('invalid resume binding')
    if (not isinstance(record, dict) or record.get('schema') != binding['input_schema']
            or not isinstance(record.get('resume'), dict)
            or not hex_identity(current_snapshot) or not nonempty_text(current_scope)):
        return {'status': 'UNKNOWN', 'ready': [], 'close_allowed': False}
    ctx = record['resume']
    if ctx.get('snapshot') != current_snapshot or ctx.get('scope') != current_scope:
        return {'status': 'UNKNOWN', 'ready': [], 'close_allowed': False,
                'reason': 'current observation does not match saved resume scope'}
    result = batch_plan(record)
    decision = result['decision']
    return {'status': binding['decisions'][decision],
            'ready': result['resume']['dependency_ready'] if decision in ('SINGLE', 'SPLIT') else [],
            'close_allowed': decision == 'NO_PENDING', 'result': result,
            'boundary': 'read-only plan closure only; actual execution and parent mission separate'}


def advance(record, offers, *, scope_ready=False, root=ROOT):
    """Compose one next candidate from trusted, already classified host offers.
    Offers are prioritized by the actual owner; no dispatch, scheduler, budget
    reservation, or authority inferred from task input. Recheck before effects.
    """
    root = Path(root)
    contract = load(root / 'tools/verify/inherited_obligations.json')
    result = mission_evaluate(record, contract)
    required = {row['gate']: row['verdict'] for row in result['obligations']}
    inherited = {row['condition']: row for row in contract['rules']
                 if row['condition'] in required}
    if type(scope_ready) is not bool or not isinstance(offers, list):
        raise ValueError('invalid host offer population')
    if result['close_allowed']:
        return {'decision': 'CLOSE', 'next': None, 'mission': result, 'blocked': []}
    catalog = read_catalog(root) if offers else {}
    ready, blocked, seen = [], [], set()
    for offer in offers:
        if not isinstance(offer, dict):
            raise ValueError('invalid host offer')
        gate = offer['gate']
        if gate not in required or gate in seen:
            raise ValueError('unmatched or duplicate gate offer')
        seen.add(gate)
        if required[gate] == 'PASS':
            continue
        request = offer['request']
        deps = offer['depends_on']
        if (not isinstance(request, dict) or not isinstance(deps, list)
                or not all(nonempty_text(dep) for dep in deps)
                or len(set(deps)) != len(deps) or gate in deps):
            raise ValueError('invalid effect binding or prerequisites')
        effect = request.get('effect')
        binding = resolve_effect(catalog, effect)
        if (binding is None
                or request.get('revision') != result['revision']
                or request.get('scope') != result['scope']
                or request.get('payload_sha256') != contract_hash(offer['payload'])):
            blocked.append({'gate': gate, 'reason': 'unmatched effect binding'})
            continue
        policy_deps = inherited.get(gate, {}).get('mutation_requires', []) if request.get('mutates') is True else []
        unmet = [dep for dep in dict.fromkeys(deps + policy_deps) if required.get(dep) != 'PASS']
        if unmet:
            blocked.append({'gate': gate, 'reason': 'unmet prerequisite',
                            'conditions': unmet})
            continue
        if request.get('mutates') is True and not result['scope_complete']:
            blocked.append({'gate': gate, 'reason': 'scope unresolved'})
            continue
        decision = guard_effect(request, offer['grants'], host_allowed=offer['host_allowed'],
                                prerequisites=offer['prerequisites'],
                                budget_remaining=offer['budget_remaining'])
        if decision == 'ALLOWED':
            entry, adapter = binding
            ready.append({'gate': gate, 'entry': entry, 'adapter': adapter, 'request': request})
        else:
            blocked.append({'gate': gate, 'reason': decision})
    for gate, verdict in required.items():
        if verdict != 'PASS' and gate not in seen:
            row = {'gate':gate,'reason':'missing owner offer','verdict':verdict}
            if gate in inherited:
                row['owner'] = inherited[gate]['owner']
            blocked.append(row)
    _, decision, candidates = project(required, complete=result['scope_complete'],
                                       ready={row['gate'] for row in ready},
                                       scope_ready=scope_ready)
    next_effect = next((row for row in ready if row['gate'] in candidates), None)
    if decision != 'ADVANCE':
        next_effect = None
    return {'decision': decision, 'next': next_effect, 'mission': result, 'blocked': blocked,
            'boundary': 'trusted host preflight projection only; recheck actual authority and resources before execution'}


def retirement_check(record, *, phase, root=ROOT):
    """Apply the existing Disher acceptance requirements, not deletion authority."""
    root = Path(root)
    catalog = read_catalog(root)
    path = catalog['preset.disher']['route']
    contract = load(root / path)
    if (contract.get('schema') != 'adf/conditional-route@1'
            or contract.get('owner') != 'preset.disher'
            or phase not in ('before', 'after')):
        raise ValueError('invalid retirement binding')
    conditions = contract['retirement_conditions']
    if (set(conditions) != {'before', 'after'}
            or any(not isinstance(rows, list) or not rows
                   or not all(nonempty_text(k) for k in rows)
                   for rows in conditions.values())):
        raise ValueError('invalid retirement conditions')
    required = conditions['before'] + (conditions['after'] if phase == 'after' else [])
    result = mission_evaluate(record | {'required': record['required'] + required},
                              load(root / 'tools/verify/inherited_obligations.json'))
    return {'phase': phase, 'verdict': result['verdict'],
            'eligible': result['close_allowed'], 'mission': result,
            'boundary': 'scoped evidence eligibility only; no mutation permission or evidence authentication'}


def paired_benchmark(record, measurements, *, metric, unit, parity_contract_sha256):
    """Compose existing parity and measurement effects, matched by exact run ID.
    The caller establishes the frozen metric, common units, complete attempt
    cohort and actual observation provenance. This is not a runner or KEEP gate.
    """
    parity = parity_decide(record)
    if (not nonempty_text(metric) or not nonempty_text(unit)
            or parity_contract_sha256 != parity['contract_sha256']
            or not isinstance(measurements, dict)):
        raise ValueError('unbound benchmark measurement')
    arms = ('source', 'candidate')
    expected = {(case['id'], trial, arm) for case in record['contract']['cases']
                for trial in range(1, case['trials'] + 1) for arm in arms}
    observations = {(o['case'], o['trial'], o['arm']): o['run_id']
                    for o in record['observations'] if o['arm'] in arms}
    if (not set(measurements) <= set(observations.values())
            or any(v is not None and (type(v) is not int or v < 0)
                   for v in measurements.values())):
        raise ValueError('invalid or unmatched measurement')
    grades = {}
    for cell in parity['comparisons']:
        for arm in arms:
            grades.setdefault((cell['case'], cell['trial'], arm), []).append(cell[arm])
    result = {'parity': parity['verdict'], 'comparison': parity,
              'metric': metric, 'unit': unit, 'ratios': None, 'costs': None,
              'measurement_status': 'UNKNOWN',
              'boundary': 'declared paired cohort only; no adoption, source authentication or runner'}
    if set(observations) != expected:
        return result
    attempts = {arm: {} for arm in arms}
    for slot, run_id in observations.items():
        states = grades[slot]
        verdict = ('FAIL' if 'FAIL' in states else
                   'PASS' if all(v == 'PASS' for v in states) else 'UNKNOWN')
        attempts[slot[2]][run_id] = (measurements.get(run_id), verdict)
    result['costs'] = {arm: attempt_cost(rows) for arm, rows in attempts.items()}
    if set(measurements) != set(observations.values()) or any(v is None for v in measurements.values()):
        return result
    result['measurement_status'] = 'COMPLETE'
    repeats = {case['trials'] for case in record['contract']['cases']}
    if parity['verdict'] != 'PASS' or len(repeats) != 1 or any(v <= 0 for v in measurements.values()):
        return result
    count = repeats.pop()
    tasks = {case['id']: [[measurements[observations[case['id'], n, arm]]
                           for n in range(1, count + 1)] for arm in arms]
             for case in record['contract']['cases']}
    try:
        result['ratios'] = task_ratios(tasks, count)
    except (ValueError, OverflowError):
        result['measurement_status'] = 'RATIO_UNSUPPORTED'
    return result


def coverage_mission(mission, record, *, gate, expected_contract_sha256,
                     current_revision, current_snapshot, owner_source, root=ROOT):
    """Reconcile one explicitly assigned read-only coverage gate.
    The host binds the frozen unit contract, observed current identities and
    gate to its approved acceptance. This cannot discharge inherited owner
    obligations or authenticate observations.
    """
    root = Path(root)
    contract = load(root / 'tools/verify/inherited_obligations.json')
    original = mission_evaluate(mission, contract)
    if (not nonempty_text(gate) or gate not in mission['required']
            or gate in {r['condition'] for r in contract['rules']}
            or not nonempty_text(owner_source)
            or not hex_identity(expected_contract_sha256)
            or not hex_identity(current_snapshot)
            or not hex_identity(current_revision, (40, 64))):
        raise ValueError('unbound coverage gate or observation')
    if original['revision'] != current_revision:
        return {'coverage_verdict':'UNKNOWN', 'mission':None, 'plan':None,
                'boundary':'current revision differs from parent; reobserve mission'}
    resumed = resume_verification(record, current_snapshot=current_snapshot,
                                  current_scope=mission['scope'], root=root)
    result = resumed.get('result')
    observed = (result is not None and
                result['resume']['contract_sha256'] == expected_contract_sha256)
    verdict = 'UNKNOWN'
    if observed:
        states = {row['verdict'] for row in result['resume']['observations']}
        verdict = ('FAIL' if 'FAIL' in states else
                   'PASS' if resumed['close_allowed'] else 'UNKNOWN')
    evidence = [e for e in mission['evidence']
                if e['gate'] != gate or e['verdict'] != 'PASS']
    evidence.append(dict(gate=gate, revision=mission['revision'], scope=mission['scope'],
                         verdict=verdict, source=owner_source))
    return {'coverage_verdict':verdict, 'plan':result if observed else None,
            'mission':mission_evaluate(mission | {'evidence':evidence}, contract),
            'boundary':'one scoped coverage gate; other obligations and actual execution stay independent'}


def rebase_reuse(prior, current, *, reuse_allowed, footprint_complete, same_patch):
    """Narrow cross-revision eligibility, not a proof collector or receipt issuer.
    The host supplies authentic prior PASS, approved condition, independent
    complete footprint and actual committed entry identities (including modes),
    plus relevant input/method/environment identities. No stale CI/approval/live
    observations: this adapter accepts immutable-subject evidence only.
    """
    if any(type(x) is not bool for x in (reuse_allowed, footprint_complete, same_patch)):
        raise ValueError('explicit reuse and footprint policy required')
    def valid(item):
        return (isinstance(item, dict)
                and all(nonempty_text(item.get(k)) for k in ('condition','subject','scope','source'))
                and hex_identity(item.get('revision'), (40,64))
                and all(hex_identity(item.get(k)) for k in
                        ('contract_sha256','method_sha256','environment_sha256','inputs_sha256'))
                and isinstance(item.get('entries'), dict)
                and bool(item['entries'])
                and all(nonempty_text(k) and hex_identity(v) for k,v in item['entries'].items()))
    if not valid(prior) or not valid(current):
        return {'status':'UNKNOWN','eligible':False,'reason':'unusable observation identity'}
    if not reuse_allowed or prior.get('kind') != 'immutable-subject' or current.get('kind') != 'immutable-subject':
        return {'status':'RECHECK','eligible':False,'reason':'fresh evidence required'}
    if not footprint_complete or prior.get('verdict') != 'PASS':
        return {'status':'UNKNOWN','eligible':False,'reason':'incomplete footprint or prior PASS missing'}
    keys = ('subject','condition','scope','contract_sha256','method_sha256',
            'environment_sha256','inputs_sha256','entries')
    changed = [k for k in keys if prior[k] != current[k]]
    if not same_patch or changed:
        return {'status':'RECHECK','eligible':False,
                'reason':'patch or relevant identity changed','changed':changed}
    return {'status':'ELIGIBLE','eligible':True,'prior_revision':prior['revision'],
            'current_revision':current['revision'],'prior_source':prior['source'],
            'current_source':current['source'],
            'boundary':'eligibility only; parent owner decides reuse, no synthesized PASS'}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('owner', help='registered preset with a conditional route Quark')
    parser.add_argument('facts', type=Path, nargs='?')
    parser.add_argument('--conditions', action='store_true', help='show selected route classification keys')
    args = parser.parse_args()
    try:
        if args.conditions:
            if args.facts is not None:
                raise ValueError('conditions mode takes no facts')
            result = route_conditions(args.owner) | {'status':'FOUND'}
        else:
            if args.facts is None:
                raise ValueError('facts required')
            result = routes(args.owner, load(args.facts))
    except (OSError, ValueError, TypeError, KeyError, AttributeError):
        result = {'status': 'UNKNOWN', 'error': 'unusable route or observations'}
    print(json.dumps(result, ensure_ascii=False))
    return 3 if result['status'] == 'UNKNOWN' else 0


if __name__ == '__main__':
    raise SystemExit(main())
