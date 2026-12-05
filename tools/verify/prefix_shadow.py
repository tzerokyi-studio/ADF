"""Offline first-match audit of a single address-prefix policy."""
from ipaddress import ip_network


def assess(rules):
    """Ordered (id, canonical CIDR, allow/deny) rows; IPv4/IPv6 separate.

    No ports, interfaces, other match dimensions, jumps or runtime proof.
    Return exact address counts and effective earlier-rule intersections.
    """
    unknown = {'verdict': 'UNKNOWN', 'rules': []}
    if not isinstance(rules, (list, tuple)) or len(rules) > 256:
        return unknown
    parsed, seen = [], set()
    for row in rules:
        if not isinstance(row, (list, tuple)) or len(row) != 3:
            return unknown
        key, cidr, action = row
        if (not isinstance(key, str) or not key or key in seen
                or not isinstance(cidr, str) or '/' not in cidr
                or action not in ('allow', 'deny')):
            return unknown
        try:
            net = ip_network(cidr, strict=True)
        except ValueError:
            return unknown
        seen.add(key)
        parsed.append((key, net, action))
    winners = {4: [], 6: []}
    report = []
    for key, net, action in parsed:
        lo, hi = int(net.network_address), int(net.broadcast_address) + 1
        prior = winners[net.version]
        cursor, reachable, blocked = lo, [], []
        for start, end, owner, decision in prior:
            a, b = max(lo, start), min(hi, end)
            if a >= b:
                continue
            if cursor < a:
                reachable.append((cursor, a, key, action))
            blocked.append({'id': owner, 'count': b - a, 'opposite': decision != action})
            cursor = b
        if cursor < hi:
            reachable.append((cursor, hi, key, action))
        count = sum(b - a for a, b, _, _ in reachable)
        report.append({'id': key, 'reachable': count, 'total': hi - lo,
                       'state': 'SHADOWED' if not count else
                       'CLEAR' if count == hi - lo else 'PARTIAL',
                       'earlier': blocked})
        winners[net.version] = sorted(prior + reachable)
    return {'verdict': 'PASS', 'rules': report}
