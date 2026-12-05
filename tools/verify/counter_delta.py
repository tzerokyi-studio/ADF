"""Bounded exact/lower-bound increments of a cumulative event counter."""


def assess(samples):
    """Rows (time, epoch, count), strictly increasing integer time.

    Count is a nonnegative integer since zero at epoch start, monotonic in
    that epoch, without wrap. Epoch IDs never recur. Same counter identity
    and trustworthy epoch observations are caller obligations. Missing count
    or epoch is unsupported. A reset loses the unsampled old-epoch tail.
    """
    unknown = {'verdict': 'UNKNOWN', 'lower_bound': None, 'exact': None}
    if not isinstance(samples, (list, tuple)) or len(samples) < 2:
        return unknown
    for row in samples:
        if (not isinstance(row, (list, tuple)) or len(row) != 3
                or type(row[0]) is not int or not isinstance(row[1], str)
                or not row[1] or type(row[2]) is not int or row[2] < 0):
            return unknown
    seen = {samples[0][1]}
    lower, resets = 0, []
    for i, (a, b) in enumerate(zip(samples, samples[1:]), 1):
        t, epoch, count = a
        next_t, next_epoch, next_count = b
        if next_t <= t:
            return unknown
        if epoch == next_epoch:
            if next_count < count:
                return {'verdict': 'FAIL', 'lower_bound': None, 'exact': None,
                        'reason': 'decrease_without_new_epoch'}
            lower += next_count - count
        else:
            if next_epoch in seen:
                return {'verdict': 'FAIL', 'lower_bound': None, 'exact': None,
                        'reason': 'epoch_reused'}
            seen.add(next_epoch)
            lower += next_count
            resets.append(i)
    return {'verdict': 'UNKNOWN' if resets else 'PASS', 'lower_bound': lower,
            'exact': None if resets else lower, 'reset_intervals': resets}
