"""Compare finite supplied keyed row projections, not a database snapshotter."""


def _index(rows):
    result = {}
    width = None
    for row in rows:
        if not isinstance(row, (tuple, list)) or len(row) < 2:
            raise ValueError('key and at least one value required')
        key, *values = row
        if type(key) is not str or not key:
            raise ValueError('nonempty string key required')
        if key in result:
            raise ValueError('duplicate key')
        if any(type(v) not in (str, int, bytes, type(None)) for v in values):
            raise ValueError('unsupported value type')
        if width is not None and width != len(values):
            raise ValueError('inconsistent projection width')
        width = len(values)
        result[key] = tuple((type(v), v) for v in values)
    return result, width


def compare_keyed_rows(expected, observed):
    """Return key differences; caller establishes scope and comparable schema."""
    want, w = _index(expected)
    have, h = _index(observed)
    if w is not None and h is not None and w != h:
        raise ValueError('different projection widths')
    common = want.keys() & have.keys()
    return {
        'expected_count': len(want),
        'observed_count': len(have),
        'missing': sorted(want.keys() - have.keys()),
        'unexpected': sorted(have.keys() - want.keys()),
        'changed': sorted(k for k in common if want[k] != have[k]),
    }
