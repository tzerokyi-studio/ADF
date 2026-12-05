"""Offline check of explicitly supplied Redis OSS Cluster script key identities."""
from binascii import crc_hqx


def slot(key):
    """Exact binary key, first nonempty brace pair per Redis Cluster spec."""
    start = key.find(b'{')
    end = key.find(b'}', start + 1) if start >= 0 else -1
    payload = key[start + 1:end] if start >= 0 and end > start + 1 else key
    return crc_hqx(payload, 0) % 16384


def assess(declared, touched, *, complete):
    """One ordinary script invocation; caller attests complete key observations."""
    def unknown(reason):
        return {'status': 'UNKNOWN', 'reason': reason}

    if type(complete) is not bool or not complete:
        return unknown('complete key inventory required')
    for keys in (declared, touched):
        if (type(keys) is not list or len(keys) > 1024
                or any(type(k) is not bytes or len(k) > 65536 for k in keys)):
            return unknown('unsupported key inventory')
    if not declared and not touched:
        return unknown('keyless invocation outside scope')
    declared_set = set(declared)
    undeclared = [i for i, k in enumerate(touched) if k not in declared_set]
    slots = sorted({slot(k) for k in declared + touched})
    return {'status': 'FAIL' if undeclared or len(slots) > 1 else 'PASS',
            'slots': slots, 'undeclared_positions': undeclared}
