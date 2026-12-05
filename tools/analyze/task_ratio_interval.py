"""Percentile bootstrap of matched task-level positive ratios."""
import math
import random


def interval(shares, *, draws, seed, confidence=0.95):
    """Resample whole task ratios, never independent baseline/candidate arms.

    Caller establishes a complete representative independent task cohort.
    This estimates across-task uncertainty, not within-task run noise.
    """
    if not isinstance(shares, dict) or len(shares) < 2:
        raise ValueError('at least two matched tasks required')
    if (type(draws) is not int or not 100 <= draws <= 100000
            or len(shares) * draws > 10000000 or type(seed) is not int):
        raise ValueError('invalid sampling budget or seed')
    if type(confidence) not in (float, int) or not 0 < confidence < 1:
        raise ValueError('invalid confidence')
    for key, value in shares.items():
        if not isinstance(key, str) or not key.strip() or type(value) not in (int, float) or value <= 0:
            raise ValueError('invalid task ratio')
        try:
            if not math.isfinite(value):
                raise ValueError('invalid task ratio')
        except OverflowError:
            raise ValueError('unsupported ratio range') from None
    logs = [math.log(shares[key]) for key in sorted(shares)]
    rng = random.Random(seed)
    n = len(logs)
    samples = sorted(math.exp(math.fsum(rng.choices(logs, k=n)) / n) for _ in range(draws))
    tail = (1 - confidence) / 2
    def quantile(p):
        return samples[max(0, min(draws - 1, math.ceil(p * draws) - 1))]
    return {'share': math.exp(math.fsum(logs) / n), 'lower': quantile(tail),
            'upper': quantile(1 - tail), 'confidence': confidence,
            'draws': draws, 'seed': seed, 'tasks': n}
