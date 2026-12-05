"""Check parent continuity of a supplied single-root trace observation."""


def assess(trace, root, required, rows, *, complete):
    """Rows (trace ID, span ID, parent span ID or None); no time assumptions."""
    unknown = {'verdict': 'UNKNOWN', 'issues': [], 'missing': []}

    def name(x):
        return type(x) is str and bool(x)

    if (not name(trace) or not name(root) or type(complete) is not bool
            or not isinstance(required, (list, tuple)) or not all(name(x) for x in required)
            or not isinstance(rows, (list, tuple))):
        return unknown
    parents, issues = {}, set()
    for row in rows:
        if (not isinstance(row, (list, tuple)) or len(row) != 3
                or not name(row[0]) or not name(row[1])
                or (row[2] is not None and not name(row[2]))):
            return unknown
        tid, span, parent = row
        if tid != trace:
            issues.add(('other_trace', span))
            continue
        parents.setdefault(span, set()).add(parent)
    for span, options in parents.items():
        if len(options) != 1:
            issues.add(('conflicting_parent', span))
        for parent in options:
            if (span == root) != (parent is None):
                issues.add(('wrong_root_boundary', span))
    absent = set(required) | {root}
    absent.difference_update(parents)
    absent.update(p for options in parents.values() for p in options if p is not None and p not in parents)
    finished = set()
    for start in parents:
        current, path = start, set()
        while current in parents and current not in finished and len(parents[current]) == 1:
            if current in path:
                issues.add(('cycle', current))
                break
            path.add(current)
            current = next(iter(parents[current]))
        finished.update(path)
    if complete:
        issues.update(('missing_span', span) for span in absent)
    return {'verdict': 'FAIL' if issues else 'PASS' if complete else 'UNKNOWN',
            'issues': sorted(issues), 'missing': sorted(absent)}
