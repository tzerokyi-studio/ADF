"""Offline reconciliation of independently expected gross receipts to a payout."""


def assess(expected, lines, observed_net, *, complete):
    """One currency, integer minor units, positive charges and nonnegative fees.

    Expected maps charge IDs to gross amounts. Lines are (unique line ID,
    charge ID, gross, fee); split settlements are supported. No reversals,
    FX, reserves or carryover. Caller establishes batch identity and scope.
    """
    def name(x):
        return isinstance(x, str) and bool(x)

    def amount(x):
        return type(x) is int and x >= 0

    unknown = {'verdict': 'UNKNOWN', 'issues': [], 'unresolved': ['invalid_scope']}
    if (not isinstance(expected, dict) or not expected
            or not all(name(k) and amount(v) and v > 0 for k, v in expected.items())
            or not isinstance(lines, (list, tuple)) or type(complete) is not bool
            or (observed_net is not None and not amount(observed_net))):
        return unknown
    totals = dict.fromkeys(expected, 0)
    seen, issues, unresolved = set(), [], []
    net = 0
    if not complete:
        unresolved.append('incomplete_batch')
    for row in lines:
        if (not isinstance(row, (list, tuple)) or len(row) != 4
                or not name(row[0]) or not name(row[1])
                or not amount(row[2]) or not amount(row[3]) or row[2] == 0):
            unresolved.append('invalid_line')
            continue
        identity, charge, gross, fee = row
        if identity in seen:
            issues.append((identity, 'duplicate_line'))
            continue
        seen.add(identity)
        if fee > gross:
            issues.append((identity, 'fee_exceeds_gross'))
        net += gross - fee
        if charge not in totals:
            issues.append((charge, 'unexpected_charge'))
        else:
            totals[charge] += gross
    for charge, total in totals.items():
        if total > expected[charge] or (not unresolved and total != expected[charge]):
            issues.append((charge, 'gross_mismatch'))
    if observed_net is None:
        unresolved.append('missing_payout')
    elif not unresolved and net != observed_net:
        issues.append(('batch', 'net_mismatch'))
    return {'verdict': 'FAIL' if issues else 'UNKNOWN' if unresolved else 'PASS',
            'issues': sorted(issues), 'unresolved': sorted(set(unresolved)),
            'gross_by_charge': totals, 'observed_line_net': net}
