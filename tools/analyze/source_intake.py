#!/usr/bin/env python3
"""Local Skill Taster source preflight; no upstream I/O or authority grant."""
import argparse
from datetime import datetime
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys
from urllib.parse import urlsplit

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools' / 'verify'))
from evidence_json import load, load_bytes, MAX_BYTES, hex_identity, contract_hash

PART = re.compile(r'[A-Za-z0-9_.-]+\Z')
REV = re.compile(r'[0-9a-f]{40}\Z')


def parts(path):
    items = path.strip('/').split('/') if path.strip('/') else []
    if any(not PART.fullmatch(p) or p in ('.', '..') for p in items):
        raise ValueError('invalid path')
    return items


def identity(value):
    value = value.strip()
    if value.startswith('git@github.com:'):
        value = 'https://github.com/' + value[len('git@github.com:'):]
    if value.lower().startswith('github.com/'):
        value = 'https://' + value
    u = urlsplit(value)
    if u.scheme not in ('http', 'https') or u.netloc.lower() != 'github.com':
        raise ValueError('unresolved source identity')
    p = parts(u.path)
    if len(p) < 2:
        raise ValueError('missing repository')
    p[1] = p[1].lower().removesuffix('.git')
    if p[1] in ('', '.', '..'):
        raise ValueError('missing repository')
    tail, rev = p[2:], None
    if tail and tail[0] in ('tree', 'blob'):
        if len(tail) < 2 or not (tail[1] in ('main', 'master') or REV.fullmatch(tail[1])):
            raise ValueError('ambiguous revision; use canonical identity and --slice')
        rev, tail = tail[1], tail[2:]
    return 'github.com/' + '/'.join(p[:2]).lower(), '/'.join(tail), rev


def read_index(data):
    if not isinstance(data, dict) or set(data) != {'sources'} or not isinstance(data['sources'], list):
        raise ValueError('invalid intake index')
    rows, aliases, distilled = {}, {}, []
    for row in data['sources']:
        if not isinstance(row, dict) or set(row) - {'distilled', 'provider_proofs'} != {'id', 'aliases', 'revision', 'state', 'covered', 'receipt'}:
            raise ValueError('invalid intake entry')
        repo, path, rev = identity(row['id'])
        key = repo + ('/' + path if path else '')
        if key != row['id'] or rev or key in rows or not REV.fullmatch(row['revision']):
            raise ValueError('invalid or duplicate source')
        if row['state'] not in ('CLOSED', 'PARTIAL') or not isinstance(row['covered'], list):
            raise ValueError('invalid intake state')
        if not isinstance(row['receipt'], str) or not row['receipt'].strip():
            raise ValueError('missing receipt')
        for item in row['covered']:
            if not isinstance(item, str) or not parts(item):
                raise ValueError('invalid covered slice')
        if not isinstance(row['aliases'], list):
            raise ValueError('invalid aliases')
        for alias in row['aliases']:
            if not isinstance(alias, str) or not alias.strip() or alias.casefold() in aliases:
                raise ValueError('ambiguous alias')
            aliases[alias.casefold()] = key
        rows[key] = row
        history = row.get('distilled', [])
        proofs = row.get('provider_proofs', [])
        if not isinstance(history, list) or not isinstance(proofs, list):
            raise ValueError('invalid intake history')
        for item, provider_only in [(x, False) for x in history] + [(x, True) for x in proofs]:
            if not isinstance(item, dict) or set(item) - ({'admission'} if not provider_only else set()) != {'slice', 'names', 'revision', 'scope', 'receipt', 'recorded_at', 'evidence_revision'}:
                raise ValueError('invalid distillation entry')
            selected = item['slice']
            if not isinstance(selected, str) or '/'.join(parts(selected)) != selected:
                raise ValueError('invalid distilled slice')
            if (not REV.fullmatch(item['revision']) or
                    not REV.fullmatch(item['evidence_revision'])):
                raise ValueError('invalid distilled revision')
            stamp = item['recorded_at']
            if not isinstance(stamp, str) or not re.fullmatch(r'\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z', stamp):
                raise ValueError('invalid recorded time')
            datetime.strptime(stamp, '%Y-%m-%dT%H:%M:%SZ')
            if any(not isinstance(item[k], str) or not item[k].strip() for k in ('scope', 'receipt')):
                raise ValueError('missing distillation scope or receipt')
            if not isinstance(item['names'], list) or not item['names']:
                raise ValueError('missing distillation names')
            if any(not isinstance(n, str) or not n.strip() or n != n.strip() for n in item['names']):
                raise ValueError('invalid distillation name')
            entry = {'source': key, **item}
            if provider_only:
                entry['classification'] = 'provider-proof'
            if any((x['source'], x['slice'], x['revision'], x['scope']) ==
                   (key, selected, item['revision'], item['scope']) for x in distilled):
                raise ValueError('duplicate distillation entry')
            distilled.append(entry)
    if any(alias in rows and aliases[alias] != alias for alias in aliases):
        raise ValueError('alias collides with canonical source')
    names = {}
    for item in distilled:
        target = (item['source'], item['slice'])
        for name in item['names']:
            folded = name.casefold()
            if ((folded in names and names[folded] != target) or
                    (folded in aliases and (aliases[folded], '') != target) or
                    (folded in rows and (folded, '') != target)):
                raise ValueError('ambiguous distillation name')
            names[folded] = target
    return rows, aliases, distilled, names


def lookup(data, source, slice_path='', reopen=False, target_revision=None):
    rows, aliases, distilled, names = read_index(data)
    raw = source.strip().casefold()
    if raw in names and not slice_path:
        key, selected = names[raw]
        revision = None
    elif raw in aliases:
        key, selected, revision = aliases[raw], '', None
    else:
        repo, tail, revision = identity(source)
        if tail and slice_path:
            raise ValueError('provide slice once')
        tail = tail or '/'.join(parts(slice_path))
        slice_path = ''
        full = repo + ('/' + tail if tail else '')
        matches = [k for k in rows if full == k or full.startswith(k + '/')]
        key = max(matches, key=len) if matches else repo
        selected = full[len(key):].strip('/')
    if slice_path and selected:
        raise ValueError('provide slice once')
    selected = '/'.join(parts(slice_path or selected))
    if target_revision is not None:
        if not REV.fullmatch(target_revision) or revision not in (None, 'main', 'master', target_revision):
            raise ValueError('invalid or conflicting target revision')
        revision = target_revision
    if reopen and not selected:
        raise ValueError('reopen requires a bounded slice')
    row = rows.get(key)
    result = {'source': key, 'slice': selected, 'requested_revision': revision,
              'decision_scope': 'source-review'}
    if row is None:
        return result | {'decision': 'NEW'}
    result |= {'recorded_revision': row['revision'], 'receipt': row['receipt']}
    history = [x for x in distilled if x['source'] == key and x['slice'] == selected]
    if history:
        absorbed = [x for x in history if x.get('classification') != 'provider-proof']
        provider = [x for x in history if x.get('classification') == 'provider-proof']
        if absorbed:
            result['distilled'] = absorbed
        if provider:
            result['provider_proofs'] = provider
        latest = max(absorbed or provider, key=lambda x: x['recorded_at'])
        baseline = latest['revision']
        if not absorbed:
            result['comparison_scope'] = 'provider-proof'
        result['comparison'] = {
            'baseline_revision': baseline,
            'target_revision': revision if revision not in ('main', 'master') else None,
            'state': ('NOT_CHECKED' if revision in (None, 'main', 'master') else
                      'SAME' if revision == baseline else 'DIFFERENT'),
        }
    if reopen:
        decision = 'DELTA'
    elif revision not in (None, 'main', 'master', row['revision']):
        decision = 'UNKNOWN'
    elif not selected:
        decision = 'SKIP' if row['state'] == 'CLOSED' else 'UNKNOWN'
    elif selected in row['covered'] or (
        selected.startswith('skills/') and selected.count('/') == 2
        and selected.endswith('/SKILL.md') and selected.removesuffix('/SKILL.md') in row['covered']
    ):
        decision = 'SKIP'
    else:
        decision = 'DELTA' if row['state'] == 'PARTIAL' else 'UNKNOWN'
    return result | {'decision': decision}


def pinned_lookup(payload, revision, *, root=ROOT):
    """Explicit local read-only host entry at an independently approved ADF pin.

    Actual Git object bytes, not task-supplied grants or a mutable source
    ledger, feed the existing Taster owner. The trusted running checkout
    must be the approved pin and tracked-clean; no concurrent/untrusted code
    isolation claim. This is one source-review lookup, never intake/admission.
    """
    from structural_path import advance, taster_preflight
    from git_delta import git_reader, check_index, validate_range, old_blob
    root = Path(root).resolve()
    target = 'experiments/source-intake.json'
    scope = 'pinned local source lookup'
    def blocked(reason):
        return {'status':'UNKNOWN','executed':False,'reason':reason}
    if not hex_identity(revision,(40,64)):
        return blocked('exact approved ADF commit required')

    try:
        observed_root, git = git_reader(root, timeout=10)
        if observed_root.resolve() != root:
            return blocked('approved repository root required')
        validate_range(git,revision,revision)
    except (OSError,ValueError,subprocess.SubprocessError):
        return blocked('approved Git identity unavailable')

    def current():
        try:
            check_index(git,revision)
            return not git('status','--porcelain=v1','-z','--untracked-files=no',
                           '--ignore-submodules=none')
        except (OSError,ValueError,subprocess.SubprocessError):
            return False

    if not current():
        return blocked('checkout differs from approved tracked-clean pin')
    request = dict(effect='preset.skill-taster:source-preflight',target=target,
                   revision=revision,scope=scope,payload_sha256=contract_hash(payload),
                   mutates=False,cost=1)
    grant = request | dict(status='allowed',source='explicit pinned local lookup CLI')
    checks = dict.fromkeys(('binding','authority','policy','resource_boundary','budget'),'PASS')
    mission = dict(schema='adf/mission-gate@1',revision=revision,scope=scope,
                   policy_complete=True,scope_complete=True,
                   facts=dict.fromkeys(('ui_change','rust_effect','capability_change',
                                        'external_impact','preservation_claim'),'no'),
                   required=['source.lookup'],evidence=[])
    offer = dict(gate='source.lookup',request=request,payload=payload,depends_on=[],
                 grants=[grant],host_allowed=True,prerequisites=checks,budget_remaining=1)
    selected = advance(mission,[offer],root=root)
    if (selected['decision']!='ADVANCE' or selected['next']['request']!=request
            or selected['next']['adapter']['symbol']!='taster_preflight'):
        return blocked('scoped effect not ready')
    identity = []
    def pinned_index(path):
        if path!=target or not current():
            raise ValueError('source binding changed')
        raw = old_blob(git,revision,target,max_bytes=MAX_BYTES)
        if raw is None:
            raise ValueError('source ledger unavailable at approved pin')
        identity.append(hashlib.sha256(raw).hexdigest())
        return load_bytes(raw)
    actual = taster_preflight(payload,revision=revision,scope=scope,root=root,
                              trusted_grants=[grant],host_allowed=True,
                              prerequisites=checks,budget_remaining=1,index_loader=pinned_index)
    if not actual['executed']:
        return actual
    stable = current() and len(identity)==1
    verdict = 'PASS' if stable and actual['result']['decision']!='UNKNOWN' else 'UNKNOWN'
    mission['evidence'].append(dict(gate='source.lookup',revision=revision,scope=scope,
                                   verdict=verdict,source='Git blob '+(identity[0] if identity else 'unknown')))
    finished = advance(mission,[],root=root)
    return actual | {'status':actual['status'] if stable else 'UNKNOWN',
                     'mission':finished['mission'],'close_allowed':finished['mission']['close_allowed'],
                     'source_blob_sha256':identity[0] if identity else None}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('source', nargs='?')
    parser.add_argument('--list-distilled', action='store_true', help='list recorded scoped distillations')
    parser.add_argument('--slice', default='')
    parser.add_argument('--revision', help='explicit target upstream commit SHA')
    parser.add_argument('--adf-revision', help='explicit approved local ADF Git pin; guarded read-only lookup')
    parser.add_argument('--reopen', action='store_true')
    parser.add_argument('--index', type=Path, default=ROOT / 'experiments' / 'source-intake.json')
    args = parser.parse_args()
    if args.adf_revision is not None:
        try:
            if (args.list_distilled or args.source is None
                    or args.index != ROOT / 'experiments/source-intake.json'):
                raise ValueError('pinned mode only accepts one registered source lookup')
            payload=dict(source=args.source,slice=args.slice,revision=args.revision,reopen=args.reopen)
            actual=pinned_lookup(payload,args.adf_revision)
        except (OSError,ValueError,TypeError,AttributeError,KeyError,OverflowError,
                subprocess.SubprocessError):
            actual={'status':'UNKNOWN','executed':None,'error':'unusable pinned host lookup'}
        print(json.dumps(actual,ensure_ascii=False))
        return 0 if actual.get('close_allowed') is True else 3
    try:
        data = load(args.index)
        if args.list_distilled:
            if args.source is not None or args.slice or args.reopen or args.revision:
                raise ValueError('list mode takes no source or slice')
            _, _, history, _ = read_index(data)
            print(json.dumps([x for x in history if x.get('classification') != 'provider-proof'], ensure_ascii=False))
            return 0
        if args.source is None:
            raise ValueError('source required')
        result = lookup(data, args.source, args.slice, args.reopen, args.revision)
    except (OSError, ValueError, TypeError, AttributeError, KeyError, OverflowError):
        result = {'decision': 'UNKNOWN', 'decision_scope': 'source-review',
                  'error': 'unusable index or unresolved input'}
    print(json.dumps(result, ensure_ascii=False))
    return 3 if result['decision'] == 'UNKNOWN' else 0


if __name__ == '__main__':
    raise SystemExit(main())
