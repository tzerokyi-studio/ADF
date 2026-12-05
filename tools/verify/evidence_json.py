"""Decode bounded JSON evidence at a CLI boundary; not an authenticity check."""
import hashlib
import json
import math
import re

MAX_BYTES = 32 * 1024 * 1024
MAX_DEPTH = 128


def unique_object(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError('duplicate JSON member')
        result[key] = value
    return result


def reject_constant(_):
    raise ValueError('nonfinite JSON number')


def finite_float(token):
    value = float(token)
    if not math.isfinite(value):
        raise ValueError('nonfinite JSON number')
    return value


def check_depth(value, depth=0):
    if isinstance(value, (dict, list)):
        if depth >= MAX_DEPTH:
            raise ValueError('JSON nesting limit exceeded')
        for child in value.values() if isinstance(value, dict) else value:
            check_depth(child, depth + 1)


def load_bytes(data):
    """Decode bounded immutable bytes using the same evidence reader."""
    try:
        if not isinstance(data, bytes) or len(data) > MAX_BYTES:
            raise ValueError('evidence exceeds byte limit')
        result = json.loads(data.decode('utf-8'), object_pairs_hook=unique_object,
                            parse_constant=reject_constant, parse_float=finite_float)
        check_depth(result)
        return result
    except (OSError, ValueError, RecursionError, OverflowError):
        raise ValueError('unusable JSON evidence') from None


def load(path):
    """Return parsed data; domain validation remains with the evidence owner."""
    try:
        with path.open('rb') as stream:
            return load_bytes(stream.read(MAX_BYTES + 1))
    except OSError:
        raise ValueError('unusable JSON evidence') from None


def nonempty_text(value):
    return isinstance(value, str) and bool(value.strip())


def hex_identity(value, lengths=(64,)):
    return isinstance(value, str) and len(value) in lengths and bool(re.fullmatch(r'[0-9a-f]+', value))


def bounded_integer(value, minimum=0):
    return type(value) is int and minimum <= value <= 2**53 - 1


def contract_hash(contract):
    return hashlib.sha256(json.dumps(contract, sort_keys=True, separators=(',', ':'),
                                     allow_nan=False).encode()).hexdigest()


def scoped_gate_rows(required, evidence, revision, scope):
    """Resolve already validated owner observations with exact revision/scope.
    Preserve evidence references and unresolved negative/conflicting observations.
    No authentication, expiry, or semantic coverage inference.
    """
    by_gate = {}
    for row in evidence:
        if row['revision'] == revision and row['scope'] == scope:
            by_gate.setdefault(row['gate'], []).append(row)
    result = []
    for gate in required:
        rows = by_gate.get(gate, [])
        states = {row['verdict'] for row in rows}
        verdict = 'FAIL' if 'FAIL' in states else 'PASS' if states == {'PASS'} else 'UNKNOWN'
        result.append({'gate': gate, 'verdict': verdict,
                       'sources': [row['source'] for row in rows]})
    return result
