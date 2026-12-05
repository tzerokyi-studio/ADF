"""Offline verification of a recorded, single-snapshot cursor traversal."""


def assess(pages, *, snapshot, expected_ids=None):
    """The provider contract must define opaque cursors, unique string IDs,
    a stable snapshot and None as both initial and terminal cursor.

    A completed cursor chain is not independent proof of inventory coverage.
    The caller owns collection/snapshot identity and observation provenance.
    """
    def token(x):
        return isinstance(x, str) and bool(x)

    def ids(x):
        return isinstance(x, (list, tuple)) and all(token(v) for v in x)

    if (not token(snapshot) or not isinstance(pages, (list, tuple))
            or (expected_ids is not None and
                (not ids(expected_ids) or len(set(expected_ids)) != len(expected_ids)))):
        return {'chain': 'UNKNOWN', 'coverage': 'UNKNOWN', 'invalid': True}
    seen_cursors, seen_ids = set(), set()
    duplicates, issues, unknown = set(), [], []
    cursor = None
    terminal = False
    for i, page in enumerate(pages):
        if (not isinstance(page, dict) or not {'request', 'next', 'snapshot', 'ids'} <= page.keys()
                or any(page[k] is not None and not token(page[k]) for k in ('request', 'next', 'snapshot'))
                or not ids(page['ids'])):
            unknown.append((i, 'malformed_page'))
            break
        if page['snapshot'] is None:
            unknown.append((i, 'snapshot_unobserved'))
        elif page['snapshot'] != snapshot:
            issues.append((i, 'snapshot_changed'))
        if terminal or page['request'] != cursor:
            issues.append((i, 'broken_chain'))
        if page['request'] in seen_cursors:
            issues.append((i, 'repeated_request'))
        seen_cursors.add(page['request'])
        for identity in page['ids']:
            if identity in seen_ids:
                duplicates.add(identity)
            seen_ids.add(identity)
        cursor = page['next']
        terminal = cursor is None
        if not terminal and cursor in seen_cursors:
            issues.append((i, 'cursor_cycle'))
    if not terminal:
        unknown.append((len(pages), 'terminal_not_observed'))
    chain = 'FAIL' if issues or duplicates else 'UNKNOWN' if unknown else 'PASS'
    missing, unexpected = None, None
    if expected_ids is not None and chain == 'PASS':
        expected = set(expected_ids)
        missing, unexpected = sorted(expected - seen_ids), sorted(seen_ids - expected)
        coverage = 'FAIL' if missing or unexpected else 'PASS'
    else:
        coverage = 'UNKNOWN'
    return {'chain': chain, 'coverage': coverage, 'issues': issues,
            'unknown': unknown, 'duplicates': sorted(duplicates),
            'observed_count': len(seen_ids), 'missing': missing,
            'unexpected': unexpected, 'invalid': False}
