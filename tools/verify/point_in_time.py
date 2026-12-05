"""Audit one feature per decision using event and availability time."""


def assess(decisions, versions, selected, *, complete):
    """Integer ticks on one clock; rows (version_id, entity, event, available).

    Latest eligible event wins, then latest available revision. Equal-ranked
    distinct versions are ambiguous. None selection means observed no feature.
    Completeness of history and observation identity are caller obligations.
    """
    def name(x):
        return isinstance(x, str) and bool(x)

    def tick(x):
        return type(x) is int

    unknown = {'verdict': 'UNKNOWN', 'issues': [], 'unknown': ['invalid_scope']}
    if (not isinstance(decisions, dict) or not decisions
            or not isinstance(versions, (list, tuple))
            or not isinstance(selected, dict) or type(complete) is not bool):
        return unknown
    if any(not name(k) or not isinstance(v, (list, tuple)) or len(v) != 2
           or not name(v[0]) or not tick(v[1]) for k, v in decisions.items()):
        return unknown
    if any(not name(k) or (v is not None and not name(v)) for k, v in selected.items()):
        return unknown
    by_id, by_entity = {}, {}
    for row in versions:
        if (not isinstance(row, (list, tuple)) or len(row) != 4
                or not name(row[0]) or not name(row[1])
                or not tick(row[2]) or not tick(row[3]) or row[3] < row[2]
                or row[0] in by_id):
            return unknown
        identity, entity, event, available = row
        by_id[identity] = (entity, event, available)
        by_entity.setdefault(entity, []).append((event, available, identity))
    issues = [(k, 'unexpected_decision') for k in selected.keys() - decisions.keys()]
    gaps = [] if complete else [('history', 'incomplete')]
    for key, (entity, at) in decisions.items():
        if key not in selected:
            gaps.append((key, 'selection_unobserved'))
            continue
        actual = selected[key]
        if actual is not None:
            if actual not in by_id:
                (issues if complete else gaps).append((key, 'unknown_version'))
                continue
            owner, event, available = by_id[actual]
            if owner != entity or event > at or available > at:
                issues.append((key, 'ineligible_version'))
                continue
        eligible = [v for v in by_entity.get(entity, ()) if v[0] <= at and v[1] <= at]
        if eligible:
            rank = max(v[:2] for v in eligible)
            winners = {v[2] for v in eligible if v[:2] == rank}
        else:
            winners = {None}
        if actual not in winners:
            issues.append((key, 'not_latest_eligible'))
        elif len(winners) != 1:
            gaps.append((key, 'ambiguous_revision'))
    return {'verdict': 'FAIL' if issues else 'UNKNOWN' if gaps else 'PASS',
            'issues': sorted(issues), 'unknown': sorted(gaps)}
