#!/usr/bin/env python3
"""Check explicitly measured Tzaim layout observations, not screenshots or source."""
import argparse
from fractions import Fraction
import json
import math
import sys
from pathlib import Path

TOKENS = Path(__file__).parents[1] / 'design' / 'tokens.json'
EPS = 0.01


def number(value, minimum=None):
    if type(value) not in (int, float) or not math.isfinite(value):
        raise ValueError('expected finite number')
    if minimum is not None and value < minimum:
        raise ValueError('number outside valid range')
    return value


def rect(value):
    if not isinstance(value, list) or len(value) != 4:
        raise ValueError('expected [x,y,width,height]')
    x, y, w, h = map(number, value)
    if w <= 0 or h <= 0:
        raise ValueError('rectangle must have positive size')
    return x, y, w, h


def close(a, b):
    return abs(a - b) <= EPS


def progress_rail_masked(case):
    x, y, w, h = rect(case['track'])
    fraction = number(case['fraction'], 0)
    if w < h or fraction > 1:
        raise ValueError('expected horizontal rail and normalized fraction')
    mask = case['mask']
    if mask['kind'] != 'capsule':
        raise ValueError('unsupported mask kind')
    mask_bounds = rect(mask['rect'])
    mask_radius = number(mask['radius'], 0)
    track = (x, y, w, h)
    width = w * fraction
    if not math.isfinite(x + w) or not math.isfinite(y + h):
        raise ValueError('unrepresentable track')
    if fraction > 0 and (width <= 0 or x + width <= x):
        raise ValueError('unrepresentable positive progress')
    painted = case['painted']
    if not isinstance(painted, list):
        raise ValueError('expected complete ordered paint observations')
    observed = []
    for shape in painted:
        role, clip = shape['role'], shape['clip']
        if role not in ('track', 'fill') or clip not in (None, 'track'):
            raise ValueError('unknown paint role or clip')
        observed.append((role, rect(shape['rect']), number(shape['radius'], 0), clip))
    expected = [] if fraction == 1 else [('track', track, h / 2, None)]
    if fraction > 0:
        bounds = (x + min(0, width - h), y, max(h, width), h)
        expected.append(('fill', bounds, h / 2, 'track'))

    def same_rect(actual, target):
        wt = min(EPS, target[2] * 0.01)
        ht = min(EPS, target[3] * 0.01)
        return all(abs(a - b) <= tol for a, b, tol in
                   zip(actual, target, (wt, ht, wt, ht)))

    def matches(actual, target):
        role, bounds, radius, clip = actual
        wanted_role, wanted_bounds, wanted_radius, wanted_clip = target
        if (role != wanted_role or clip != wanted_clip
                or not same_rect(bounds, wanted_bounds)
                or abs(radius - wanted_radius) > min(EPS, wanted_radius * 0.01)):
            return False
        if role == 'fill':
            leading = bounds[0] + bounds[2] - x
            return abs(leading - width) <= min(EPS, width * 0.01)
        return True

    mask_ok = same_rect(mask_bounds, track) and abs(mask_radius - h / 2) <= min(EPS, h * 0.005)
    passed = mask_ok and len(observed) == len(expected) and all(
        matches(a, b) for a, b in zip(observed, expected))
    return passed, {'expected': expected, 'observed': observed, 'mask_matches': mask_ok}


def workspace_partition(case):
    if type(case['complete']) is not bool:
        raise ValueError('invalid completeness declaration')
    root = case['root']
    if root['role'] != 'region' or not root['children']:
        raise ValueError('expected structural root partition')
    seen, defects, pending = set(), [], [root]
    groups = 0

    def bounds(node):
        x, y, w, h = (Fraction(str(v)) for v in rect(node['rect']))
        return x, y, x + w, y + h

    def area(b):
        return (b[2] - b[0]) * (b[3] - b[1])

    def overlaps(a, b):
        return min(a[2], b[2]) > max(a[0], b[0]) and min(a[3], b[3]) > max(a[1], b[1])

    while pending:
        node = pending.pop()
        name, role, children = node['id'], node['role'], node['children']
        if not isinstance(name, str) or not name.strip() or name in seen:
            raise ValueError('invalid or repeated region identity')
        seen.add(name)
        if len(seen) + len(pending) > 512:
            raise ValueError('unsupported tree size')
        if (role not in ('region', 'splitter') or not isinstance(children, list)
                or len(children) > 128 or (role == 'splitter' and children)):
            raise ValueError('invalid structural region or partition size')
        parent = bounds(node)
        if not children:
            continue
        groups += 1
        before = len(defects)
        parts = [(child['id'], bounds(child)) for child in children]
        for i, (child_name, b) in enumerate(parts):
            if b[0] < parent[0] or b[1] < parent[1] or b[2] > parent[2] or b[3] > parent[3]:
                defects.append({'region': name, 'kind': 'outside', 'site': child_name})
            for other_name, other in parts[:i]:
                if overlaps(b, other):
                    defects.append({'region': name, 'kind': 'overlap', 'sites': [other_name, child_name]})
        if case['complete'] and len(defects) == before and sum(area(b) for _, b in parts) != area(parent):
            defects.append({'region': name, 'kind': 'gap'})
        pending.extend(reversed(children))
    if not defects and not case['complete']:
        raise ValueError('incomplete partition observation')
    return not defects, {'groups': groups, 'regions': len(seen), 'defects': defects}


def sidebar_motion(case):
    if case['complete'] is not True or type(case['initial_open']) is not bool:
        raise ValueError('complete trace and initial state required')
    full = number(case['full_width'], 0)
    rail = number(case['rail_width'], 0)
    total = number(case['total_width'], 0)
    if not 0 <= rail < full <= total:
        raise ValueError('unsupported fixed sidebar allocation')
    samples = case['samples']
    if not isinstance(samples, list) or not 2 <= len(samples) <= 512:
        raise ValueError('expected bounded motion samples')
    opened = case['initial_open']
    start = float(opened)
    started = 0
    previous = -1
    defects = []

    def phase_at(now):
        t = min(1, (now - started) / 200)
        return start + (float(opened) - start) * t * t * (3 - 2 * t)

    for index, row in enumerate(samples):
        now = number(row['time_ms'], 0)
        goal, animate = row['open'], row['animate']
        if now <= previous or (index == 0 and now != 0):
            raise ValueError('samples must start at zero and increase')
        previous = now
        if type(goal) is not bool or type(animate) is not bool:
            raise ValueError('invalid motion request')
        if not animate:
            start, opened, started = float(goal), goal, now
        elif goal != opened:
            start, opened, started = phase_at(now), goal, now
        expected = phase_at(now)
        phase = number(row['phase'], 0)
        if phase > 1:
            raise ValueError('invalid reveal fraction')
        visible = number(row['visible_width'], 0)
        workspace = number(row['workspace_width'], 0)
        content = row['content_width']
        if content is None:
            if phase != 0 or not close(visible, rail):
                raise ValueError('missing active content measurement')
        else:
            content = number(content, 0)
        hits = row['hit_spans']
        if not isinstance(hits, list) or len(hits) > 256:
            raise ValueError('invalid hit spans')

        def flag(kind):
            defects.append({'sample': index, 'kind': kind})

        if abs(phase - expected) > 0.0001:
            flag('phase')
        if not close(visible, rail + (full - rail) * expected):
            flag('visible_width')
        if content is not None and not close(content, full):
            flag('content_width')
        if not close(workspace, total - visible):
            flag('workspace_width')
        for span in hits:
            if not isinstance(span, list) or len(span) != 2:
                raise ValueError('expected horizontal hit interval')
            lo, hi = map(number, span)
            if lo >= hi:
                raise ValueError('hit interval must have positive width')
            if lo < -EPS or hi > visible + EPS:
                flag('hidden_hit')
    return not defects, {'samples': len(samples), 'defects': defects}


def selection_motion(case, tokens):
    if case['complete'] is not True:
        raise ValueError('complete selection history required')
    samples = case['samples']
    if not isinstance(samples, list) or not 2 <= len(samples) <= 512:
        raise ValueError('expected bounded motion samples')
    duration = number(tokens['egui_classic_segment']['selection_seconds']) * 1000
    if not math.isfinite(duration) or duration <= 0:
        raise ValueError('invalid selection duration')
    key = start = end = None
    started = 0
    previous = -1
    defects = []

    def bounds(value):
        if not isinstance(value, list) or len(value) != 2:
            raise ValueError('expected horizontal bounds')
        x, width = map(number, value)
        if width <= 0 or not math.isfinite(x + width) or x + width <= x:
            raise ValueError('unrepresentable horizontal bounds')
        return x, width

    def sample(now):
        t = min(1, (now - started) / duration)
        eased = t * t * (3 - 2 * t)
        return tuple(a + (b - a) * eased for a, b in zip(start, end))

    for index, row in enumerate(samples):
        now = number(row['time_ms'], 0)
        selected, animate = row['selected'], row['animate']
        if now <= previous or (index == 0 and now != 0):
            raise ValueError('samples must start at zero and increase')
        previous = now
        if type(animate) is not bool:
            raise ValueError('invalid animation setting')
        origin = number(row['rail_left'])
        capsules = row['capsules']
        if not isinstance(capsules, list) or len(capsules) > 16:
            raise ValueError('invalid selection capsule observations')
        observed = [bounds(value) for value in capsules]
        if selected is None:
            if row['goal'] is not None:
                raise ValueError('absent selection has no target')
            key = start = end = None
            expected = []
        else:
            if not isinstance(selected, str) or not selected.strip():
                raise ValueError('invalid selection key')
            goal = bounds(row['goal'])
            if key is None or not animate or (selected == key and goal != end):
                start = end = goal
                started = now
            elif selected != key:
                start, end, started = sample(now), goal, now
            key = selected
            x, width = sample(now)
            expected = [bounds([origin + x, width])]
        if len(observed) != len(expected):
            defects.append({'sample': index, 'kind': 'capsule_count'})
        elif expected and not all(close(a, b) for a, b in zip(observed[0], expected[0])):
            defects.append({'sample': index, 'kind': 'capsule_bounds',
                            'expected': expected[0], 'observed': observed[0]})
    return not defects, {'samples': len(samples), 'defects': defects}


def text_clearance(case):
    """Compare supplied ink bounds with a declared visible inner boundary."""
    if case['complete'] is not True:
        raise ValueError('complete ink observations required')
    x, y, w, h = rect(case['inner_boundary'])
    edges = (x, y, x + w, y + h)
    minima = case['minimum_clearance']
    sides = ('left', 'top', 'right', 'bottom')
    if not isinstance(minima, dict) or not minima or not set(minima) <= set(sides):
        raise ValueError('explicit applicable boundary sides required')
    required = {side: number(value, 0) for side, value in minima.items()}
    runs = case['ink_bounds']
    if not isinstance(runs, list) or not runs:
        raise ValueError('nonempty ink bounds required')
    if not all(math.isfinite(v) for v in edges):
        raise ValueError('unrepresentable boundary')
    observed = {side: math.inf for side in required}
    for run in runs:
        u, v, a, b = rect(run)
        distances = (u - x, v - y, edges[2] - (u + a), edges[3] - (v + b))
        if not all(math.isfinite(n) for n in distances):
            raise ValueError('unrepresentable clearance')
        for side, distance in zip(sides, distances):
            if side in observed:
                observed[side] = min(observed[side], distance)
    return all(observed[s] >= required[s] for s in required), {
        'minimum_observed': observed, 'minimum_required': required,
        'ink_run_count': len(runs)}


def heading_group(case):
    if case['complete'] is not True:
        raise ValueError('complete group observations required')
    previous, heading, content = (rect(case[k]) for k in ('previous', 'heading', 'content'))
    if not all(math.isfinite(r[0] + r[2]) and math.isfinite(r[1] + r[3])
               for r in (previous, heading, content)):
        raise ValueError('unrepresentable group bounds')
    delta = number(case['minimum_gap_difference'], 0)
    if delta <= 0:
        raise ValueError('positive adopted separation required')
    groups = (previous, heading, content)
    if min(r[0] + r[2] for r in groups) <= max(r[0] for r in groups):
        raise ValueError('groups must share a horizontal lane')
    before = heading[1] - (previous[1] + previous[3])
    after = content[1] - (heading[1] + heading[3])
    if not all(math.isfinite(v) for v in (before, after, before - after)):
        raise ValueError('unrepresentable gap')
    if before < 0 or after < 0:
        raise ValueError('overlap requires separate paint observation')
    return before - after >= delta, {'before': before, 'after': after, 'minimum_difference': delta}


def text_line_measure(case):
    if case['complete'] is not True:
        raise ValueError('complete rendered line observations required')
    widths = case['line_widths']
    if not isinstance(widths, list) or not widths:
        raise ValueError('nonempty rendered lines required')
    widths = [number(w, 0) for w in widths]
    if min(widths) <= 0:
        raise ValueError('positive line widths required')
    maximum = number(case['maximum_width'], 0)
    if maximum <= 0:
        raise ValueError('positive adopted measure required')
    ratio = case.get('minimum_tail_ratio')
    tail = None
    if ratio is not None:
        ratio = number(ratio, 0)
        if not 0 < ratio <= 1 or len(widths) < 2:
            raise ValueError('tail ratio requires multiple lines and an adopted fraction')
        tail = widths[-1] / max(widths[:-1])
        if not math.isfinite(tail):
            raise ValueError('unrepresentable line ratio')
    return max(widths) <= maximum and (ratio is None or tail >= ratio), {
        'line_count': len(widths), 'longest': max(widths), 'maximum': maximum,
        'tail_ratio': tail, 'minimum_tail_ratio': ratio}


def check(case, tokens):
    kind = case['kind']
    if kind == 'heading_group':
        return heading_group(case)
    if kind == 'text_line_measure':
        return text_line_measure(case)
    if kind == 'text_clearance':
        return text_clearance(case)
    if kind == 'progress_rail_masked':
        return progress_rail_masked(case)
    if kind == 'workspace_partition':
        return workspace_partition(case)
    if kind == 'sidebar_motion':
        return sidebar_motion(case)
    if kind == 'selection_motion':
        return selection_motion(case, tokens)
    if kind == 'panel_scroll_track':
        x, y, w, h = rect(case['viewport'])
        observed = rect(case['track'])
        inset = min(number(tokens['egui_scroll']['corner_inset'], 0), h * 0.4)
        expected = (x, y + inset, w, h - 2 * inset)
        if not math.isfinite(x + w) or not math.isfinite(y + h) or expected[3] <= 0:
            raise ValueError('unrepresentable track')
        return all(abs(a - b) <= min(EPS, scale * 0.01)
                   for a, b, scale in zip(observed, expected, (w, h, w, expected[3]))), {
                       'expected': expected, 'observed': observed}
    if kind == 'viewport_scissor':
        x, y, w, h = rect(case['outer'])
        observed = rect(case['content'])
        radius = number(case['radius'], 0)
        expected_radius = min(12.0, w / 2, h / 2)
        inset = min(expected_radius * (1 - math.sqrt(0.5)) + 1, min(w, h) / 2)
        expected = (x + inset, y + inset, w - 2 * inset, h - 2 * inset)
        if (not math.isfinite(x + w) or not math.isfinite(y + h)
                or expected[2] <= 0 or expected[3] <= 0):
            raise ValueError('unrepresentable or degenerate viewport scissor')
        passed = close(radius, expected_radius) and all(
            abs(a - b) <= min(EPS, scale * 0.01)
            for a, b, scale in zip(observed, expected, (w, h, expected[2], expected[3])))
        return passed, {'expected': expected, 'observed': observed,
                        'expected_radius': expected_radius, 'radius': radius}
    if kind == 'flush':
        x, y, w, h = rect(case['first'])
        u, v, a, b = rect(case['second'])
        axis = case['axis']
        if axis == 'x':
            gap, shared = u - (x + w), min(y + h, v + b) - max(y, v)
        elif axis == 'y':
            gap, shared = v - (y + h), min(x + w, u + a) - max(x, u)
        else:
            raise ValueError('axis must be x or y')
        return close(gap, 0) and shared > 0, {'gap': gap, 'shared_edge': shared}
    if kind == 'attached_popup':
        x, y, w, h = rect(case['trigger'])
        u, v, a, b = rect(case['popup'])
        dpr = number(case['dpr'])
        if dpr <= 0:
            raise ValueError('dpr must be positive')
        direction = case['direction']
        if direction not in ('up', 'down'):
            raise ValueError('direction must be up or down')
        gap = v - (y + h) if direction == 'down' else y - (v + b)
        return (close(x, u) and close(w, a) and -1 / dpr - EPS <= gap <= EPS), {'gap': gap, 'width_delta': a - w}
    if kind == 'capsule':
        _, _, w, h = rect(case['paint_rect'])
        radius = number(case['radius'], 0)
        expected = min(w, h) / 2
        return close(radius, expected), {'radius': radius, 'expected_radius': expected}
    if kind == 'fixed_hit':
        idle, active = rect(case['idle']), rect(case['active'])
        return all(close(a, b) for a, b in zip(idle, active)), {'idle': idle, 'active': active}
    if kind == 'scroll_lane':
        t = tokens['egui_scroll']
        expected = t['width'] + t['inner_gap'] + t['outer_gap']
        actual = number(case['reserved_width'], 0)
        return close(actual, expected), {'reserved_width': actual, 'expected_width': expected}
    if kind == 'classic_segment_layout':
        t = tokens['egui_classic_segment']
        if not isinstance(case['intrinsic_widths'], list) or not case['intrinsic_widths']:
            raise ValueError('at least one intrinsic width required')
        widths = [number(x, t['height']) for x in case['intrinsic_widths']]
        available = number(case['available'], 0)
        icons = case['all_icons']
        if type(icons) is not bool:
            raise ValueError('all_icons must be boolean')
        n = len(widths)
        normal = sum(widths) + t['gap'] * (n - 1) + 2 * t['inset_x']
        compact = t['compact_width'] * n + t['compact_gap'] * (n - 1) + 2 * t['inset_x']
        expected = 'normal' if normal <= available else 'compact' if icons and compact <= available else 'overflow'
        observed = case['layout']
        if observed not in ('normal', 'compact', 'overflow'):
            raise ValueError('invalid observed layout')
        return observed == expected, {'layout': observed, 'expected_layout': expected, 'normal_width': normal, 'compact_width': compact}
    raise ValueError('unknown check kind')


def evaluate(document, tokens):
    if document['schema'] != 'adf/tzaim-geometry-observation@1' or not isinstance(document['checks'], list) or not document['checks']:
        raise ValueError('nonempty geometry observations required')
    results = []
    for case in document['checks']:
        try:
            passed, evidence = check(case, tokens)
            json.dumps(evidence, allow_nan=False)
            results.append({'kind': case['kind'], 'verdict': 'PASS' if passed else 'FAIL', 'evidence': evidence})
        except (KeyError, ValueError, TypeError, OverflowError) as exc:
            results.append({'verdict': 'UNKNOWN', 'error': str(exc)})
    states = {r['verdict'] for r in results}
    verdict = 'FAIL' if 'FAIL' in states else 'UNKNOWN' if 'UNKNOWN' in states else 'PASS'
    return {'schema': 'adf/tzaim-geometry-result@1', 'verdict': verdict, 'checks': results,
            'scope': 'supplied geometry observations only; visual and input acceptance not established'}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('observations', type=Path)
    args = parser.parse_args()
    sys.path.insert(0, str(Path(__file__).resolve().parents[3] / 'tools/verify'))
    from evidence_json import load

    try:
        tokens = load(TOKENS)
        report = evaluate(load(args.observations), tokens)
    except (OSError, KeyError, ValueError, TypeError, OverflowError) as exc:
        report = {'verdict': 'UNKNOWN', 'error': str(exc)}
    print(json.dumps(report, allow_nan=False))
    return {'PASS': 0, 'FAIL': 2, 'UNKNOWN': 3}[report['verdict']]


if __name__ == '__main__':
    raise SystemExit(main())
