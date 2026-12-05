"""Bound a latency SLO from disjoint integer-latency histogram cohorts."""


def assess(cohorts, *, threshold, required_bp):
    """Each cohort is (inclusive upper bounds, cumulative counts, total).

    Latencies are nonnegative integer ticks. The implicit final bucket has
    no upper bound. Caller establishes complete disjoint populations, units,
    time windows, and noncumulative-over-time observations.
    """
    unknown = {'verdict': 'UNKNOWN', 'total': None, 'min_good': None, 'max_good': None}
    def count(v):
        return type(v) is int and v >= 0
    if (not count(threshold) or not count(required_bp) or not 1 <= required_bp <= 10000
            or not isinstance(cohorts, (list, tuple)) or not cohorts):
        return unknown
    total = low = high = 0
    for row in cohorts:
        if not isinstance(row, (list, tuple)) or len(row) != 3:
            return unknown
        bounds, counts, n = row
        if (not isinstance(bounds, (list, tuple)) or not isinstance(counts, (list, tuple))
                or len(bounds) != len(counts) or not count(n)
                or not all(count(v) for v in bounds) or not all(count(v) for v in counts)
                or any(a >= b for a, b in zip(bounds, bounds[1:]))
                or any(a > b for a, b in zip(counts, counts[1:]))
                or any(v > n for v in counts)):
            return unknown
        lower = max((c for b, c in zip(bounds, counts) if b <= threshold), default=0)
        upper = min((c for b, c in zip(bounds, counts) if b >= threshold), default=n)
        total += n
        low += lower
        high += upper
    if not total:
        return unknown
    target = total * required_bp
    verdict = ('PASS' if low * 10000 >= target else
               'FAIL' if high * 10000 < target else 'UNKNOWN')
    return {'verdict': verdict, 'total': total, 'min_good': low, 'max_good': high}
