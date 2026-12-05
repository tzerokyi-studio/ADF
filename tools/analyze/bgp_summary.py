"""Bounded observation of classic IPv4 BGP summary rows; no device I/O."""
import ipaddress
import re

_HEADER = 'Neighbor V AS MsgRcvd MsgSent TblVer InQ OutQ Up/Down State/PfxRcd'
_STATES = {'Idle', 'Connect', 'Active', 'OpenSent', 'OpenConfirm', 'Established', 'Idle (Admin)'}


def observe(text):
    """Parse one isolated header + rows block, not arbitrary CLI transcripts."""
    def unknown(reason):
        return {'status': 'UNKNOWN', 'reason': reason, 'rows': []}

    if not isinstance(text, str) or len(text) > 65536:
        return unknown('unsupported input')
    lines = [line.strip() for line in text.splitlines() if line.strip()]
    if not lines or ' '.join(lines[0].split()) != _HEADER:
        return unknown('missing supported header')
    rows, seen = [], set()
    for line in lines[1:]:
        fields = line.split(maxsplit=9)
        if len(fields) != 10 or any(not re.fullmatch(r'[0-9]{1,10}', v) for v in fields[1:8]):
            return unknown('unsupported row')
        try:
            peer = str(ipaddress.IPv4Address(fields[0]))
        except ValueError:
            return unknown('unsupported peer')
        version, asn = map(int, fields[1:3])
        if peer in seen or version != 4 or not 1 <= asn <= 4294967295:
            return unknown('duplicate peer or unsupported version/ASN')
        seen.add(peer)
        tail = fields[9]
        if re.fullmatch(r'[0-9]{1,10}', tail) and int(tail) <= 4294967295:
            state, count = 'Established', int(tail)
        elif tail in _STATES:
            state, count = tail, None
        else:
            return unknown('unsupported state or count')
        rows.append({'neighbor': peer, 'remote_as': asn, 'state': state,
                     'prefixes_received': count, 'uptime': fields[8]})
    return {'status': 'PASS', 'rows': rows}
