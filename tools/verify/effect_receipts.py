"""Compare independently expected operations with observed committed effects."""


def assess(expected, effects, *, complete):
    """Expected maps operation IDs to payload identities. Effects are triples
    (operation ID, committed effect ID, payload identity). Repeated observation
    of one effect is allowed; different committed IDs for one operation fail.
    Complete means independently established receiver-side observation coverage.
    """
    def name(x):
        return isinstance(x, str) and bool(x)

    if (not isinstance(expected, dict) or not expected
            or not all(name(k) and name(v) for k, v in expected.items())
            or not isinstance(effects, (list, tuple)) or type(complete) is not bool):
        return {'verdict': 'UNKNOWN', 'issues': [], 'missing': None}
    by_id, by_operation = {}, {}
    issues, incomplete = [], not complete
    for row in effects:
        if not isinstance(row, (list, tuple)) or len(row) != 3 or not all(name(x) for x in row):
            incomplete = True
            continue
        op, effect, payload = row
        if effect in by_id and by_id[effect] != (op, payload):
            issues.append((effect, 'conflicting_effect_identity'))
        by_id[effect] = (op, payload)
        by_operation.setdefault(op, set()).add(effect)
        if op not in expected:
            issues.append((op, 'unexpected_operation'))
        elif expected[op] != payload:
            issues.append((op, 'payload_mismatch'))
    for op, observed in by_operation.items():
        if len(observed) > 1:
            issues.append((op, 'multiple_committed_effects'))
    missing = sorted(expected.keys() - by_operation.keys())
    if missing and not incomplete:
        issues.extend((op, 'missing_effect') for op in missing)
    return {'verdict': 'FAIL' if issues else 'UNKNOWN' if incomplete else 'PASS',
            'issues': sorted(set(issues)), 'missing': missing}
