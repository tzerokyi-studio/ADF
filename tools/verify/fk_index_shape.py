"""Check leading key shape for a supplied composite foreign-key equality lookup."""


def assess(columns, indexes):
    """Indexes: id, keys (None for expression), eligible (True/False/None).

    Eligibility is supplied independently (e.g. usable full B-tree, compatible
    operators/collations); None means unknown. INCLUDE columns are not keys.
    PASS is shape evidence only, not planner choice or runtime performance.
    """
    def name(value):
        return type(value) is str and bool(value.strip())

    def unknown(reason):
        return {'status': 'UNKNOWN', 'reason': reason}

    if (type(columns) is not list or not columns or not all(map(name, columns))
            or len(set(columns)) != len(columns) or type(indexes) is not list
            or len(columns) > 64 or len(indexes) > 512):
        return unknown('invalid columns or index inventory')
    wanted, seen, matched, uncertain = set(columns), set(), [], []
    for row in indexes:
        if (type(row) is not dict or set(row) != {'id', 'keys', 'eligible'}
                or not name(row['id']) or row['id'] in seen
                or type(row['keys']) is not list or len(row['keys']) > 64
                or not all(k is None or name(k) for k in row['keys'])
                or (row['eligible'] is not None and type(row['eligible']) is not bool)):
            return unknown('invalid index observation')
        seen.add(row['id'])
        prefix = row['keys'][:len(columns)]
        if len(prefix) != len(columns) or set(prefix) != wanted:
            continue
        if row['eligible'] is True:
            matched.append(row['id'])
        elif row['eligible'] is None:
            uncertain.append(row['id'])
    return {'status': 'PASS' if matched else 'UNKNOWN' if uncertain else 'FAIL',
            'matching': sorted(matched), 'uncertain': sorted(uncertain)}
