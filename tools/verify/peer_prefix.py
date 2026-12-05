"""Resolve a finite destination-prefix scope under supplied longest-prefix peer ownership."""
from ipaddress import ip_network


def assess(target, expected_peer, entries):
    """entries: list of [strict CIDR, peer ID]; no host route or tunnel evidence."""
    def unknown(reason):
        return {'status': 'UNKNOWN', 'reason': reason}

    try:
        if (type(target) is not str or type(expected_peer) is not str or not expected_peer.strip()
                or type(entries) is not list or len(entries) > 256):
            raise ValueError('unsupported input')
        scope = ip_network(target, strict=True)
        start, end = int(scope.network_address), int(scope.broadcast_address) + 1
        points, rules, owners = {start, end}, [], {}
        for row in entries:
            if (type(row) is not list or len(row) != 2 or type(row[0]) is not str
                    or type(row[1]) is not str or not row[1].strip()):
                raise ValueError('invalid prefix or peer')
            net, peer = ip_network(row[0], strict=True), row[1]
            if net in owners and owners[net] != peer:
                raise ValueError('conflicting identical prefix ownership')
            owners[net] = peer
            if net.version != scope.version or not net.overlaps(scope):
                continue
            lo = max(start, int(net.network_address))
            hi = min(end, int(net.broadcast_address) + 1)
            points.update((lo, hi))
            rules.append((lo, hi, net.prefixlen, peer))
    except ValueError as exc:
        return unknown(str(exc))

    counts, uncovered = {}, 0
    cuts = sorted(points)
    for lo, hi in zip(cuts, cuts[1:]):
        matching = [rule for rule in rules if rule[0] <= lo < rule[1]]
        if not matching:
            uncovered += hi - lo
            continue
        peer = max(matching, key=lambda rule: rule[2])[3]
        counts[peer] = counts.get(peer, 0) + hi - lo
    return {'status': 'PASS' if counts.get(expected_peer, 0) == end - start else 'FAIL',
            'total': end - start, 'uncovered': uncovered, 'by_peer': dict(sorted(counts.items()))}
