"""Bounded read-only delta for provider-supplied immutable tree manifests."""
import hashlib
import json
import re

MAX_OBJECT = 8 * 1024 * 1024
MAX_TOTAL = 32 * 1024 * 1024
MAX_READS = 4096
MAX_ENTRIES = 100000
MAX_DEPTH = 128


def _digest(value):
    if type(value) is not str or not re.fullmatch(r'[0-9a-f]{64}', value):
        raise ValueError('invalid SHA-256 identity')
    return value


def encode_manifest(rows):
    if not isinstance(rows, (tuple, list)) or len(rows) > MAX_ENTRIES:
        raise ValueError('bounded manifest rows required')
    result = []
    names = set()
    for row in rows:
        if not isinstance(row, (tuple, list)) or len(row) != 4:
            raise ValueError('invalid manifest row')
        name, kind, mode, digest = row
        if (type(name) is not str or name in ('', '.', '..') or len(name) > 4096
                or '/' in name or '\\' in name or '\0' in name or name in names):
            raise ValueError('invalid or duplicate entry name')
        if kind not in ('file','directory','symlink'):
            raise ValueError('unsupported entry kind')
        if kind == 'symlink':
            if mode is not None:
                raise ValueError('symlink mode must be null')
        elif type(mode) is not int or not 0 <= mode <= 0o7777:
            raise ValueError('invalid mode')
        names.add(name)
        result.append([name, kind, mode, _digest(digest)])
    raw = json.dumps(sorted(result,key=lambda r:r[0]), ensure_ascii=True,
                     separators=(',', ':')).encode('ascii')
    if len(raw) > MAX_OBJECT:
        raise ValueError('manifest byte limit')
    return raw


def compare_trees(before, after, read_manifest):
    """Changed branches only. Caller owns root trust/completeness."""
    _digest(before)
    _digest(after)
    cache = {}
    missing, unexpected, changed = [], [], []
    total = compared = 0

    def fetch(digest):
        nonlocal total
        if digest not in cache:
            if len(cache) >= MAX_READS:
                raise ValueError('manifest read limit')
            raw = read_manifest(digest)
            if type(raw) is not bytes or len(raw) > MAX_OBJECT:
                raise ValueError('invalid manifest bytes')
            total += len(raw)
            if total > MAX_TOTAL or hashlib.sha256(raw).hexdigest() != digest:
                raise ValueError('manifest budget or digest mismatch')
            rows = json.loads(raw)
            if encode_manifest(rows) != raw:
                raise ValueError('noncanonical manifest')
            cache[digest] = {name:(kind,mode,oid) for name,kind,mode,oid in rows}
        return cache[digest]

    def charge(depth, n):
        nonlocal compared
        compared += n
        if depth > MAX_DEPTH or compared > MAX_ENTRIES:
            raise ValueError('tree comparison limit')

    def path(prefix, name):
        return prefix + '/' + name if prefix else name

    def enumerate_side(oid, prefix, depth, out):
        charge(depth,0)
        rows = fetch(oid)
        charge(depth,len(rows))
        for name,(kind,_,child) in rows.items():
            p = path(prefix,name)
            out.append(p)
            if kind == 'directory':
                enumerate_side(child,p,depth+1,out)

    def walk(a,b,prefix,depth):
        if a == b:
            return
        charge(depth,0)
        left,right = fetch(a),fetch(b)
        keys = left.keys() | right.keys()
        charge(depth,len(keys))
        for name in sorted(keys):
            p = path(prefix,name)
            x,y = left.get(name),right.get(name)
            if x == y:
                continue
            if x is None:
                unexpected.append(p)
                if y[0] == 'directory':
                    enumerate_side(y[2],p,depth+1,unexpected)
            elif y is None:
                missing.append(p)
                if x[0] == 'directory':
                    enumerate_side(x[2],p,depth+1,missing)
            elif x[0] == y[0] == 'directory':
                if x[1] != y[1]:
                    changed.append(p)
                walk(x[2],y[2],p,depth+1)
            else:
                changed.append(p)
                if x[0] == 'directory':
                    enumerate_side(x[2],p,depth+1,missing)
                if y[0] == 'directory':
                    enumerate_side(y[2],p,depth+1,unexpected)

    walk(before,after,'',0)
    return dict(base=before,revision=after,missing=sorted(missing),
                unexpected=sorted(unexpected),changed=sorted(changed),
                changed_paths=sorted(missing+unexpected+changed),
                manifest_reads=len(cache),compared_entries=compared,
                fetched_bytes=total,observation_kind='immutable-manifest@1',
                change_set_complete=True)
