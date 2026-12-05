"""Audit canonical Unicode identity preservation in paired text observations."""
from unicodedata import normalize, unidata_version


def assess(expected, observed):
    """Same scoped IDs mapped to Unicode scalar text; compare NFC, not search folding."""
    def valid(catalog):
        return isinstance(catalog, dict) and all(
            isinstance(k, str) and bool(k) and isinstance(v, str)
            and not any(0xD800 <= ord(c) <= 0xDFFF for c in k + v)
            for k, v in catalog.items())

    if not valid(expected) or not valid(observed):
        return {'verdict': 'UNKNOWN', 'issues': [], 'unicode': unidata_version}
    issues = [(k, 'missing_id') for k in expected.keys() - observed.keys()]
    issues += [(k, 'unexpected_id') for k in observed.keys() - expected.keys()]
    changed = []
    for k in expected.keys() & observed.keys():
        if normalize('NFC', expected[k]) != normalize('NFC', observed[k]):
            issues.append((k, 'text_changed'))
        elif expected[k] != observed[k]:
            changed.append(k)
    return {'verdict': 'FAIL' if issues else 'PASS', 'issues': sorted(issues),
            'canonical_only': sorted(changed), 'unicode': unidata_version}
