#!/usr/bin/env python3
"""Verify scoped absorption registration, not source lookup or evidence grading."""
import argparse
import json
from pathlib import Path
import sys

from evidence_json import load, nonempty_text as text, hex_identity, contract_hash
from skill_parity import decide as decide_parity
from docs_governance.markdown_links import normalize_link_target

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools' / 'analyze'))
from source_intake import read_index
from capability_lookup import read_catalog_snapshot


def local_file(root, value):
    if not text(value) or Path(value).is_absolute():
        raise ValueError('repository-relative evidence/entry required')
    path = (root / value).resolve()
    if not path.is_relative_to(root.resolve()) or not path.is_file():
        raise ValueError('unresolved repository entry/evidence')
    return path


def strings(values, required=True):
    return (isinstance(values, list) and (bool(values) or not required)
            and all(text(x) and x == x.strip() for x in values)
            and len(set(values)) == len(values))


def resolve_owner(root, owner, verify=False, *, snapshot=None):
    """Use the existing canonical index or directly linked kernel contract."""
    if not text(owner):
        raise ValueError('invalid owner identity')
    catalog, kernel_entries = read_catalog_snapshot(root) if snapshot is None else snapshot
    row = catalog.get(owner)
    if row is not None:
        if verify and 'Verify' not in row['roles']:
            raise ValueError('owner evidence requires a Verify capability')
        links = [row['entry']['target']]
    elif not verify:
        links = [x for x in kernel_entries if x == owner]
    else:
        raise ValueError('unresolved canonical capability')
    if len(links) != 1:
        raise ValueError('unresolved or ambiguous canonical entry')
    target = normalize_link_target(links[0])
    if target is None:
        raise ValueError('external route is not an ADF-owned entry')
    local_file(root, target)
    return links[0]


def check_proof(root, row, admission, *, snapshot=None):
    proof = admission['proof']
    if not isinstance(proof, dict) or set(proof) != {'kind', 'path'}:
        raise ValueError('select applicable proof route')
    record = load(local_file(root, proof['path']))
    effects = set(admission['effects'])
    if proof['kind'] == 'skill-parity':
        required = record['contract'].get('required_effects')
        if not strings(required) or set(required) != effects:
            raise ValueError('paired effect scope differs')
        result = decide_parity(record)
        coverage = result.get('effect_coverage', {}).get('verdict')
        return 'FAIL' if result['verdict'] == 'FAIL' else (
            'PASS' if result['verdict'] == coverage == 'PASS' else 'UNKNOWN')
    if proof['kind'] != 'owner-verdict' or admission['kind'] != 'executable':
        raise ValueError('reasoning/composition need paired behavioral proof')
    if (record['revision'] != row['evidence_revision'] or
            not hex_identity(record['revision'], (40,)) or
            record['scope'] != row['scope'] or not text(record['scope'])):
        raise ValueError('owner evidence identity/scope mismatch')
    resolve_owner(root, record['verifier'], verify=True, snapshot=snapshot)
    observations = record['obligations']
    if not isinstance(observations, list):
        raise ValueError('owner obligations required')
    seen = {}
    for obs in observations:
        gate, verdict = obs['gate'], obs['verdict']
        if gate not in effects or gate in seen or verdict not in ('PASS', 'FAIL', 'UNKNOWN'):
            raise ValueError('invalid owner obligation')
        refs = [obs.get(k) for k in ('source', 'candidate', 'comparison')]
        seen[gate] = verdict if strings(refs) else 'UNKNOWN'
    if 'FAIL' in seen.values():
        return 'FAIL'
    return 'PASS' if set(seen) == effects and set(seen.values()) == {'PASS'} else 'UNKNOWN'


def decide(data, baseline, root=ROOT):
    _, _, history, _ = read_index(data)
    _, _, old, _ = read_index(baseline)
    legacy = {contract_hash(x) for x in old if 'admission' not in x
              and x.get('classification') != 'provider-proof'}
    identities = {contract_hash(x) for x in history}
    rows = []
    for p in old:
        if contract_hash(p) not in identities:
            rows.append(dict(source=p['source'], slice=p['slice'], scope=p['scope'],
                             verdict='FAIL',
                             reason='historical receipt removed, changed or reclassified'))
    snapshot = None
    for row in history:
        if row.get('classification') == 'provider-proof' or contract_hash(row) in legacy:
            continue
        result = dict(source=row['source'], slice=row['slice'], scope=row['scope'])
        try:
            a = row['admission']
            if not isinstance(a, dict) or set(a) != {'kind','disposition','effects','owners','proof','retained_dependencies'}:
                raise ValueError('structured admission required')
            if a['kind'] not in ('reasoning','composition','executable') or a['disposition'] not in ('reuse','strengthen','new'):
                raise ValueError('invalid effect kind/disposition')
            if not strings(a['effects']) or not strings(a['owners']) or not strings(a['retained_dependencies'], False):
                raise ValueError('missing or duplicate effects/owners/dependencies')
            if snapshot is None:
                snapshot = read_catalog_snapshot(root)
            result['entries'] = [resolve_owner(root, owner, snapshot=snapshot)
                                 for owner in a['owners']]
            result['verdict'] = check_proof(root, row, a, snapshot=snapshot)
        except (OSError, ValueError, TypeError, KeyError, AttributeError, OverflowError):
            result.update(verdict='UNKNOWN', reason='missing or invalid admission/evidence')
        rows.append(result)
    states = {r['verdict'] for r in rows}
    verdict = 'FAIL' if 'FAIL' in states else 'UNKNOWN' if 'UNKNOWN' in states else 'PASS'
    return dict(verdict=verdict, obligations=rows,
                boundary='registration consistency only; actual semantic scope, evidence authenticity and authority remain owner obligations')


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('baseline', type=Path)
    p.add_argument('--index', type=Path, default=ROOT / 'experiments/source-intake.json')
    args = p.parse_args()
    try:
        result = decide(load(args.index), load(args.baseline))
    except (OSError, ValueError, TypeError, KeyError, AttributeError, OverflowError):
        result = dict(verdict='UNKNOWN', reason='unusable intake evidence')
    print(json.dumps(result, ensure_ascii=False))
    return {'PASS': 0, 'FAIL': 2, 'UNKNOWN': 3}[result['verdict']]


if __name__ == '__main__':
    raise SystemExit(main())
