"""Summarize a fixed corpus of matched task measurements (not a gate)."""
import math
from statistics import median


def summarize(tasks, repeats):
    """Return equal-task geometric share and individual medians/ratios.

    tasks maps unique task IDs to (baseline samples, candidate samples).
    The caller must establish identical metrics, scope, and valid run evidence.
    Missing, zero, failed or nonfinite measurements are not silently dropped.
    """
    if type(repeats) is not int or repeats < 1 or not isinstance(tasks, dict) or not tasks:
        raise ValueError('missing fixed corpus or repeat count')
    rows = {}
    for task, pair in tasks.items():
        if not isinstance(task, str) or not task.strip() or not isinstance(pair, (list, tuple)) or len(pair) != 2:
            raise ValueError('invalid task or arm pair')
        medians = []
        for arm in pair:
            if not isinstance(arm, (list, tuple)) or len(arm) != repeats:
                raise ValueError('incomplete task arm')
            if any(type(x) not in (int, float) or x <= 0 for x in arm):
                raise ValueError('invalid measurement')
            try:
                if not all(math.isfinite(x) for x in arm):
                    raise ValueError('nonfinite measurement')
                center = median(arm)
                if not math.isfinite(center):
                    ordered = sorted(arm)
                    middle = len(ordered) // 2
                    center = ordered[middle - 1] / 2 + ordered[middle] / 2
                medians.append(center)
            except OverflowError:
                raise ValueError('unsupported measurement range') from None
        baseline, candidate = medians
        ratio = candidate / baseline
        if not math.isfinite(ratio) or ratio <= 0:
            raise ValueError('unsupported ratio range')
        rows[task] = {'baseline': baseline, 'candidate': candidate, 'share': ratio}
    share = math.exp(math.fsum(math.log(row['share']) for row in rows.values()) / len(rows))
    return {'share': share, 'tasks': rows}
