#!/usr/bin/env python3
"""Pack declared verifiable units into bounded sequential calls; advise on independence."""
import argparse
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'verify'))
from evidence_json import load, nonempty_text as nonempty, hex_identity as digest, contract_hash


def names(value):
    if (not isinstance(value, list) or not all(isinstance(x, str) and x.strip() for x in value)
            or len(value) != len(set(value))):
        raise ValueError('expected unique nonempty names')
    return set(value)


def positive(value):
    return type(value) is int and value > 0


def conflicts(a, b):
    if not a['footprint_complete'] or not b['footprint_complete']:
        return True
    return footprint_conflict((set(a['reads']), set(a['writes'])),
                              (set(b['reads']), set(b['writes'])))


def footprint_conflict(a, b):
    if a is None or b is None:
        return True
    ar, aw = a
    br, bw = b
    return bool(aw & (br | bw) or bw & ar)


def reconcile_observed_footprint(unit):
    """Compare a supplied scoped observation; never infer future completeness."""
    observation = unit['observed_footprint']
    if (not isinstance(observation, dict)
            or set(observation) != {'reads', 'writes', 'complete'}
            or type(observation['complete']) is not bool):
        raise ValueError('invalid observed footprint')
    dr, dw = names(unit['reads']), names(unit['writes'])
    ar, aw = names(observation['reads']), names(observation['writes'])
    extra_reads, extra_writes = ar - dr, aw - dw
    complete = observation['complete']
    return {
        'unit': unit['id'],
        'status': ('CONTRADICTION' if extra_reads or extra_writes else
                   'NO_CONTRADICTION' if complete else 'UNKNOWN'),
        'undeclared_reads': sorted(extra_reads),
        'undeclared_writes': sorted(extra_writes),
        'unobserved_declared_reads': sorted(dr - ar) if complete else None,
        'unobserved_declared_writes': sorted(dw - aw) if complete else None,
    }


def resume_units(units, resume, *, invalid_footprints=frozenset()):
    """Reuse only explicitly permitted read-only evidence at the exact observed snapshot."""
    snapshot, scope, evidence = resume['snapshot'], resume['scope'], resume['evidence']
    if not digest(snapshot) or not nonempty(scope) or not isinstance(evidence, list):
        raise ValueError('invalid resume context')
    contracts = []
    for u in units:
        if not u['footprint_complete'] or u['writes'] or type(u['reuse_allowed']) is not bool:
            raise ValueError('resume requires complete read-only units and explicit reuse policy')
        contracts.append({key: u[key] for key in ('id', 'acceptance', 'reuse_allowed', 'footprint_complete')}
                         | {key: sorted(u[key]) for key in ('depends_on', 'reads', 'writes')})
    contract = contract_hash(contracts)
    by_unit = {}
    for e in evidence:
        if (not nonempty(e['unit']) or not digest(e['snapshot']) or not digest(e['contract_sha256'])
                or not nonempty(e['scope']) or not nonempty(e['source'])
                or e['verdict'] not in ('PASS', 'FAIL', 'UNKNOWN')):
            raise ValueError('invalid resume evidence')
        if e['snapshot'] == snapshot and e['scope'] == scope and e['contract_sha256'] == contract:
            by_unit.setdefault(e['unit'], []).append(e)
    reused, pending, observations = set(), [], []
    for u in units:
        rows = by_unit.get(u['id'], [])
        states = {e['verdict'] for e in rows}
        verdict = 'FAIL' if 'FAIL' in states else 'PASS' if states == {'PASS'} else 'UNKNOWN'
        observations.append(dict(unit=u['id'], verdict=verdict,
                                 sources=[e['source'] for e in rows]))
        if (u['id'] not in invalid_footprints and u['reuse_allowed']
                and states == {'PASS'} and set(u['depends_on']) <= reused):
            reused.add(u['id'])
        else:
            reason = ('observed footprint unresolved' if u['id'] in invalid_footprints else
                      'policy requires rerun' if not u['reuse_allowed'] else
                      'unresolved failure' if 'FAIL' in states else
                      'evidence missing or unknown' if states != {'PASS'} else 'prerequisite not reused')
            pending.append({'unit': u['id'], 'reason': reason})
    return [u for u in units if u['id'] not in reused], {
        'snapshot': snapshot, 'scope': scope, 'contract_sha256': contract,
        'observations': observations,
        'reused': [u['id'] for u in units if u['id'] in reused], 'pending': pending,
        'dependency_ready': [u['id'] for u in units if u['id'] not in reused and set(u['depends_on']) <= reused],
    }


def validate_units(units):
    """Validate the graph once and retain canonical footprints for pair checks."""
    if not isinstance(units, list) or not units:
        raise ValueError('nonempty ordered units required')
    ancestors, footprints = {}, {}
    for u in units:
        uid = u['id']
        if not isinstance(uid, str) or not uid.strip() or uid in ancestors:
            raise ValueError('invalid or duplicate unit ID')
        deps = names(u['depends_on'])
        if not deps <= ancestors.keys():
            raise ValueError('missing dependency or non-topological order')
        ancestors[uid] = deps | set().union(*(ancestors[d] for d in deps))
        if not isinstance(u['acceptance'], str) or not u['acceptance'].strip():
            raise ValueError('missing independent acceptance condition')
        if u['estimate_ms'] is not None and not positive(u['estimate_ms']):
            raise ValueError('invalid unit estimate')
        if type(u['footprint_complete']) is not bool:
            raise ValueError('footprint completeness must be boolean')
        reads, writes = names(u['reads']), names(u['writes'])
        footprints[uid] = (reads, writes) if u['footprint_complete'] else None
    return ancestors, footprints


def plan(record):
    if record['schema'] != 'adf/batch-plan@1':
        raise ValueError('unsupported schema')
    budget = record['budget_ms']
    if budget is not None and not positive(budget):
        raise ValueError('invalid budget')
    units = record['units']
    ancestors, footprints = validate_units(units)
    extra = {}
    observations = [reconcile_observed_footprint(u) for u in units
                    if 'observed_footprint' in u]
    invalid = {o['unit'] for o in observations if o['status'] != 'NO_CONTRADICTION'}
    if observations:
        extra['footprint_observations'] = observations
        for uid in invalid:
            footprints[uid] = None
    if 'resume' in record:
        units, resume = resume_units(units, record['resume'], invalid_footprints=invalid)
        extra['resume'] = resume
        if invalid:
            resume['dependency_ready'] = []
            return {'decision': 'UNKNOWN', 'reason': 'observed footprint unresolved',
                    'blocked_units': [u['id'] for u in units if u['id'] in invalid],
                    'batches': [], 'independent_pairs': []} | extra
    if budget is not None:
        blocked = [u['id'] for u in units if u['estimate_ms'] is None or u['estimate_ms'] > budget]
        if blocked:
            return {'decision': 'UNKNOWN', 'reason': 'unit estimate missing or indivisible unit exceeds budget',
                    'blocked_units': blocked, 'batches': [], 'independent_pairs': []} | extra
    batches, current, cost = [], [], 0
    for u in units:
        estimate = u['estimate_ms'] or 0
        if budget is not None and current and cost + estimate > budget:
            batches.append(current)
            current, cost = [], 0
        current.append(u['id'])
        cost += estimate
    if current:
        batches.append(current)
    pairs = [[a['id'], b['id']] for i, a in enumerate(units) for b in units[i + 1:]
             if a['id'] not in ancestors[b['id']] and not footprint_conflict(footprints[a['id']], footprints[b['id']])]
    return {'decision': 'NO_PENDING' if not batches else 'SINGLE' if len(batches) == 1 else 'SPLIT', 'batches': batches,
            'independent_pairs': pairs,
            'boundary': 'declared units, estimates and resource domains only; no execution or acceptance proof'} | extra


def pending_batch_trigger(count, elapsed, *, count_above, age_above, complete):
    """Read-only batching hint, not a timer, queue or permission.

    Elapsed ticks are since the caller's explicitly defined batch anchor.
    A nonempty batch is due above the count OR elapsed threshold.
    """
    if (type(complete) is not bool
            or any(type(v) is not int or v < 0 for v in (count_above,age_above))):
        raise ValueError('explicit nonnegative thresholds and coverage required')
    for v in (count,elapsed):
        if v is not None and (type(v) is not int or v < 0):
            raise ValueError('invalid pending observation')
    if count is not None and count > count_above:
        return 'DUE'
    if count is not None and count > 0 and elapsed is not None and elapsed > age_above:
        return 'DUE'
    if not complete or count is None:
        return 'UNKNOWN'
    if count == 0:
        return 'EMPTY'
    if elapsed is None:
        return 'UNKNOWN'
    return 'WAIT'


def dirty_directory_frontier(rows, *, complete):
    """Select dirty directories whose dirty child directories are resolved.

    Explicit stable directory inventory: (path, dirty, excluded, inspectable).
    Root path is empty. None means unknown. No lock, scan or recomputation.
    """
    if type(complete) is not bool or not isinstance(rows,(list,tuple)) or len(rows)>100000:
        raise ValueError('bounded directory inventory and coverage required')
    tree={}
    children={}
    for row in rows:
        if not isinstance(row,(list,tuple)) or len(row)!=4:
            raise ValueError('invalid directory row')
        path,dirty,excluded,inspectable=row
        if (type(path) is not str or len(path)>4096 or '\0' in path or '\\' in path
                or (path and any(x in ('','.','..') for x in path.split('/')))
                or path in tree or any(v is not None and type(v) is not bool
                    for v in (dirty,excluded,inspectable))):
            raise ValueError('invalid or duplicate directory observation')
        tree[path]=(dirty,excluded,inspectable)
        if path:
            children.setdefault(path.rpartition('/')[0],[]).append(path)
    if '' not in tree or tree[''][1] is not False or not children.keys() <= tree.keys():
        raise ValueError('explicit included root and parent rows required')
    if not complete:
        return dict(state='UNKNOWN',ready=[],blocked=[''])
    ready,blocked=[],[]
    stack=['']
    while stack:
        path=stack.pop()
        dirty,excluded,inspectable=tree[path]
        if excluded is True or dirty is False:
            continue
        if excluded is None or dirty is None or inspectable is not True:
            blocked.append(path)
            continue
        has_unresolved_child=False
        for child in children.get(path,[]):
            d,e,_=tree[child]
            if e is True or d is False:
                continue
            has_unresolved_child=True
            stack.append(child)
        if not has_unresolved_child:
            ready.append(path)
    return dict(state='PARTIAL' if blocked else 'OBSERVED',
                ready=sorted(ready),blocked=sorted(blocked))


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('record', type=Path)
    p.add_argument('--current-snapshot', help='independently observed current snapshot digest')
    p.add_argument('--current-scope', help='independently bound current scope')
    p.add_argument('--mission', type=Path, help='optional parent mission evidence record')
    p.add_argument('--gate', help='approved parent coverage condition')
    p.add_argument('--contract-sha256', help='approved frozen unit contract digest')
    p.add_argument('--current-revision', help='independently observed parent revision')
    p.add_argument('--owner-source', help='actual owner evidence reference')
    args = p.parse_args()
    try:
        record = load(args.record)
        current = (args.current_snapshot,args.current_scope)
        parent = (args.mission,args.gate,args.contract_sha256,
                  args.current_revision,args.owner_source)
        if any(v is not None for v in parent):
            if any(v is None for v in (*current,*parent)):
                raise ValueError('complete parent coverage binding required')
            from structural_path import coverage_mission
            mission = load(args.mission)
            if mission['scope'] != args.current_scope:
                raise ValueError('current scope differs from parent')
            result = coverage_mission(mission,record,gate=args.gate,
                         expected_contract_sha256=args.contract_sha256,
                         current_revision=args.current_revision,
                         current_snapshot=args.current_snapshot,
                         owner_source=args.owner_source)
            verdict = result['mission']['verdict'] if result['mission'] else 'UNKNOWN'
            print(json.dumps(result))
            return {'PASS':0,'FAIL':2,'UNKNOWN':3}[verdict]
        if any(v is not None for v in current):
            if any(v is None for v in current):
                raise ValueError('current snapshot and scope required together')
            from structural_path import resume_verification
            result = resume_verification(record,current_snapshot=args.current_snapshot,
                                         current_scope=args.current_scope)
            print(json.dumps(result))
            return 3 if result['status'] in ('UNKNOWN','REOBSERVE_OR_REPLAN') else 0
        result = plan(record)
    except (OSError, ValueError, TypeError, KeyError, AttributeError):
        result = {'decision': 'UNKNOWN', 'reason': 'invalid planning record', 'batches': [], 'independent_pairs': []}
    print(json.dumps(result))
    return 3 if result['decision'] == 'UNKNOWN' else 0


if __name__ == '__main__':
    raise SystemExit(main())
