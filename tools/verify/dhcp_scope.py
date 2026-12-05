"""Verify disjoint address allocation for one explicit IPv4 LAN scope."""
from ipaddress import IPv4Address, IPv4Network


def assess(subnet, pools, fixed):
    """Pools are inclusive [start, end] pairs; fixed maps owner IDs to IPs.

    Fixed addresses must be excluded from every dynamic pool by this contract.
    No inference about reservations supported inside pools by particular servers.
    """
    def unknown(reason):
        return {'status': 'UNKNOWN', 'reason': reason}

    try:
        if type(subnet) is not str or type(pools) is not list or type(fixed) is not dict:
            raise ValueError('invalid input shape')
        if len(pools) > 256 or len(fixed) > 4096:
            raise ValueError('input exceeds scope')
        net = IPv4Network(subnet, strict=True)
        if net.prefixlen > 30:
            raise ValueError('unsupported LAN prefix')
        lo, hi = int(net.network_address) + 1, int(net.broadcast_address) - 1

        def address(value):
            if type(value) is not str:
                raise ValueError('address must be text')
            return int(IPv4Address(value))

        ranges = []
        for pair in pools:
            if type(pair) is not list or len(pair) != 2:
                raise ValueError('invalid pool')
            start, end = map(address, pair)
            if start > end:
                raise ValueError('reversed pool')
            ranges.append((start, end))
        addresses = {}
        for owner, value in fixed.items():
            if type(owner) is not str or not owner.strip():
                raise ValueError('invalid owner')
            addresses[owner] = address(value)
    except ValueError as exc:
        return unknown(str(exc))

    findings = []
    for i, (start, end) in enumerate(ranges):
        if start < lo or end > hi:
            findings.append({'kind': 'pool-outside-host-range', 'pool': i})
        for j in range(i):
            a, b = ranges[j]
            if max(start, a) <= min(end, b):
                findings.append({'kind': 'pool-overlap', 'pools': [j, i]})
    owners_by_ip = {}
    for owner, ip in sorted(addresses.items()):
        if not lo <= ip <= hi:
            findings.append({'kind': 'fixed-outside-host-range', 'owner': owner})
        owners_by_ip.setdefault(ip, []).append(owner)
        for i, (start, end) in enumerate(ranges):
            if start <= ip <= end:
                findings.append({'kind': 'fixed-in-pool', 'owner': owner, 'pool': i})
    for ip, owners in sorted(owners_by_ip.items()):
        if len(owners) > 1:
            findings.append({'kind': 'fixed-collision', 'ip': str(IPv4Address(ip)), 'owners': owners})
    return {'status': 'FAIL' if findings else 'PASS', 'findings': findings}
