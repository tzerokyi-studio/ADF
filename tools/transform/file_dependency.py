"""Explicit local dependency projections for the observed-byte broker.

Trusted stable tree only. Not a sandbox, filesystem trace or snapshot.
"""
import os
from pathlib import Path
import stat
import struct
from collections import deque

_LIMIT = 8 * 1024 * 1024
_MAX_NAMES = 65536


def read_dependency(root, identity):
    if type(identity) is not str:
        raise ValueError('expected typed dependency identity')
    kind, sep, relative = identity.partition(':')
    parts = relative.split('/')
    if (not sep or kind not in ('exists', 'file', 'names', 'link', 'follow-file')
            or not relative or any(p in ('', '.', '..') for p in parts)
            or '\0' in relative or '\\' in relative):
        raise ValueError('noncanonical dependency identity')
    root = Path(root)
    if not stat.S_ISDIR(root.lstat().st_mode):
        raise OSError('trusted root must be a directory')
    if kind == 'follow-file':
        final, links = resolve_file_links(root, relative)
        fields = [os.fsencode(final), *(item for pair in links for item in pair)]
        data = read_dependency(root, 'file:' + final)
        if data is None:
            raise OSError('resolved file unavailable')
        encoded = struct.pack('>I', len(fields)) + b''.join(
            struct.pack('>I', len(x)) + x for x in fields)
        if len(encoded) + len(data) > _LIMIT:
            raise OSError('followed projection limit')
        return encoded + data
    path = root
    for index, part in enumerate(parts):
        path = path / part
        try:
            info = path.lstat()
        except FileNotFoundError:
            return None
        if index < len(parts) - 1 and not stat.S_ISDIR(info.st_mode):
            raise OSError('non-directory or symlink ancestor')
    mode = info.st_mode
    if not (stat.S_ISREG(mode) or stat.S_ISDIR(mode) or stat.S_ISLNK(mode)):
        raise OSError('unsupported filesystem entry')
    if kind == 'exists':
        return b'present'
    if kind == 'file' and stat.S_ISREG(mode):
        if info.st_size > _LIMIT:
            raise OSError('file projection limit')
        with path.open('rb') as handle:
            data = handle.read(_LIMIT + 1)
        if len(data) > _LIMIT:
            raise OSError('file projection limit')
        return stat.S_IMODE(mode).to_bytes(4, 'big') + data
    if kind == 'link' and stat.S_ISLNK(mode):
        data = os.fsencode(os.readlink(path))
        if len(data) > _LIMIT:
            raise OSError('link projection limit')
        return data
    if kind == 'names' and stat.S_ISDIR(mode):
        names = []
        size = 0
        with os.scandir(path) as entries:
            for entry in entries:
                name = os.fsencode(entry.name)
                size += len(name) + 1
                if len(names) >= _MAX_NAMES or size > _LIMIT:
                    raise OSError('directory projection limit')
                names.append(name)
        return b'\0'.join(sorted(names))
    raise OSError('dependency projection type mismatch')


def resolve_file_links(root, relative):
    """Resolve a regular file through bounded relative links in a trusted tree.

    Return canonical relative file path and ordered (raw path, raw target)
    pairs. No external reads, absolute targets, missing-result inference,
    race protection or permission grant. Root ancestors are trusted.
    """
    if (type(relative) is not str or not relative or len(relative) > 4096
            or '\0' in relative or '\\' in relative
            or any(p in ('', '.', '..') for p in relative.split('/'))):
        raise ValueError('noncanonical followed dependency identity')
    root = Path(root)
    if not stat.S_ISDIR(root.lstat().st_mode):
        raise OSError('trusted root must be a directory')
    pending = deque(relative.split('/'))
    resolved = []
    links = []
    work = 0
    while pending:
        work += 1
        if work > 4096:
            raise OSError('link resolution work limit')
        part = pending.popleft()
        if part == '.':
            continue
        if part == '..':
            if not resolved:
                raise OSError('link target escapes root')
            resolved.pop()
            continue
        path = root.joinpath(*resolved, part)
        info = path.lstat()
        if stat.S_ISLNK(info.st_mode):
            if len(links) >= 40:
                raise OSError('link traversal limit')
            target = os.readlink(path)
            if (not target or target.startswith('/') or '\\' in target
                    or len(os.fsencode(target)) > 4096):
                raise OSError('unsupported link target')
            links.append((os.fsencode('/'.join([*resolved, part])), os.fsencode(target)))
            components = target.split('/')
            if any(not x for x in components):
                raise OSError('ambiguous link target separators')
            pending.extendleft(reversed(components))
            if len(pending) > 4096:
                raise OSError('link resolution work limit')
        else:
            if pending and not stat.S_ISDIR(info.st_mode):
                raise OSError('non-directory link ancestor')
            if not pending and not stat.S_ISREG(info.st_mode):
                raise OSError('followed dependency must be regular file')
            resolved.append(part)
            if len('/'.join(resolved)) > 4096:
                raise OSError('resolved path limit')
    if not resolved or not stat.S_ISREG(root.joinpath(*resolved).lstat().st_mode):
        raise OSError('followed dependency must be regular file')
    return '/'.join(resolved), tuple(links)


def prefetch_candidates(rows, *, complete):
    """Read-only clean immutable object selection from a finite typed inventory.

    Rows: (relative path, kind, excluded, dirty, object identity).
    Directory rows carry exclusion only; leaves carry dirty and identity.
    Unknown directory exclusion blocks its subtree. No reads or fetching.
    """
    if type(complete) is not bool or not isinstance(rows,(list,tuple)) or len(rows)>100000:
        raise ValueError('bounded inventory and explicit completeness required')
    tree={}
    for row in rows:
        if not isinstance(row,(list,tuple)) or len(row)!=5:
            raise ValueError('invalid inventory row')
        path,kind,excluded,dirty,identity=row
        if (type(path) is not str or not path or len(path)>4096 or '\0' in path
                or '\\' in path or any(p in ('','.','..') for p in path.split('/'))
                or path in tree or kind not in ('directory','file','symlink')
                or (excluded is not None and type(excluded) is not bool)
                or (dirty is not None and type(dirty) is not bool)
                or (identity is not None and (type(identity) is not str or not identity
                    or len(identity)>4096 or '\0' in identity))):
            raise ValueError('invalid or duplicate inventory entry')
        if (kind=='directory' and (dirty is not None or identity is not None)
                or kind!='directory' and excluded is not None):
            raise ValueError('invalid kind-specific observation')
        tree[path]=(kind,excluded,dirty,identity)
    blocked=set()
    unknown=[]
    selected=[]
    seen=set()
    for path,(kind,excluded,dirty,identity) in sorted(tree.items()):
        parent=path.rpartition('/')[0]
        if parent and (parent not in tree or tree[parent][0]!='directory'):
            raise ValueError('missing or non-directory parent')
        if parent in blocked:
            blocked.add(path)
            continue
        if kind=='directory':
            if excluded is not False:
                blocked.add(path)
                if excluded is None:
                    unknown.append(path)
        elif dirty is False and identity is not None:
            if identity not in seen:
                selected.append(identity)
                seen.add(identity)
        elif dirty is None or (dirty is False and identity is None):
            unknown.append(path)
    return dict(state='READY' if complete and not unknown else 'PARTIAL',
                objects=selected,unknown=unknown)
