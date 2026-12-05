"""Verify fixed-quota selection from one complete, already-ranked population."""


def assess(ranked, quotas, selected, *, complete):
    """ranked: ordered (item ID, group ID) rows, best first, explicit tie order.

    Quotas are exact nonnegative counts for mutually exclusive groups. No
    fallback, score comparison, re-ranking, or quota allocation is inferred.
    """
    def name(value):
        return type(value) is str and bool(value.strip())

    def unknown(reason):
        return {'status': 'UNKNOWN', 'reason': reason}

    if complete is not True:
        return unknown('complete ranked population required')
    if (type(ranked) is not list or len(ranked) > 100000
            or type(quotas) is not dict or len(quotas) > 10000
            or type(selected) is not list or len(selected) > 100000
            or not all(name(i) for i in selected)):
        return unknown('invalid input shape')
    if any(not name(g) or type(q) is not int or q < 0 or q > 100000
           for g, q in quotas.items()):
        return unknown('invalid quota')
    seen, expected, counts = set(), [], dict.fromkeys(quotas, 0)
    for row in ranked:
        if (type(row) not in (list, tuple) or len(row) != 2
                or not all(map(name, row)) or row[0] in seen or row[1] not in quotas):
            return unknown('invalid ranked identity or group')
        item, group = row
        seen.add(item)
        if counts[group] < quotas[group]:
            counts[group] += 1
            expected.append(item)
    shortages = {g: q - counts[g] for g, q in sorted(quotas.items()) if counts[g] < q}
    return {'status': 'FAIL' if shortages or selected != expected else 'PASS',
            'expected': expected, 'shortages': shortages,
            'selection_matches': selected == expected}
