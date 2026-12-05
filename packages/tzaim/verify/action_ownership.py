#!/usr/bin/env python3
"""Check unique visible command/target ownership in supplied composed frames."""
import argparse
import json
import sys
from pathlib import Path


EXTERNAL = ('shortcut', 'api', 'assistive_activation', 'os_chrome')
FIXED_ROLES = {
    'app.settings.open': ('settings_button', 'icon_button'),
    'app.theme.toggle': ('theme_toggle', 'switch'),
}


def identity(value):
    if not isinstance(value, str) or not value.strip() or value != value.strip():
        raise ValueError('invalid identity')
    return value


def fixed_chrome(row):
    """Check declared, actually observed role/face; do not infer paint from source."""
    command = row["command"]
    if command not in FIXED_ROLES:
        return None
    keys = {"component", "icons", "visible_text", "kind", "accessible_name"}
    if command == "app.theme.toggle":
        keys |= {"theme", "icon_inside", "thumb_inside", "thumb_side", "settled"}
    if not keys.issubset(row):
        return "UNKNOWN"
    lists = {"visible_text", "icons"}
    flags = keys & {"icon_inside", "thumb_inside", "settled"}
    if (not all(isinstance(row[k], list) and all(isinstance(s, str) for s in row[k]) for k in lists)
            or not all(isinstance(row[k], str) for k in keys - lists - flags)
            or not all(type(row[k]) is bool for k in flags)):
        return "UNKNOWN"
    component, kind = FIXED_ROLES[command]
    if row["component"] != component or row["kind"] != kind:
        return "FAIL"
    if command == "app.settings.open":
        expected = row["icons"] == ["settings"] and row["visible_text"] == []
    elif command == "app.theme.toggle":
        theme = row["theme"]
        if theme not in ("light", "dark"):
            return "UNKNOWN"
        icon, side = ("sun", "left") if theme == "light" else ("moon", "right")
        position = row["thumb_side"]
        if position not in ("left", "middle", "right"):
            return "UNKNOWN"
        expected = (row["icons"] == [icon] and (not row["settled"] or position == side)
                    and row["icon_inside"] and row["thumb_inside"] and row["visible_text"] == [])
    else:
        return "UNKNOWN"
    return "PASS" if expected and row["accessible_name"].strip() else "FAIL"


def frame_result(frame):
    if type(frame['complete']) is not bool or not isinstance(frame['actions'], list):
        raise ValueError('invalid coverage declaration')
    seen, sites, duplicates, chrome = {}, set(), [], []
    for row in frame['actions']:
        site = identity(row['site'])
        if site in sites:
            raise ValueError('ambiguous repeated site')
        sites.add(site)
        channel = row['channel']
        if channel in EXTERNAL:
            continue
        if channel != 'ui' or type(row['visible']) is not bool or type(row['enabled']) is not bool:
            raise ValueError('invalid UI observation')
        key = identity(row['command']), identity(row['target'])
        if not row['visible']:
            continue
        verdict = fixed_chrome(row)
        if verdict is not None:
            chrome.append({'site': site, 'command': key[0], 'verdict': verdict})
        if key in seen:
            duplicates.append({'command': key[0], 'target': key[1],
                               'first': seen[key], 'second': site})
        else:
            seen[key] = site
    required = frame.get('required_fixed_chrome', [])
    if not isinstance(required, list):
        raise ValueError('invalid required chrome list')
    required_keys = set()
    for item in required:
        key = identity(item['command']), identity(item['target'])
        if key[0] not in FIXED_ROLES or key in required_keys:
            raise ValueError('invalid required chrome identity')
        required_keys.add(key)
    missing = [{'command': c, 'target': t} for c, t in sorted(required_keys - seen.keys())]
    states = {item['verdict'] for item in chrome}
    verdict = ('FAIL' if duplicates or 'FAIL' in states or (frame['complete'] and missing) else
               'PASS' if frame['complete'] and 'UNKNOWN' not in states else 'UNKNOWN')
    return {'verdict': verdict, 'duplicates': duplicates, 'fixed_chrome': chrome,
            'missing_fixed_chrome': missing}


def evaluate(document):
    frames = document['frames']
    if document['schema'] != 'adf/tzaim-action-observation@1' or not isinstance(frames, list) or not frames:
        raise ValueError('nonempty composed frames required')
    ids = [identity(frame['id']) for frame in frames]
    if len(ids) != len(set(ids)):
        raise ValueError('duplicate frame identity')
    results = []
    for name, frame in zip(ids, frames):
        try:
            result = frame_result(frame)
        except (KeyError, ValueError, TypeError):
            result = {'verdict': 'UNKNOWN', 'duplicates': []}
        results.append({'id': name, **result})
    states = {row['verdict'] for row in results}
    verdict = 'FAIL' if 'FAIL' in states else 'UNKNOWN' if 'UNKNOWN' in states else 'PASS'
    return {'verdict': verdict, 'frames': results,
            'scope': 'supplied visible actions and T05a face observations only; instrumentation completeness is caller-owned'}


def scope_frames(scope):
    if scope['schema'] != 'adf/tzaim-fixed-ui-scope@1':
        raise ValueError('invalid fixed UI scope')
    identity(scope['subject'])
    identity(scope['revision'])
    roles = scope['roles']
    if not isinstance(roles, dict) or set(roles) != set(FIXED_ROLES):
        raise ValueError('every registered fixed role must be classified')
    for item in roles.values():
        if type(item['applicable']) is not bool:
            raise ValueError('invalid applicability')
        identity(item['basis'])
    frames = scope['frames']
    if not isinstance(frames, list) or not frames:
        raise ValueError('nonempty independent frame scope required')
    expected, covered, theme_modes = {}, set(), {}
    for frame in frames:
        name = identity(frame['id'])
        if name in expected or not isinstance(frame['required'], list):
            raise ValueError('invalid expected frame')
        keys = {}
        for item in frame['required']:
            key = identity(item['command']), identity(item['target'])
            command, target = key
            if command not in FIXED_ROLES or key in keys or not roles[command]['applicable']:
                raise ValueError('invalid required fixed role')
            if command == 'app.theme.toggle':
                mode = item['theme']
                if mode not in ('light', 'dark'):
                    raise ValueError('invalid expected theme')
                theme_modes.setdefault(target, set()).add(mode)
            elif 'theme' in item:
                raise ValueError('unexpected theme condition')
            keys[key] = item
            covered.add(command)
        expected[name] = keys
    if covered != {role for role, item in roles.items() if item['applicable']}:
        raise ValueError('applicable role omitted from expected frames')
    if any(modes != {'light', 'dark'} for modes in theme_modes.values()):
        raise ValueError('both settled theme modes required per target')
    return expected


def evaluate_batch(document, scope):
    """Check every independently required fixed role using the existing frame checker."""
    try:
        expected = scope_frames(scope)
        if (document['subject'], document['revision']) != (scope['subject'], scope['revision']):
            raise ValueError('observation identity does not match scope')
        observed = {}
        for frame in document['frames']:
            name = identity(frame['id'])
            if name in observed:
                raise ValueError('duplicate observed frame')
            observed[name] = frame
        if document['schema'] != 'adf/tzaim-action-observation@1':
            raise ValueError('invalid observation schema')
    except (KeyError, ValueError, TypeError, AttributeError):
        return {'verdict': 'UNKNOWN', 'error': 'invalid or incomplete independent scope/evidence'}
    results = []
    for name, required in expected.items():
        if name not in observed:
            results.append({'id': name, 'verdict': 'UNKNOWN', 'error': 'expected frame unobserved'})
            continue
        frame = observed[name]
        try:
            checked = frame_result(dict(frame, required_fixed_chrome=list(required.values())))
            violations, gaps = [], []
            for row in frame['actions']:
                if row['channel'] != 'ui' or not row['visible'] or row['command'] not in FIXED_ROLES:
                    continue
                key = row['command'], row['target']
                if key not in required:
                    violations.append({'site': row['site'], 'error': 'fixed role outside expected frame scope'})
                elif key[0] == 'app.theme.toggle':
                    if type(row.get('settled')) is not bool or row.get('theme') not in ('light', 'dark'):
                        gaps.append({'site': row['site'], 'error': 'settled theme evidence missing'})
                    elif row['theme'] != required[key]['theme']:
                        violations.append({'site': row['site'], 'error': 'wrong applied theme'})
                    elif not row['settled']:
                        gaps.append({'site': row['site'], 'error': 'required settled state unobserved'})
            if violations:
                checked['verdict'] = 'FAIL'
            elif gaps and checked['verdict'] == 'PASS':
                checked['verdict'] = 'UNKNOWN'
            checked['scope_violations'] = violations
            checked['scope_gaps'] = gaps
            results.append({'id': name, **checked})
        except (KeyError, ValueError, TypeError, AttributeError):
            results.append({'id': name, 'verdict': 'UNKNOWN', 'error': 'malformed frame'})
    for name in sorted(observed.keys() - expected.keys()):
        try:
            checked = frame_result(dict(observed[name], required_fixed_chrome=[]))
            contradiction = any(row['channel'] == 'ui' and row['visible']
                                and row['command'] in FIXED_ROLES
                                and not scope['roles'][row['command']]['applicable']
                                for row in observed[name]['actions'])
            verdict = 'FAIL' if contradiction or checked['verdict'] == 'FAIL' else 'UNKNOWN'
        except (KeyError, ValueError, TypeError, AttributeError):
            verdict = 'UNKNOWN'
        results.append({'id': name, 'verdict': verdict, 'error': 'unplanned observed frame'})
    states = {item['verdict'] for item in results}
    verdict = 'FAIL' if 'FAIL' in states else 'UNKNOWN' if 'UNKNOWN' in states else 'PASS'
    return {'verdict': verdict, 'mode': 'mandatory-fixed-ui-batch',
            'subject': scope['subject'], 'revision': scope['revision'],
            'registered_roles': sorted(FIXED_ROLES), 'frames': results,
            'scope': 'finite independent scope and supplied observations; actual capture/coverage provenance is caller-owned'}


def mission_with_fixed_ui(record, document, scope, *, approved_scope_sha256, owner_source):
    """Connect the actual portable batch result to its inherited condition.
    The authorized host binds the independent scope digest, subject, actual
    capture and current revision to the parent. No capture or authority grant.
    T17 PASS does not establish all other UI conditions.
    """
    from evidence_json import contract_hash, hex_identity, nonempty_text, load
    from mission_gate import CONTRACT, evaluate as evaluate_mission

    contract = load(CONTRACT)
    original = evaluate_mission(record, contract)
    gate = 'inherited.ui.fixed-affordance'
    if (not hex_identity(approved_scope_sha256)
            or not nonempty_text(owner_source)
            or not any(r['when'] == 'ui_change' and r['condition'] == gate
                       for r in contract['rules'])):
        raise ValueError('unbound fixed UI mission')
    if (not isinstance(scope, dict) or scope.get('revision') != original['revision']
            or contract_hash(scope) != approved_scope_sha256):
        owner = {'verdict': 'UNKNOWN', 'error': 'fixed UI scope identity mismatch'}
    else:
        owner = evaluate_batch(document, scope)
    facts = dict(record['facts'], ui_change='yes')
    evidence = [e for e in record['evidence']
                if e['gate'] != gate or e['verdict'] != 'PASS']
    evidence.append(dict(gate=gate, revision=record['revision'], scope=record['scope'],
                         verdict=owner['verdict'], source=owner_source))
    return {'fixed_ui': owner,
            'mission': evaluate_mission(record | {'facts':facts, 'evidence':evidence}, contract),
            'boundary': 'existing fixed-role batch only; other UI acceptance remains required'}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('observations', type=Path)
    parser.add_argument('--scope', type=Path, help='Independent scope for mandatory portable fixed UI batch')
    args = parser.parse_args()
    sys.path.insert(0, str(Path(__file__).resolve().parents[3] / 'tools/verify'))
    from evidence_json import load

    try:
        document = load(args.observations)
        result = evaluate_batch(document, load(args.scope)) if args.scope else evaluate(document)
    except (OSError, ValueError, KeyError, TypeError):
        result = {'verdict': 'UNKNOWN', 'error': 'invalid action observations'}
    print(json.dumps(result, ensure_ascii=True))
    return {'PASS': 0, 'FAIL': 2, 'UNKNOWN': 3}[result['verdict']]


if __name__ == '__main__':
    raise SystemExit(main())
