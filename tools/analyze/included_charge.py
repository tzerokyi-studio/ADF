"""Invert an explicitly supplied additive, rounded included-charge model."""


def recover(total, fixed, rates):
    """Rates are (nonnegative numerator, positive denominator) pairs.

    Each charge is independently rounded half-up on the same nonnegative
    integer base. Total = base + fixed + sum(rounded charges).
    """
    def natural(n):
        return type(n) is int and n >= 0

    if not natural(total) or not natural(fixed):
        raise ValueError('invalid amount')
    rates = tuple(rates)
    for numerator, denominator in rates:
        if not natural(numerator) or not natural(denominator) or denominator == 0:
            raise ValueError('invalid rate')

    def charges(base):
        return [(2 * base * n + d) // (2 * d) for n, d in rates]

    def gross(base):
        return base + fixed + sum(charges(base))

    lo, hi = 0, max(0, total - fixed)
    while lo < hi:
        mid = (lo + hi) // 2
        if gross(mid) < total:
            lo = mid + 1
        else:
            hi = mid
    if gross(lo) != total:
        return {'state': 'NO_SOLUTION', 'base': None, 'charges': None}
    return {'state': 'EXACT', 'base': lo, 'charges': charges(lo)}
