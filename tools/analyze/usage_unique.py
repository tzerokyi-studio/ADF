"""Sum exact nonoverlapping usage counters once per immutable reply identity."""


def _remember(seen, key, value):
    if not isinstance(key, str) or not key.strip():
        raise ValueError('invalid reply identity')
    if key in seen and seen[key] != value:
        raise ValueError('conflicting reply usage')
    seen[key] = value


def summarize(records):
    """Records: (provider-scoped reply ID, input, output, cache_read, cache_write).

    Identical repeats are ignored; conflicting repeats or missing counters
    are rejected. Caller must establish immutable final per-reply counters,
    identity scope, completeness and nonoverlapping billing buckets.
    Not a parser for incremental streaming snapshots or a pricing engine.
    """
    if not isinstance(records, (tuple, list)) or not records:
        raise ValueError('missing observations')
    seen = {}
    for row in records:
        if not isinstance(row, (tuple, list)) or len(row) != 5:
            raise ValueError('invalid usage row')
        key, *counts = row
        if any(type(x) is not int or x < 0 for x in counts):
            raise ValueError('invalid counter')
        _remember(seen, key, counts)
    totals = [sum(row[i] for row in seen.values()) for i in range(4)]
    return dict(zip(('input', 'output', 'cache_read', 'cache_write'), totals)) | {
        'total': sum(totals), 'unique_replies': len(seen), 'duplicates': len(records) - len(seen)}


def billing_rows(records):
    """Preserve final request attribution and six counters for separate pricing.

    Each row is (provider-scoped reply ID, attempt ID, tariff ID, usage).
    Usage is None or six nonnegative integers in usage_charge order.
    Exact repeats collapse; conflicting attribution, tariff or usage rejects.
    Caller establishes complete final observations and unique identity scope.
    No attempt completion inference, price lookup or streaming reconciliation.
    """
    if not isinstance(records, (tuple, list)) or not records:
        raise ValueError('missing billing observations')
    seen = {}
    for row in records:
        if not isinstance(row, (tuple, list)) or len(row) != 4:
            raise ValueError('invalid billing row')
        key, attempt, tariff, usage = row
        if any(not isinstance(x, str) or not x.strip() for x in (attempt, tariff)):
            raise ValueError('missing billing attribution')
        if usage is not None:
            if (not isinstance(usage, (tuple, list)) or len(usage) != 6
                    or any(type(x) is not int or x < 0 for x in usage)):
                raise ValueError('invalid billing counters')
            usage = tuple(usage)
        _remember(seen, key, (attempt, tariff, usage))
    return seen
