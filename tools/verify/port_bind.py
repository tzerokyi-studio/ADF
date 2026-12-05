"""Check supplied exclusive IPv4 bind requests in one network namespace."""
from ipaddress import IPv4Address


def assess(bindings, *, complete):
    if complete is not True or type(bindings) is not list or len(bindings) > 1024:
        return {'status': 'UNKNOWN', 'reason': 'complete bounded inventory required'}
    seen, parsed, conflicts = set(), [], []
    try:
        for row in bindings:
            if type(row) is not list or len(row) != 4:
                raise ValueError('invalid binding')
            ident, protocol, address, port = row
            if (type(ident) is not str or not ident.strip() or ident in seen
                    or protocol not in ('tcp', 'udp') or type(address) is not str
                    or type(port) is not int or not 1 <= port <= 65535):
                raise ValueError('invalid binding identity or endpoint')
            ip = IPv4Address(address)
            if ip.is_multicast or ip == IPv4Address('255.255.255.255'):
                raise ValueError('unsupported address class')
            seen.add(ident)
            for other, proto, addr, p in parsed:
                if protocol == proto and port == p and (ip == addr or int(ip) == 0 or int(addr) == 0):
                    conflicts.append([other, ident])
            parsed.append((ident, protocol, ip, port))
    except ValueError as exc:
        return {'status': 'UNKNOWN', 'reason': str(exc)}
    return {'status': 'FAIL' if conflicts else 'PASS', 'conflicts': conflicts}
