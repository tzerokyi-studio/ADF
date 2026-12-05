"""Exact finite cash path for caller-supplied, netted period boundaries."""


def project(opening, periods, *, floor=0):
    """Return balances and first breach; None flow makes later balances unknown.

    All values are integer minor units of one currency. Ordered period IDs must
    be unique; the caller supplies the complete horizon and actual flow basis.
    No within-period ordering, revenue recognition, or financing is inferred.
    """
    if type(opening) is not int or type(floor) is not int:
        raise ValueError('opening and floor must be integers')
    rows = list(periods)
    ids = set()
    for row in rows:
        key, incoming, outgoing = row
        if not isinstance(key, str) or not key or key in ids:
            raise ValueError('period identity')
        ids.add(key)
        for amount in (incoming, outgoing):
            if amount is not None and (type(amount) is not int or amount < 0):
                raise ValueError('invalid cash flow')
    balance = opening
    path = []
    minimum = opening
    first = {'kind': 'opening'} if opening < floor else None
    unknown = False
    for key, incoming, outgoing in rows:
        if balance is None or incoming is None or outgoing is None:
            balance = None
            unknown = True
        else:
            balance += incoming - outgoing
            minimum = min(minimum, balance)
            if first is None and balance < floor:
                first = {'kind': 'period', 'id': key}
        path.append((key, balance))
    return {'state': 'BREACH' if first is not None else 'UNKNOWN' if unknown else 'NO_BREACH',
            'first_breach': first, 'minimum_known_balance': minimum,
            'minimum_balance': None if unknown else minimum,
            'ending_balance': balance, 'path': path}
