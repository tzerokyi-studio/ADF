"""Allocate an integer total proportionally, preserving the exact total."""


def allocate(total, weights):
    """Ordered (unique ID, integer weight) pairs; ties follow supplied order.

    The caller adopts largest-remainder rounding for a single batch.
    No caps, minimum allocations, cross-batch fairness or external writes.
    """
    if type(total) is not int or total < 0 or not isinstance(weights, (list, tuple)) or not weights:
        raise ValueError('invalid total or weights')
    seen, rows = set(), []
    for row in weights:
        if not isinstance(row, (list, tuple)) or len(row) != 2:
            raise ValueError('invalid weight row')
        key, weight = row
        if type(key) is not str or not key or key in seen or type(weight) is not int or weight < 0:
            raise ValueError('invalid ID or weight')
        seen.add(key)
        rows.append((key, weight))
    denominator = sum(weight for _, weight in rows)
    if not denominator:
        raise ValueError('zero total weight')
    parts = [divmod(total * weight, denominator) for _, weight in rows]
    result = [q for q, _ in parts]
    remaining = total - sum(result)
    for i in sorted(range(len(rows)), key=lambda i: (-parts[i][1], i))[:remaining]:
        result[i] += 1
    return {key: units for (key, _), units in zip(rows, result)}
