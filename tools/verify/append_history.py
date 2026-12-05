"""Verify immutable ordered history against a complete candidate manifest."""


def assess(applied, manifest, *, complete):
    """Rows: (stable ID, exact content identity); order is authoritative.

    Caller supplies comparable trusted identities and complete inventories.
    Pending suffix is permitted; previously applied rows cannot be reordered.
    """
    def parse(rows):
        if type(rows) is not list or len(rows) > 100000:
            raise ValueError('invalid inventory')
        result = {}
        for row in rows:
            if (type(row) not in (list, tuple) or len(row) != 2
                    or any(type(v) is not str or not v.strip() for v in row)
                    or row[0] in result):
                raise ValueError('invalid or duplicate row')
            result[row[0]] = row[1]
        return result

    if complete is not True:
        return {'status': 'UNKNOWN', 'reason': 'complete inventories required'}
    try:
        old, new = parse(applied), parse(manifest)
    except ValueError as exc:
        return {'status': 'UNKNOWN', 'reason': str(exc)}
    missing = sorted(old.keys() - new.keys())
    changed = sorted(k for k in old.keys() & new.keys() if old[k] != new[k])
    prefix = list(new)[:len(old)] == list(old)
    return {'status': 'PASS' if prefix and not changed else 'FAIL',
            'prefix_matches': prefix, 'missing': missing, 'changed': changed,
            'pending': list(new)[len(old):] if prefix else None}
