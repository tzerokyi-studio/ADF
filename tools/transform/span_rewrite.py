"""Apply disjoint byte-span edits against one immutable source observation."""
from hashlib import sha256


def rewrite(source, digest, edits):
    """Each edit is (ID, start, end, expected_bytes, replacement_bytes).

    Nonempty half-open source spans only. Return rewritten bytes and mapped
    output spans keyed by edit ID; no file writes or automatic rebasing.
    """
    if type(source) is not bytes or type(digest) is not str or sha256(source).hexdigest() != digest:
        raise ValueError('source identity mismatch')
    if not isinstance(edits, (list, tuple)):
        raise ValueError('invalid edits')
    checked, seen = [], set()
    for row in edits:
        if not isinstance(row, (list, tuple)) or len(row) != 5:
            raise ValueError('invalid edit')
        key, a, b, expected, replacement = row
        if (type(key) is not str or not key or key in seen
                or type(a) is not int or type(b) is not int
                or not 0 <= a < b <= len(source)
                or type(expected) is not bytes or type(replacement) is not bytes
                or source[a:b] != expected):
            raise ValueError('invalid or stale edit')
        seen.add(key)
        checked.append(row)
    pieces, spans = [], {}
    cursor = size = 0
    for key, a, b, _, replacement in sorted(checked, key=lambda row: row[1]):
        if a < cursor:
            raise ValueError('overlapping edits')
        gap = source[cursor:a]
        pieces.extend((gap, replacement))
        size += len(gap)
        spans[key] = (size, size + len(replacement))
        size += len(replacement)
        cursor = b
    pieces.append(source[cursor:])
    return b''.join(pieces), spans
