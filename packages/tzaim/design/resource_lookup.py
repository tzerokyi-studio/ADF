"""Read one optional Tzaim resource record or bounded discovery names.

No downloads, automatic selection, installation, mutation, or owner-token changes.
"""
import argparse
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent
FILES = {
    'palette': 'quarks/palette-references.json',
    'type-pairing': 'quarks/type-pairing-references.json',
    'font': 'quarks/font-references.json',
    'icon': 'quarks/icon-references.json',
    'icon-style': 'quarks/icon-style-references.json',
    'style': 'style-references.json',
    'landing': 'quarks/landing-references.json',
    'product': 'product-references.json',
}


def _unique_object(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError(f'duplicate JSON key: {key}')
        result[key] = value
    return result


def _source_pins(source):
    import re
    if not isinstance(source, dict):
        raise ValueError('missing catalog source')
    repository = source.get('repository')
    revision = source.get('revision')
    if (not isinstance(repository, str) or not re.fullmatch(r'[\w.-]+/[\w.-]+', repository)
            or not isinstance(revision, str) or not re.fullmatch(r'[0-9a-f]{40}', revision)):
        raise ValueError('invalid catalog source identity')
    forms = [key for key in ('path', 'paths', 'files') if key in source]
    if len(forms) != 1:
        raise ValueError('ambiguous catalog source paths')
    entries = ([source] if forms[0] == 'path' else source[forms[0]])
    if not isinstance(entries, list) or not entries:
        raise ValueError('missing catalog source paths')
    pins = {}
    for item in entries:
        if not isinstance(item, dict):
            raise ValueError('invalid catalog source path record')
        path, blob = item.get('path'), item.get('blob')
        if (not isinstance(path, str) or '\\' in path
                or any(part in ('', '.', '..') for part in path.split('/'))
                or not isinstance(blob, str) or not re.fullmatch(r'[0-9a-f]{40}', blob)
                or path in pins):
            raise ValueError('invalid or duplicate catalog source path/blob')
        pins[path] = blob
    if not any(isinstance(source.get(key), str) and source[key].strip()
               for key in ('license', 'notice')):
        raise ValueError('missing catalog source notice')
    return {'repository': repository, 'revision': revision, 'blobs': pins}


def _checked_records(records):
    if (not isinstance(records, dict) or not records
            or any(not isinstance(key, str) or not key.strip() or not isinstance(row, dict)
                   for key, row in records.items())):
        raise ValueError('invalid catalog record population')
    return records


def catalog_provenance(kind):
    """Return recorded source pins for existing source-anchor/provider checks."""
    records, meta = _load(kind)
    return dict(_source_pins(meta['source']), kind=kind, count=len(records),
                status='RECORDED_ONLY')


def _load(kind):
    if kind not in FILES:
        raise ValueError('unknown resource kind')
    data = json.loads((ROOT / FILES[kind]).read_text(encoding='utf-8'),
                      object_pairs_hook=_unique_object)
    if not isinstance(data, dict):
        raise ValueError('invalid catalog root')
    _source_pins(data.get('source'))
    if kind == 'style':
        return _checked_records(data['styles']), {'source': data['source'], 'authority': data['authority']}
    if kind == 'product':
        records = {}
        for facet in data['facets']:
            for row in facet['products']:
                if row['name'] in records:
                    raise ValueError('duplicate product identity')
                records[row['name']] = dict(row, facet={
                    key: facet[key] for key in ('id', 'owners', 'decision', 'observe')
                })
        return _checked_records(records), {'source': data['source'], 'authority': data['authority'],
                         'source_action_disposition': data['source_action_disposition']}
    return _checked_records(data['records']), {
        k: v for k, v in data.items()
        if k not in ('records', 'excluded', 'role_pairs')
    }


def review_catalog_refresh(kind, before, after, *, expected_count):
    """Validate projected provider metadata and return a read-only change review."""
    import math
    import re
    from datetime import date

    if kind not in ('font', 'icon') or type(expected_count) is not int or expected_count < 1:
        raise ValueError('invalid refresh scope or expected count')

    def nonempty(value):
        return isinstance(value, str) and bool(value.strip())

    def strings(value, allow_empty=False):
        return (isinstance(value, list) and (allow_empty or bool(value))
                and all(nonempty(item) for item in value)
                and len(set(value)) == len(value))

    def valid_date(value):
        if not isinstance(value, str) or not re.fullmatch(r'\d{4}-\d{2}-\d{2}', value):
            return False
        try:
            date.fromisoformat(value)
        except ValueError:
            return False
        return True

    def validate(data):
        if not isinstance(data, dict):
            raise ValueError('invalid projected catalog')
        pins = _source_pins(data.get('source'))
        rows = _checked_records(data.get('records'))
        provider = data.get('provider')
        if not isinstance(provider, dict):
            raise ValueError('missing provider identity')
        if kind == 'font':
            if (provider.get('repository') != 'https://github.com/google/fonts'
                    or provider.get('metadataFile') != 'METADATA.pb'
                    or not isinstance(provider.get('revision'), str)
                    or not re.fullmatch(r'[0-9a-f]{40}', provider['revision'])):
                raise ValueError('invalid font provider pin')
        else:
            if (provider.get('package') != '@phosphor-icons/core'
                    or provider.get('reactPackage') != '@phosphor-icons/react'
                    or provider.get('repository') != 'https://github.com/phosphor-icons/core'
                    or any(not isinstance(provider.get(field), str)
                           or not re.fullmatch(r'\d+\.\d+\.\d+', provider[field])
                           for field in ('version', 'reactVersion'))):
                raise ValueError('invalid icon provider pin')
        components = set()
        for key, row in rows.items():
            if kind == 'font':
                if (row.get('license') not in ('OFL', 'APACHE2', 'UFL')
                        or row.get('category') not in ('Sans Serif', 'Serif', 'Display', 'Handwriting', 'Monospace')
                        or not strings(row.get('styles'))
                        or not all(re.fullmatch(r'(?:1|[1-9]00|1000)i?', v) for v in row['styles'])
                        or not strings(row.get('subsets'), allow_empty=True)
                        or not strings(row.get('designers')) or not valid_date(row.get('verified_at'))):
                    raise ValueError(f'invalid font metadata: {key}')
            else:
                component = row.get('component')
                if (not re.fullmatch(r'[a-z0-9]+(?:-[a-z0-9]+)*', key)
                        or not isinstance(component, str) or not re.fullmatch(r'[A-Z][A-Za-z0-9]*', component)
                        or component in components or type(row.get('codepoint')) is not int
                        or not 0 <= row['codepoint'] <= 0x10ffff
                        or 0xd800 <= row['codepoint'] <= 0xdfff
                        or not strings(row.get('categories')) or not strings(row.get('tags'))
                        or any(type(row.get(field)) not in (int, float) or not math.isfinite(row[field])
                               or row[field] <= 0 for field in ('published_in', 'updated_in'))):
                    raise ValueError(f'invalid icon metadata: {key}')
                components.add(component)
                if 'curated' in row and (not isinstance(row['curated'], dict) or not row['curated']):
                    raise ValueError(f'invalid curated metadata: {key}')
        return pins, rows, provider

    old_pin, old, old_provider = validate(before)
    new_pin, new, new_provider = validate(after)
    if old_pin['repository'] != new_pin['repository'] or len(new) != expected_count:
        raise ValueError('source repository or expected population mismatch')
    added, removed = sorted(new.keys() - old.keys()), sorted(old.keys() - new.keys())
    changed = {key: sorted(field for field in old[key].keys() | new[key].keys()
                           if field not in old[key] or field not in new[key] or old[key][field] != new[key][field])
               for key in sorted(old.keys() & new.keys()) if old[key] != new[key]}
    protected = ('license', 'styles', 'subsets') if kind == 'font' else ('component', 'codepoint', 'curated')
    protected_changes = {key: [field for field in fields if field in protected]
                         for key, fields in changed.items() if any(field in protected for field in fields)}
    metadata_changed = sorted(field for field in before.keys() | after.keys()
                              if field != 'records' and (field not in before or field not in after
                                                         or before[field] != after[field]))
    return {'status': 'REVIEW_REQUIRED' if added or removed or changed or metadata_changed else 'UNCHANGED',
            'kind': kind, 'before_count': len(old), 'after_count': len(new),
            'added': added, 'removed': removed, 'changed_fields': changed,
            'protected_changes': protected_changes, 'metadata_changed': metadata_changed,
            'source_changed': old_pin != new_pin, 'provider_changed': old_provider != new_provider}


def lookup(kind, key):
    """Exact stable key; missing returns UNKNOWN, never a fallback."""
    if not isinstance(key, str) or not key:
        raise ValueError('nonempty exact key required')
    records, meta = _load(kind)
    if key not in records:
        return {'status': 'UNKNOWN', 'kind': kind, 'key': key}
    record = records[key]
    if kind == 'product':
        disposition = meta.pop('source_action_disposition')
        owner = set(disposition['existing_owner_condition'])
        optional = set(disposition['optional_or_restrict'])

        def classify(action):
            return {'action': action, 'disposition':
                    'existing_owner_if_applicable' if action in owner else
                    'optional_or_restrict' if action in optional else 'product_scope_only'}

        record = dict(record)
        if 'scope_candidates' in record:
            record['scope_candidates'] = [classify(x) for x in record['scope_candidates']]
        if 'conditions' in record:
            record['conditions'] = {
                k: [classify(x) for x in actions]
                for k, actions in record['conditions'].items()
            }
    return {'status': 'FOUND', 'kind': kind, 'key': key,
            'record': record, 'reference': meta}


def discover(kind, query, limit=20):
    """Bounded literal discovery; not semantic ranking or selection."""
    if not isinstance(query, str) or not query.strip():
        raise ValueError('nonempty query required')
    if type(limit) is not int or not 1 <= limit <= 50:
        raise ValueError('limit must be 1..50')
    records, _ = _load(kind)
    terms = query.casefold().split()
    fields = ('category', 'classifications', 'subsets', 'categories', 'tags',
              'heading', 'body', 'mood', 'fit', 'name', 'keywords', 'aliases',
              'curated', 'component')
    matches = []
    for key, row in records.items():
        if kind == 'style' and row.get('status') == 'deprecated':
            continue
        target = (key + ' ' + ' '.join(str(row.get(field, ''))
                                       for field in fields)).casefold()
        if all(term in target for term in terms):
            matches.append(key)
    matches.sort(key=lambda key: (key.casefold(), key))
    return {'kind': kind, 'count': len(matches), 'keys': matches[:limit],
            'truncated': len(matches) > limit}


def ranked_discover(kind, query, *, min_coverage, min_score=0, min_margin=0, limit=20,
                    suggestions=False, aliases=None, arabic_marks=False,
                    min_result_coverage=0):
    """Rank only the selected reference catalog; optionally suggest retry terms."""
    from tools.analyze.text_rank import rank, suggest_terms
    if type(suggestions) is not bool:
        raise ValueError('suggestions must be a boolean')
    records, _ = _load(kind)
    fields = ('category', 'classifications', 'subsets', 'categories', 'tags',
              'heading', 'body', 'mood', 'fit', 'name', 'keywords', 'aliases',
              'curated', 'component', 'suitable')
    documents = {
        key: key + ' ' + ' '.join(str(row.get(field, '')) for field in fields)
        for key, row in records.items()
        if kind != 'style' or row.get('status') != 'deprecated'
    }
    thresholds = dict(min_coverage=min_coverage, min_score=min_score, min_margin=min_margin,
                      aliases=aliases, arabic_marks=arabic_marks,
                      min_result_coverage=min_result_coverage)
    result = dict(rank(documents, query, limit=limit, **thresholds), kind=kind)
    if suggestions and result['status'] == 'UNKNOWN':
        result['suggestions'] = suggest_terms(documents, query, **thresholds)
    return result


def route_identity(query, kinds, *, suggestions=False, limit=6):
    """Resolve public identities across explicitly permitted catalogs, without choosing a design."""
    from difflib import SequenceMatcher
    import unicodedata

    def folded(value):
        return unicodedata.normalize('NFKC', value).casefold().strip()

    if (not isinstance(query, str) or not query.strip()
            or not isinstance(kinds, (list, tuple)) or not kinds
            or any(not isinstance(k, str) or k not in FILES for k in kinds)
            or len(set(kinds)) != len(kinds)
            or type(suggestions) is not bool or type(limit) is not int or not 1 <= limit <= 50):
        raise ValueError('invalid identity query, catalog scope or limit')
    needle = folded(query)
    exact = []
    nearby = []
    for kind in sorted(kinds):
        records, _ = _load(kind)
        for key, row in records.items():
            labels = [key]
            if kind in ('style', 'landing'):
                if isinstance(row.get('name'), str):
                    labels.append(row['name'])
                aliases = row.get('aliases', [])
                labels.extend(aliases.split('|') if isinstance(aliases, str) else aliases)
            names = {folded(label) for label in labels if isinstance(label, str) and label.strip()}
            item = {'kind': kind, 'key': key}
            deprecated = kind == 'style' and row.get('status') == 'deprecated'
            if deprecated:
                item['deprecated'] = True
                item['replacement'] = {'kind': row.get('replacement_domain'),
                                       'key': row.get('replacement_id')}
            if needle in names:
                exact.append(item)
            elif suggestions and not deprecated:
                score = max((SequenceMatcher(None, needle, name, autojunk=False).ratio()
                             for name in names), default=0)
                if score >= 0.72:
                    nearby.append((score, kind, key))
    exact.sort(key=lambda item: (item['kind'], item['key']))
    if exact:
        status = 'AMBIGUOUS' if len(exact) > 1 else (
            'DEPRECATED' if exact[0].get('deprecated') else 'FOUND')
        return {'status': status, 'matches': exact[:limit], 'count': len(exact),
                'truncated': len(exact) > limit}
    nearby.sort(key=lambda item: (-item[0], item[1], item[2]))
    return {'status': 'UNKNOWN', 'matches': [], 'count': 0,
            'suggestions': [{'kind': kind, 'key': key} for _, kind, key in nearby[:limit]],
            'truncated': len(nearby) > limit}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('kind', choices=FILES)
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument('--key')
    group.add_argument('--query')
    group.add_argument('--identity')
    group.add_argument('--provenance', action='store_true')
    parser.add_argument('--limit', type=int, default=20)
    parser.add_argument('--suggest-identities', action='store_true')
    args = parser.parse_args()
    if args.suggest_identities and args.identity is None:
        parser.error('--suggest-identities requires --identity')
    try:
        if args.provenance:
            out = catalog_provenance(args.kind)
        elif args.identity is not None:
            out = route_identity(args.identity, [args.kind], suggestions=args.suggest_identities,
                                 limit=args.limit)
        else:
            out = (lookup(args.kind, args.key) if args.key is not None
                   else discover(args.kind, args.query, args.limit))
    except (ValueError, OSError, KeyError) as exc:
        parser.exit(2, str(exc) + '\n')
    print(json.dumps(out, ensure_ascii=False))
    return 3 if out.get('status') in ('UNKNOWN', 'AMBIGUOUS', 'DEPRECATED') else 0


if __name__ == '__main__':
    raise SystemExit(main())
