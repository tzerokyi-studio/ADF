"""Offline point-limit and optional same-side run checks on ordered samples."""


def assess(samples, *, spec, control, center, run_length=None):
    """All values are integer ticks in one caller-established unit.

    Limits are independently established and frozen; None is a missing sample.
    PASS means only the declared point/run rules did not detect a violation.
    No fitting, stability guarantee, product release or external action.
    """
    def pair(value):
        return (isinstance(value, (list, tuple)) and len(value) == 2
                and all(type(x) is int for x in value) and value[0] < value[1])

    if (not pair(spec) or not pair(control) or type(center) is not int
            or not control[0] < center < control[1]
            or (run_length is not None and
                (type(run_length) is not int or run_length < 2))
            or not isinstance(samples, (list, tuple))
            or any(x is not None and type(x) is not int for x in samples)):
        return {'spec': 'UNKNOWN', 'control': 'UNKNOWN', 'invalid': True}

    nonconforming, outside, runs, missing = [], [], [], []
    side = streak = 0
    for i, value in enumerate(samples):
        if value is None:
            missing.append(i)
            side = streak = 0
            continue
        if not spec[0] <= value <= spec[1]:
            nonconforming.append(i)
        if not control[0] <= value <= control[1]:
            outside.append(i)
        next_side = (value > center) - (value < center)
        if not next_side:
            streak = 0
        elif next_side == side:
            streak += 1
        else:
            streak = 1
        side = next_side
        if run_length is not None and streak == run_length:
            runs.append((i - run_length + 1, i))

    def verdict(failed, insufficient=False):
        return ('FAIL' if failed else 'UNKNOWN' if missing or not samples
                or insufficient else 'PASS')

    return {'spec': verdict(nonconforming),
            'control': verdict(outside or runs, run_length is not None
                               and len(samples) < run_length),
            'nonconforming': nonconforming, 'outside_control': outside,
            'run_signals': runs, 'missing': missing, 'invalid': False}
