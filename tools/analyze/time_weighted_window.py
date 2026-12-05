"""Exact mean bounds for one bounded piecewise-constant observation window."""
from fractions import Fraction


def assess(segments, *, window, value_bounds):
    """Rows (start, end, value), half-open integer ticks, nonoverlapping.

    Missing in-window time has only the caller-established value bounds.
    No sample-to-segment interpolation or inference of provenance.
    """
    def pair(x):
        return isinstance(x, (tuple, list)) and len(x) == 2 and all(type(v) is int for v in x)

    unknown = {'state': 'UNKNOWN', 'bounds': None}
    if (not pair(window) or not pair(value_bounds) or window[0] >= window[1]
            or value_bounds[0] > value_bounds[1] or not isinstance(segments, (list, tuple))):
        return unknown
    lo, hi = window
    low_value, high_value = value_bounds
    clipped = []
    for row in segments:
        if (not isinstance(row, (tuple, list)) or len(row) != 3
                or any(type(x) is not int for x in row)):
            return unknown
        start, end, value = row
        if start >= end or not low_value <= value <= high_value:
            return unknown
        a, b = max(start, lo), min(end, hi)
        if a < b:
            clipped.append((a, b, value))
    integral = duration = 0
    last = lo
    for a, b, value in sorted(clipped):
        if a < last:
            return unknown
        duration += b - a
        integral += (b - a) * value
        last = b
    missing = hi - lo - duration
    lower = Fraction(integral + missing * low_value, hi - lo)
    upper = Fraction(integral + missing * high_value, hi - lo)
    return {'state': 'EXACT' if lower == upper else 'BOUNDED',
            'bounds': (lower, upper), 'observed_ticks': duration, 'missing_ticks': missing}
