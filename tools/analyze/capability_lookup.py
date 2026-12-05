#!/usr/bin/env python3
"""Query the canonical capability Quark; no semantic planner or execution."""
import argparse
from collections.abc import Mapping
import json
from pathlib import Path, PurePosixPath
import re
import sys

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools' / 'verify'))
from evidence_json import load, nonempty_text

ROLES = ('Explore', 'Analyze', 'Transform', 'Verify', 'Preset')
SECTIONS = (
    ('水 Water — Explore', 'Explore'), ('金 Metal — Analyze', 'Analyze'),
    ('火 Fire — Transform', 'Transform'), ('土 Earth — Verify', 'Verify'),
    ('Combined roles', None), ('木 Wood — Branch Presets', 'Preset'),
)
PREAMBLE = "# Capability index (experimental)\n\nGenerated view of [capabilities.json](capabilities.json) — canonical capability registration Quark.\n\n`python3 tools/analyze/capability_lookup.py --id preset.context-handoff` · `--role Analyze` · `--intent distill` · `--query evidence`\n\nExact ID → owner entry. Unknown ID → scoped discovery. Roles describe effects, not stages. A returned route is a candidate, not permission, proven applicability or admission.\n\n"
FOOTER = "\nAll entries remain candidates. Proof, implementation, authority and semantic applicability stay at their owners.\n"


def local_target(root, value):
    if not nonempty_text(value):
        raise ValueError('entry target required')
    path, _, _ = value.partition('#')
    relative = PurePosixPath(path)
    if (not path or relative.is_absolute() or '..' in relative.parts
            or ':' in path or '\\' in path or '\0' in path):
        raise ValueError('repository-relative target required')
    actual = (root / path).resolve()
    if not actual.is_relative_to(root.resolve()) or not actual.is_file():
        raise ValueError('unresolved local target')
    return actual


def safe_cell(value):
    return (nonempty_text(value) and value == value.strip()
            and not any(c in value for c in ('|', '\n', '\r')))


def catalog_record(root):
    data = load(Path(root) / 'capabilities.json')
    if not isinstance(data, dict):
        raise ValueError('unsupported capability Quark')
    schema = data.get('schema')
    if schema == 'adf/capabilities@1':
        if not {'schema', 'entries'} <= set(data) or not set(data) <= {'schema', 'entries', 'kernel_entries'}:
            raise ValueError('invalid legacy capability Quark')
    elif schema == 'adf/capabilities@2':
        if set(data) != {'schema', 'domains', 'locator', 'kernel_entries'}:
            raise ValueError('invalid capability manifest')
    else:
        raise ValueError('unsupported capability Quark')
    refs = data.get('kernel_entries', [])
    if (not isinstance(refs, list) or not all(nonempty_text(x) for x in refs)
            or len(set(refs)) != len(refs)):
        raise ValueError('invalid kernel entry identities')
    for ref in refs:
        local_target(Path(root), ref)
    return data


def read_kernel_entries(root=ROOT):
    """Authoritative exact kernel entries, independent of rendered prose."""
    return tuple(catalog_record(root).get('kernel_entries', []))


def validate_rows(root, entries):
    """Validate only the supplied owner rows; full audit is a separate operation."""
    if not isinstance(entries, list) or not entries:
        raise ValueError('empty capability catalog')
    by_id, intents = {}, set()
    for row in entries:
        if (not isinstance(row, dict) or not {'id', 'roles', 'effect', 'entry'} <= set(row)
                or not set(row) <= {'id', 'roles', 'effect', 'entry', 'implementation', 'intent', 'quarks', 'adapters', 'route', 'domain'}):
            raise ValueError('invalid capability row')
        key = row['id']
        if not isinstance(key, str) or not re.fullmatch(r'[a-z][a-z0-9.-]+', key) or key in by_id:
            raise ValueError('invalid or repeated capability identity')
        if 'domain' in row and (not isinstance(row['domain'], str)
                or not re.fullmatch(r'[a-z][a-z0-9-]*', row['domain'])):
            raise ValueError('invalid navigation domain')
        roles = row['roles']
        if (not isinstance(roles, list) or not roles or any(r not in ROLES for r in roles)
                or len(roles) != len(set(roles)) or ('Preset' in roles and len(roles) != 1)):
            raise ValueError('invalid effect roles')
        if not safe_cell(row['effect']):
            raise ValueError('invalid effect description')
        for field in ('entry', 'implementation'):
            if field not in row:
                continue
            link = row[field]
            if (not isinstance(link, dict) or set(link) != {'label', 'target'}
                    or not safe_cell(link['label']) or not safe_cell(link['target'])):
                raise ValueError('invalid owner link')
            local_target(root, link['target'])
        if 'intent' in row:
            intent = row['intent']
            if (roles != ['Preset'] or not isinstance(intent, str)
                    or not re.fullmatch(r'[a-z][a-z-]+', intent) or intent in intents):
                raise ValueError('invalid or ambiguous lifecycle intent')
            intents.add(intent)
        refs = row.get('quarks', [])
        if not isinstance(refs, list) or not all(nonempty_text(x) for x in refs) or len(refs) != len(set(refs)):
            raise ValueError('invalid Quark references')
        for ref in refs:
            local_target(root, ref)
        if 'route' in row:
            route = row['route']
            if roles != ['Preset'] or not (
                    isinstance(route, dict) and set(route) == {'when', 'select'}
                    or isinstance(route, str) and route in refs and route.endswith('.json')):
                raise ValueError('unregistered conditional route')
        adapters = row.get('adapters', [])
        if not isinstance(adapters, list):
            raise ValueError('invalid adapter population')
        seen_adapters, seen_effects = set(), set()
        for adapter in adapters:
            if (not isinstance(adapter, dict)
                    or not isinstance(adapter.get('language'), str)
                    or not re.fullmatch(r'[a-z][a-z0-9+.-]*', adapter['language'])
                    or adapter.get('mode') not in ('callable', 'cli')
                    or not {'language', 'mode', 'path', 'symbol'} <= set(adapter)
                    or not set(adapter) <= {'language', 'mode', 'path', 'symbol', 'argv', 'scope', 'effect_id'}
                    or not safe_cell(adapter['symbol'])):
                raise ValueError('invalid adapter binding')
            if ('scope' in adapter and not safe_cell(adapter['scope'])) or (
                    roles == ['Preset'] and not nonempty_text(adapter.get('scope'))):
                raise ValueError('preset adapter requires its exact effect slice')
            if 'effect_id' in adapter:
                effect_id = adapter['effect_id']
                if (not isinstance(effect_id, str)
                        or not re.fullmatch(re.escape(key) + r':[a-z][a-z0-9.-]*', effect_id)
                        or effect_id in seen_effects or not nonempty_text(adapter.get('scope'))):
                    raise ValueError('invalid or duplicate scoped effect identity')
                seen_effects.add(effect_id)
            local_target(root, adapter['path'])
            if '#' in adapter['path']:
                raise ValueError('adapter source path must identify a file')
            identity = (adapter['language'], adapter['mode'], adapter['path'], adapter['symbol'])
            if identity in seen_adapters:
                raise ValueError('duplicate adapter binding')
            seen_adapters.add(identity)
            if adapter['mode'] == 'cli':
                argv = adapter.get('argv')
                if (not isinstance(argv, list) or not argv
                        or not all(nonempty_text(arg) and '\\0' not in arg for arg in argv)):
                    raise ValueError('invalid CLI prefix')
            elif 'argv' in adapter:
                raise ValueError('callable adapter has CLI arguments')
        by_id[key] = row
    return by_id


class DomainCatalog(Mapping):
    """Scoped canonical rows with a derived machine-only identity locator."""

    def __init__(self, root, manifest):
        self.root = Path(root)
        self.manifest = manifest
        self.domains = manifest['domains']
        if not isinstance(self.domains, dict) or not self.domains:
            raise ValueError('invalid capability domains')
        if manifest['locator'] != 'capabilities/locator.json':
            raise ValueError('invalid locator path')
        for domain, record in self.domains.items():
            if (not re.fullmatch(r'[a-z][a-z0-9-]*', domain)
                    or not isinstance(record, dict)
                    or set(record) != {'path', 'roles', 'count'}
                    or record['path'] != 'capabilities/' + domain + '.json'
                    or type(record['count']) is not int or record['count'] <= 0
                    or not isinstance(record['roles'], dict) or not record['roles']
                    or not set(record['roles']) <= set(ROLES)
                    or any(type(n) is not int or not 0 < n <= record['count']
                           for n in record['roles'].values())):
                raise ValueError('invalid capability domain summary')
        self._locator = None
        self._intents = None
        self._shards = {}

    def _load_locator(self):
        if self._locator is None:
            data = load(local_target(self.root, self.manifest['locator']))
            if (not isinstance(data, dict) or set(data) != {'schema', 'entries', 'intents'}
                    or data['schema'] != 'adf/capability-locator@1'
                    or not isinstance(data['entries'], list)
                    or not isinstance(data['intents'], dict)):
                raise ValueError('invalid capability locator')
            index = {}
            for row in data['entries']:
                if (not isinstance(row, list) or len(row) != 2
                        or not isinstance(row[0], str)
                        or not re.fullmatch(r'[a-z][a-z0-9.-]+', row[0])
                        or not isinstance(row[1], str) or row[1] not in self.domains
                        or row[0] in index):
                    raise ValueError('invalid locator identity')
                index[row[0]] = row[1]
            if any(sum(d == domain for d in index.values()) != record['count']
                   for domain, record in self.domains.items()):
                raise ValueError('locator population mismatch')
            intents = data['intents']
            if (any(not re.fullmatch(r'[a-z][a-z-]+', intent)
                    or not isinstance(key, str) or key not in index
                    for intent, key in intents.items())
                    or len(set(intents.values())) != len(intents)):
                raise ValueError('invalid locator intents')
            self._locator, self._intents = index, intents
        return self._locator

    def domain_rows(self, domain):
        if domain not in self.domains:
            return {}
        if domain not in self._shards:
            record = self.domains[domain]
            data = load(local_target(self.root, record['path']))
            if (not isinstance(data, dict) or set(data) != {'schema', 'domain', 'entries'}
                    or data['schema'] != 'adf/capability-domain@1' or data['domain'] != domain):
                raise ValueError('invalid capability shard')
            rows = validate_rows(self.root, data['entries'])
            roles = {role: sum(role in row['roles'] for row in rows.values()) for role in ROLES}
            if (len(rows) != record['count'] or any(row.get('domain') != domain for row in rows.values())
                    or {r: n for r, n in roles.items() if n} != record['roles']):
                raise ValueError('capability domain summary drift')
            self._shards[domain] = rows
        rows = self._shards[domain]
        if self._locator is not None:
            expected = [key for key, owner in self._locator.items() if owner == domain]
            if list(rows) != expected or {row['intent']: key for key, row in rows.items() if 'intent' in row} != {
                    intent: key for intent, key in self._intents.items() if self._locator[key] == domain}:
                raise ValueError('capability locator drift')
        return rows

    def __iter__(self):
        return iter(self._load_locator())

    def __len__(self):
        return sum(record['count'] for record in self.domains.values())

    def __contains__(self, key):
        return key in self._load_locator()

    def __getitem__(self, key):
        domain = self._load_locator()[key]
        return self.domain_rows(domain)[key]

    def intent_rows(self, intent):
        self._load_locator()
        key = self._intents.get(intent)
        return [self[key]] if key is not None else []

    def browse(self, domain=None, role=None):
        if domain is None:
            return {'level': 'domain', 'choices': [
                {'domain': name, 'count': record['count'] if role is None else record['roles'][role]}
                for name, record in sorted(self.domains.items())
                if role is None or role in record['roles']]}
        record = self.domains.get(domain, {'roles': {}})
        if role is None:
            return {'level': 'role', 'domain': domain, 'choices': [
                {'role': name, 'count': record['roles'][name]}
                for name in ROLES if name in record['roles']]}
        return {'level': 'effect', 'domain': domain, 'role': role, 'choices': [
            {'id': row['id'], 'effect': row['effect']}
            for row in self.domain_rows(domain).values() if role in row['roles']]}

    def audit(self):
        """Full compatibility projection and cross-shard identity/intent audit."""
        index = self._load_locator()
        for domain in self.domains:
            self.domain_rows(domain)
        return {key: self._shards[domain][key] for key, domain in index.items()}


def open_catalog(root=ROOT):
    """Return a scoped mapping; legacy flat fixtures remain readable."""
    root = Path(root)
    data = catalog_record(root)
    return (DomainCatalog(root, data) if data['schema'] == 'adf/capabilities@2'
            else validate_rows(root, data['entries'])), tuple(data.get('kernel_entries', []))


def read_catalog_snapshot(root=ROOT):
    """Explicit full audit for compatibility consumers, not model context."""
    catalog, refs = open_catalog(root)
    return (catalog.audit() if isinstance(catalog, DomainCatalog) else catalog), refs


def read_catalog(root=ROOT):
    return read_catalog_snapshot(root)[0]


def derive_navigation(root=ROOT):
    """Rebuild derived summaries/locator from the domain-owned rows, never at entry."""
    root = Path(root)
    old = catalog_record(root)
    if old['schema'] != 'adf/capabilities@2':
        raise ValueError('domain manifest required')
    previous = load(local_target(root, old['locator']))
    if previous.get('schema') != 'adf/capability-locator@1':
        raise ValueError('invalid prior locator')
    domains, remaining, seen, intents = {}, {}, set(), {}
    for path in sorted((root / 'capabilities').glob('*.json')):
        if path.name == 'locator.json':
            continue
        domain = path.stem
        data = load(local_target(root, 'capabilities/' + path.name))
        if (not re.fullmatch(r'[a-z][a-z0-9-]*', domain)
                or not isinstance(data, dict) or set(data) != {'schema', 'domain', 'entries'}
                or data['schema'] != 'adf/capability-domain@1' or data['domain'] != domain):
            raise ValueError('invalid capability shard')
        rows = validate_rows(root, data['entries'])
        if seen.intersection(rows) or any(row.get('domain') != domain for row in rows.values()):
            raise ValueError('duplicate or misplaced capability')
        seen.update(rows)
        roles = {role: sum(role in row['roles'] for row in rows.values()) for role in ROLES}
        domains[domain] = {'path': 'capabilities/' + path.name,
                           'roles': {role: n for role, n in roles.items() if n},
                           'count': len(rows)}
        remaining[domain] = iter(rows)
        for key, row in rows.items():
            if 'intent' in row:
                if row['intent'] in intents:
                    raise ValueError('duplicate lifecycle intent')
                intents[row['intent']] = key
    if not domains:
        raise ValueError('empty domain catalog')
    entries = []
    for key, domain in previous['entries']:
        if domain in remaining:
            current = next(remaining[domain], None)
            if current is not None:
                entries.append([current, domain])
    for domain, keys in remaining.items():
        entries.extend([key, domain] for key in keys)
    manifest = {'schema': old['schema'], 'domains': domains,
                'locator': old['locator'], 'kernel_entries': old['kernel_entries']}
    locator = {'schema': previous['schema'], 'entries': entries, 'intents': intents}
    return manifest, locator


def refresh_navigation(root=ROOT):
    root = Path(root)
    manifest, locator = derive_navigation(root)
    for relative, data, indent in (('capabilities.json', manifest, 2),
                                   (manifest['locator'], locator, None)):
        path = local_target(root, relative)
        if load(path) != data:
            path.write_text(json.dumps(data, ensure_ascii=False, indent=indent,
                                      separators=(',', ':') if indent is None else None)
                            + '\n', encoding='utf-8')
    return len(locator['entries'])


def resolve_effect(catalog, effect):
    """Resolve a registered capability or its explicitly named adapter slice."""
    if not isinstance(effect, str):
        return None
    if effect in catalog:
        return catalog[effect], None
    owner, sep, _ = effect.partition(':')
    if not sep or owner not in catalog:
        return None
    entry = catalog[owner]
    for adapter in entry.get('adapters', []):
        if adapter.get('effect_id') == effect:
            return entry, adapter
    return None


def lookup(catalog, *, identity=None, role=None, intent=None, query=None):
    """Filter by explicit effect/role/intent facts, never infer permission."""
    if identity is not None:
        return [catalog[identity]] if identity in catalog else []
    if intent is not None:
        if isinstance(catalog, DomainCatalog):
            return catalog.intent_rows(intent)
        return [row for row in catalog.values() if row.get('intent') == intent]
    words = query.casefold().split() if query else []
    return [row for row in catalog.values()
            if (role is None or role in row['roles'])
            and all(word in (row['id'] + ' ' + row['effect']).casefold() for word in words)]


def browse(catalog, *, domain=None, role=None):
    """Project choices from the same canonical rows, not a separate taxonomy."""
    if isinstance(catalog, DomainCatalog):
        return catalog.browse(domain, role)
    rows = list(catalog.values())
    if any('domain' not in row for row in rows):
        raise ValueError('unclassified navigation entry')
    rows = [row for row in rows if (domain is None or row['domain'] == domain)
            and (role is None or role in row['roles'])]
    if domain is None:
        names = sorted({row['domain'] for row in rows})
        return {'level': 'domain', 'choices': [
            {'domain': name, 'count': sum(row['domain'] == name for row in rows)}
            for name in names]}
    if role is None:
        return {'level': 'role', 'domain': domain, 'choices': [
            {'role': name, 'count': sum(name in row['roles'] for row in rows)}
            for name in ROLES if any(name in row['roles'] for row in rows)]}
    return {'level': 'effect', 'domain': domain, 'role': role, 'choices': [
        {'id': row['id'], 'effect': row['effect']} for row in rows]}


def route_contract(owner, root=ROOT, *, catalog=None):
    root = Path(root)
    if catalog is None:
        catalog, _ = open_catalog(root)
    entry = catalog.get(owner)
    if not entry or entry['roles'] != ['Preset']:
        raise ValueError('unregistered preset')
    route = entry.get('route')
    if isinstance(route, dict):
        rules = [route]
    elif isinstance(route, str) and route in entry.get('quarks', []):
        data = load(root / route)
        if data.get('schema') != 'adf/conditional-route@1' or data.get('owner') != owner:
            raise ValueError('invalid route owner')
        rules = data['rules']
    else:
        raise ValueError('unregistered route')
    if not isinstance(rules, list) or not rules:
        raise ValueError('missing rules')
    names = set()
    for rule in rules:
        if (not isinstance(rule, dict) or set(rule) != {'when', 'select'}
                or not nonempty_text(rule['when']) or rule['when'] in names
                or not isinstance(rule['select'], list) or not rule['select']
                or any(key not in catalog for key in rule['select'])):
            raise ValueError('invalid rule')
        names.add(rule['when'])
    return catalog, rules, names


def route_conditions(owner, root=ROOT, *, catalog=None):
    """Expose only the selected route's classification keys, not the full map."""
    _, rules, _ = route_contract(owner, root, catalog=catalog)
    return {'owner':owner, 'conditions':[r['when'] for r in rules],
            'select': {r['when']:r['select'] for r in rules},
            'boundary':'classify missing effects as yes/no/unknown; omitted is unknown; candidate effects only'}


def render_index():
    """Compact compatibility page, preserving established section anchors."""
    intro = "# Capability index (experimental)\n\n[Canonical registration Quark](capabilities.json). The manifest points to domain-owned shards. Use exact IDs or domain selection; the derived locator is machine-only. Full views are explicit audit operations. Edit the owning shard; after an authorized change run `python3 tools/analyze/capability_lookup.py --refresh-index` to regenerate navigation. Never edit the locator by hand.\n\n`python3 tools/analyze/capability_lookup.py --browse` → `--browse --domain <choice>` → `--browse --domain <choice> --role <choice>` → `--id <choice>`.\n\nExact ID → owner entry. Roles are effects, not stages. Selection is not authority, admission or behavior proof.\n\n"
    parts = []
    for heading, role in SECTIONS:
        command = ('`python3 tools/analyze/capability_lookup.py --role ' + role + '`'
                   if role else '`python3 tools/analyze/capability_lookup.py --markdown` — combined-role section.')
        parts.append('## ' + heading + '\n\n' + command + '\n')
    return intro + '\n'.join(parts) + FOOTER


def render(catalog):
    def link(value):
        return '[' + value['label'] + '](' + value['target'] + ')'
    parts = []
    for heading, role in SECTIONS:
        lines = ['## ' + heading, '', '| ID | Role | Use when | Entry |',
                 '| --- | --- | --- | --- |']
        for row in catalog.values():
            roles = row['roles']
            if not (len(roles) > 1 if role is None else roles == [role]):
                continue
            label = 'Branch Preset (木)' if roles == ['Preset'] else ' / '.join(roles)
            entry = link(row['entry'])
            if 'implementation' in row:
                entry += ' · ' + link(row['implementation'])
            lines.append('| ' + ' | '.join([row['id'], label, row['effect'], entry]) + ' |')
        parts.append('\n'.join(lines) + '\n')
    return PREAMBLE + '\n'.join(parts) + FOOTER


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    group = parser.add_mutually_exclusive_group()
    group.add_argument('--browse', action='store_true', help='choose domain, role and effect from bounded menus')
    group.add_argument('--kernel', action='store_true', help='list exact registered kernel entries')
    group.add_argument('--id')
    group.add_argument('--intent')
    group.add_argument('--markdown', action='store_true')
    group.add_argument('--check-view', action='store_true')
    group.add_argument('--refresh-index', action='store_true', help='rebuild derived domain navigation after authorized shard edits')
    parser.add_argument('--role', choices=ROLES)
    parser.add_argument('--query')
    parser.add_argument('--domain', help='domain selected from browse choices')
    route = parser.add_mutually_exclusive_group()
    route.add_argument('--conditions', action='store_true', help='show selected conditions and their effect IDs')
    route.add_argument('--facts', type=Path, help='select effects directly from classified yes/no/unknown facts')
    args = parser.parse_args()
    try:
        if args.refresh_index:
            if args.domain or args.role or args.query or args.conditions or args.facts is not None:
                raise ValueError('refresh-index is a standalone maintenance operation')
            print('ADF_CAPABILITY_INDEX_REFRESHED', refresh_navigation())
            return 0
        catalog, kernel_entries = open_catalog()
        if args.domain is not None and not args.browse:
            raise ValueError('domain requires browse')
        if args.browse:
            if args.query or args.conditions or args.facts is not None:
                raise ValueError('browse uses explicit choices, not query or route filters')
            result = browse(catalog, domain=args.domain, role=args.role)
            print(json.dumps(result, ensure_ascii=False))
            return 0 if result['choices'] else 3
        if (args.id or args.intent or args.markdown or args.check_view or args.kernel) and (args.role or args.query):
            raise ValueError('incompatible lookup filters')
        if (args.conditions or args.facts is not None) and not (args.id or args.intent):
            raise ValueError('conditional route requires exact ID or intent')
        if args.kernel:
            print(json.dumps({'entries': kernel_entries}, ensure_ascii=False))
            return 0
        if args.markdown:
            sys.stdout.write(render(catalog))
            return 0
        if args.check_view:
            if isinstance(catalog, DomainCatalog):
                catalog.audit()
            if (ROOT / 'CAPABILITIES.md').read_text(encoding='utf-8') != render_index():
                raise ValueError('compact capability index drift')
            print('ADF_CAPABILITY_VIEW_PASS', len(catalog))
            return 0
        if not (args.id or args.intent or args.role or args.query):
            raise ValueError('bounded lookup selector required')
        rows = lookup(catalog, identity=args.id, role=args.role, intent=args.intent, query=args.query)
        binding = resolve_effect(catalog, args.id) if args.id else None
        if binding is not None and binding[1] is not None:
            entry, adapter = binding
            rows = [entry | {'adapters': [adapter]}]
        result = {'status': 'FOUND' if rows else 'UNKNOWN', 'entries': rows}
        if (args.conditions or args.facts is not None) and rows:
            if len(rows) != 1 or not rows[0].get('route') or (binding and binding[1]):
                raise ValueError('select a conditional preset, not an adapter slice')
            owner = rows[0]['id']
            if args.facts is not None:
                from structural_path import routes
                result = {'owner':owner} | routes(owner, load(args.facts), catalog=catalog)
                print(json.dumps(result, ensure_ascii=False))
                return 3 if result['status'] == 'UNKNOWN' else 0
            result['route'] = route_conditions(owner, catalog=catalog)
        print(json.dumps(result, ensure_ascii=False))
        return 0 if rows else 3
    except (OSError, ValueError, TypeError, KeyError, AttributeError):
        print(json.dumps({'status': 'UNKNOWN', 'error': 'unusable capability lookup or view'}))
        return 3


if __name__ == '__main__':
    raise SystemExit(main())
