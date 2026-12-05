"""Resolve declared container mount ownership by path-component precedence."""


def assess(mounts, queries, *, complete):
    def unknown(reason):
        return {'status': 'UNKNOWN', 'reason': reason}

    def path(value):
        if type(value) is not str or not value.startswith('/') or '\x00' in value:
            raise ValueError('invalid absolute path')
        if value == '/':
            return ()
        parts = tuple(value[1:].split('/'))
        if any(p in ('', '.', '..') for p in parts):
            raise ValueError('noncanonical path')
        return parts

    if complete is not True or type(mounts) is not list or type(queries) is not list:
        return unknown('complete declared mount inventory required')
    if len(mounts) > 1024 or len(queries) > 4096:
        return unknown('input exceeds scope')
    try:
        owners = {}
        ids = set()
        for row in mounts:
            if type(row) is not list or len(row) != 3:
                raise ValueError('invalid mount')
            target, ident, writable = row
            key = path(target)
            if key in owners or type(ident) is not str or not ident.strip() or ident in ids or type(writable) is not bool:
                raise ValueError('ambiguous mount identity or mode')
            owners[key] = (ident, writable)
            ids.add(ident)
        if () not in owners:
            raise ValueError('root backing not declared')
        results = []
        for row in queries:
            if type(row) is not list or len(row) != 3 or type(row[1]) is not str or not row[1].strip() or type(row[2]) is not bool:
                raise ValueError('invalid query')
            target, expected, needs_write = row
            key = path(target)
            actual, writable = next(owners[key[:n]] for n in range(len(key), -1, -1) if key[:n] in owners)
            results.append({'owner': actual, 'writable': writable,
                            'matches': actual == expected and (not needs_write or writable)})
    except ValueError as exc:
        return unknown(str(exc))
    return {'status': 'PASS' if all(r['matches'] for r in results) else 'FAIL', 'results': results}
