"""Finite ordered page-trace comparison, not a live cursor or snapshotter."""
from collections import Counter


def compare_pages(expected, pages):
    if not isinstance(expected, (list, tuple)) or any(type(x) is not str or not x for x in expected):
        raise ValueError('expected ordered string IDs required')
    if len(set(expected)) != len(expected):
        raise ValueError('expected IDs must be unique')
    if not isinstance(pages, (list, tuple)):
        raise ValueError('ordered page observations required')
    cursor = None
    requested = set()
    delivered = []
    terminal = False
    for page in pages:
        if not isinstance(page, (list, tuple)) or len(page) != 3:
            raise ValueError('page must be (requested cursor, next cursor, IDs)')
        request, following, items = page
        if any(x is not None and (type(x) is not str or not x) for x in (request, following)):
            raise ValueError('cursor must be None or nonempty string')
        if not isinstance(items, (list, tuple)) or any(type(x) is not str or not x for x in items):
            raise ValueError('page IDs required')
        if terminal or request != cursor or request in requested:
            raise ValueError('discontinuous or repeated request')
        requested.add(request)
        if following is not None and following in requested:
            raise ValueError('cursor cycle')
        delivered.extend(items)
        cursor = following
        terminal = following is None
    counts = Counter(delivered)
    wanted = set(expected)
    shared = [x for x in delivered if x in wanted]
    first_seen = list(dict.fromkeys(shared))
    return {
        'terminal': terminal,
        'next_cursor': cursor,
        'missing': [x for x in expected if x not in counts],
        'unexpected': sorted(set(counts) - wanted),
        'duplicates': sorted(k for k, n in counts.items() if n > 1),
        'order_matches': first_seen == [x for x in expected if x in counts],
        'exact': terminal and delivered == list(expected),
    }
