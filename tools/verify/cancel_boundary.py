"""Verify an explicit quiescent-cancellation acknowledgement in an ordered trace."""


def assess(workers, events, *, complete):
    """Known worker IDs and ordered (kind, worker) observations for one scope.

    Kinds: ack (worker None), terminal, commit. Ack promises all required
    workers have terminated and no further scoped receiver commits occur.
    Caller establishes event order, identities, inventory and observation
    coverage through a declared horizon. No cancellation or retry authority.
    """
    unknown = {'verdict': 'UNKNOWN', 'issues': [], 'missing': None}
    def name(x):
        return type(x) is str and bool(x)
    if (not isinstance(workers, (list, tuple)) or not workers
            or not all(name(x) for x in workers)
            or len(set(workers)) != len(workers)
            or not isinstance(events, (list, tuple)) or type(complete) is not bool):
        return unknown
    required = set(workers)
    terminated, issues = set(), []
    acknowledged = False
    incomplete = not complete
    missing = None
    for row in events:
        if not isinstance(row, (list, tuple)) or len(row) != 2:
            return unknown
        kind, worker = row
        if kind == 'ack' and worker is None:
            if acknowledged:
                return unknown
            acknowledged = True
            missing = sorted(required - terminated)
        elif kind in ('terminal', 'commit') and name(worker):
            if worker not in required:
                issues.append(('unexpected_worker', worker))
            if kind == 'terminal':
                if worker in terminated:
                    return unknown
                terminated.add(worker)
                if acknowledged:
                    issues.append(('terminal_after_ack', worker))
            elif acknowledged:
                issues.append(('commit_after_ack', worker))
        else:
            return unknown
    if acknowledged and missing and not incomplete:
        issues.extend(('missing_terminal_at_ack', w) for w in missing)
    return {'verdict': 'FAIL' if issues else 'UNKNOWN' if incomplete or not acknowledged else 'PASS',
            'issues': sorted(set(issues)), 'missing': missing}
