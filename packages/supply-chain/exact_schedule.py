"""Bounded exact sequencing, using the existing feasibility evaluator."""
from itertools import permutations
from planning import schedule


def optimize(jobs, setup, initial, prefix=()):
    """Integer minutes, at most eight ready jobs, one continuous resource.

    Missing setup observations are UNKNOWN; explicit None means forbidden.
    Prefix fixes order, not actual start/finish times. No dispatch authority.
    """
    def tick(x):
        return type(x) is int and 0 <= x <= 10**12

    def name(x):
        return isinstance(x, str) and bool(x)

    unknown = {'verdict': 'UNKNOWN', 'sequence': None, 'cost': None}
    if (not isinstance(jobs, dict) or not isinstance(setup, dict)
            or not name(initial) or not isinstance(prefix, (tuple, list))
            or len(jobs) > 8 or not all(name(j) for j in jobs)
            or not all(name(j) and j in jobs for j in prefix)
            or len(set(prefix)) != len(prefix)):
        return unknown
    for row in jobs.values():
        if (not isinstance(row, (tuple, list)) or len(row) != 3
                or not name(row[0]) or not tick(row[1]) or row[1] == 0
                or not tick(row[2])):
            return unknown
    families = {row[0] for row in jobs.values()}
    for edge in ((a, b) for a in families | {initial} for b in families):
        if edge not in setup or (setup[edge] is not None and not tick(setup[edge])):
            return unknown
    best = None
    for tail in permutations(sorted(set(jobs) - set(prefix))):
        sequence = tuple(prefix) + tail
        try:
            finish, cost = schedule(sequence, jobs, setup, initial)
        except ValueError:
            continue
        if best is None or cost < best['cost']:
            best = {'verdict': 'PASS', 'sequence': sequence, 'cost': cost,
                    'finish': finish}
    return best if best is not None else {'verdict': 'FAIL', 'sequence': None, 'cost': None}
