"""Verify observed keyboard traversal in one fixed modal state."""


def assess(required, forward, backward, *, opener, restored):
    """Each trace begins at the same focus target and records one full cycle.

    required is an independently established set of eligible target IDs.
    None denotes missing observations, not absence of focus. The caller
    establishes trace completeness, real input dispatch and unchanged state.
    """
    def name(x):
        return isinstance(x, str) and bool(x)

    if (not isinstance(required, (tuple, list)) or not required
            or not all(name(x) for x in required)
            or len(set(required)) != len(required) or not name(opener)
            or any(t is not None and (not isinstance(t, (tuple, list)) or
                   any(x is not None and not name(x) for x in t))
                   for t in (forward, backward))
            or (restored is not None and not name(restored))):
        return {'verdict': 'UNKNOWN', 'issues': [], 'unknown': ['invalid_scope']}
    eligible = set(required)
    issues, unknown = [], []
    n = len(required)
    for label, trace in (('forward', forward), ('backward', backward)):
        if trace is None:
            unknown.append(label)
            continue
        if any(x is not None and x not in eligible for x in trace):
            issues.append(label + ':escape')
        if len(trace) != n + 1 or None in trace:
            unknown.append(label)
            continue
        if trace[0] != trace[-1] or set(trace[:-1]) != eligible:
            issues.append(label + ':cycle')
    if (forward is not None and backward is not None
            and len(forward) == len(backward) == n + 1
            and None not in forward and None not in backward
            and tuple(forward) != tuple(reversed(backward))):
        issues.append('direction_mismatch')
    if restored is None:
        unknown.append('restoration')
    elif restored != opener:
        issues.append('restoration')
    return {'verdict': 'FAIL' if issues else 'UNKNOWN' if unknown else 'PASS',
            'issues': issues, 'unknown': unknown}
