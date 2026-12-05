"""Check a supplied two-ended Ethernet link VLAN mapping, without device I/O."""


def assess(left, right):
    """Each end: {'tagged': [VLAN IDs], 'untagged': VLAN ID or None}.

    The projection assumes symmetric ingress/egress and no VLAN translation.
    None means explicitly no untagged traffic, never unknown configuration.
    """
    def valid_id(value):
        return type(value) is int and 1 <= value <= 4094

    def parse(end):
        if not isinstance(end, dict) or set(end) != {'tagged', 'untagged'}:
            raise ValueError('incomplete endpoint')
        tagged, native = end['tagged'], end['untagged']
        if not isinstance(tagged, list) or len(tagged) > 4094 or not all(map(valid_id, tagged)):
            raise ValueError('invalid tagged VLANs')
        if len(set(tagged)) != len(tagged) or (native is not None and not valid_id(native)):
            raise ValueError('invalid native VLAN or duplicate tagged VLAN')
        if native in tagged:
            raise ValueError('asymmetric native/tagged behavior unsupported')
        return set(tagged), native

    try:
        lt, ln = parse(left)
        rt, rn = parse(right)
    except ValueError as exc:
        return {'status': 'UNKNOWN', 'reason': str(exc)}
    mismatches = []
    for vlan in sorted(lt - rt):
        mismatches.append({'kind': 'tagged-unmatched', 'from': 'left', 'vlan': vlan})
    for vlan in sorted(rt - lt):
        mismatches.append({'kind': 'tagged-unmatched', 'from': 'right', 'vlan': vlan})
    if ln != rn:
        mismatches.append({'kind': 'untagged-mismatch', 'left': ln, 'right': rn})
    shared = sorted(lt & rt)
    if ln is not None and ln == rn:
        shared = sorted([*shared, ln])
    return {'status': 'FAIL' if mismatches else 'PASS', 'shared_vlans': shared,
            'mismatches': mismatches}
