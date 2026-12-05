"""Check peak additive resource occupancy in a finite observation window."""
from collections import Counter
import math


def assess(intervals, *, window, capacity, complete):
    """Rows (unique allocation ID, start, end, units), integer half-open ticks.

    Rows describe distinct allocations on one resource, with constant demand.
    Include allocations crossing the window boundary. Missing allocations
    cannot decrease the observed load. Caller owns coverage and clock identity.
    """
    unknown = {'verdict': 'UNKNOWN', 'peak_lower_bound': None, 'overloads': []}
    if (not isinstance(window, (list, tuple)) or len(window) != 2
            or not all(type(x) is int for x in window) or window[0] >= window[1]
            or type(capacity) is not int or capacity < 0 or type(complete) is not bool
            or not isinstance(intervals, (list, tuple))):
        return unknown
    lo, hi = window
    changes = Counter({lo: 0, hi: 0})
    seen = set()
    for row in intervals:
        if not isinstance(row, (list, tuple)) or len(row) != 4:
            return unknown
        identity, start, end, units = row
        if (type(identity) is not str or not identity or identity in seen
                or any(type(x) is not int for x in (start, end, units))
                or start >= end or units <= 0):
            return unknown
        seen.add(identity)
        a, b = max(start, lo), min(end, hi)
        if a < b:
            changes[a] += units
            changes[b] -= units
    times = sorted(changes)
    load = peak = 0
    overloads = []
    for a, b in zip(times, times[1:]):
        load += changes[a]
        peak = max(peak, load)
        if load > capacity:
            overloads.append((a, b, load))
    return {'verdict': 'FAIL' if overloads else 'PASS' if complete else 'UNKNOWN',
            'peak_lower_bound': peak, 'overloads': overloads}


def pressure_gate(limits, samples, *, now, max_age):
    """Evaluate one explicit CPU/IO/memory pressure observation, not dispatch.

    Limits: 0 disables a resource; positive values are inclusive pause
    thresholds. Samples map resource to (observed_tick, percent).
    All enabled samples must be fresh for READY. No sampling or waiting.
    """
    resources = {'cpu', 'io', 'memory'}
    def percent(value):
        return type(value) in (int, float) and 0 <= value <= 100 and math.isfinite(value)
    if (type(limits) is not dict or set(limits) != resources
            or any(not percent(v) for v in limits.values())
            or type(samples) is not dict or not set(samples) <= resources
            or type(now) is not int or type(max_age) is not int or max_age < 0):
        return {'state': 'UNKNOWN', 'pressured': [], 'unknown': sorted(resources)}
    pressured, unknown = [], []
    for name in sorted(resources):
        if limits[name] == 0:
            continue
        row = samples.get(name)
        if (not isinstance(row, (list, tuple)) or len(row) != 2
                or type(row[0]) is not int or not 0 <= now-row[0] <= max_age
                or not percent(row[1])):
            unknown.append(name)
        elif row[1] >= limits[name]:
            pressured.append(name)
    return {'state': 'PAUSE' if pressured else 'UNKNOWN' if unknown else 'READY',
            'pressured': pressured, 'unknown': unknown}
