"""Estimate one request charge under an externally supplied two-tier tariff."""


def estimate(usage, *, base, long=None, threshold=None, tool_rate=0):
    """Five exclusive token buckets: input, short write, long write, read, output.

    Usage is the five counts plus a separately billed tool count. All rates
    are integer ticks per unit. A prompt count strictly above threshold uses
    the entire long tariff. None usage is unknown; never infer missing counts.
    Caller owns tariff identity, applicability, and final per-request counters.
    No provider prices, billing rounding, taxes, discounts or actual invoice.
    """
    def vector(value, length):
        return (isinstance(value, (tuple, list)) and len(value) == length
                and all(type(v) is int and v >= 0 for v in value))

    if (not vector(base, 5) or type(tool_rate) is not int or tool_rate < 0
            or (long is None) != (threshold is None)
            or (long is not None and (not vector(long, 5)
                or type(threshold) is not int or threshold < 0))):
        raise ValueError('invalid tariff')
    if usage is None:
        return None
    if not vector(usage, 6):
        raise ValueError('invalid usage')
    prompt = sum(usage[:4])
    high = threshold is not None and prompt > threshold
    rates = long if high else base
    return {'charge_ticks': sum(n * rate for n, rate in zip(usage[:5], rates))
            + usage[5] * tool_rate, 'prompt_tokens': prompt,
            'tier': 'long' if high else 'base'}
