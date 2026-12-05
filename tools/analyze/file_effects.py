"""Project surviving output paths from a complete normalized empty-tree journal.

Not raw access evidence, a filesystem mutator, or capture completeness proof.
"""
_KINDS = {'file', 'directory', 'symlink'}


def _path(p):
    if (type(p) is not str or not p or len(p) > 4096
            or '\0' in p or '\\' in p
            or any(x in ('', '.', '..') for x in p.split('/'))):
        raise ValueError('noncanonical output path')
    return p


def _within(path, root):
    return path == root or path.startswith(root + '/')


def surviving_outputs(events, *, complete):
    """Return sorted path/kind pairs, or UNKNOWN for incomplete coverage.

    Caller establishes an initially empty stable output namespace and
    normalized successful events, including subtree removal when applicable.
    Malformed or unsupported complete journals raise; no partial projection.
    """
    if type(complete) is not bool:
        raise ValueError('explicit coverage required')
    if not complete:
        return {'state': 'UNKNOWN', 'outputs': None}
    if not isinstance(events, (list, tuple)) or len(events) > 10000:
        raise ValueError('bounded ordered events required')
    tree = {}

    def parent(path):
        p = path.rpartition('/')[0]
        if p and tree.get(p) != 'directory':
            raise ValueError('unknown or non-directory parent')

    for event in events:
        if not isinstance(event, (list, tuple)) or len(event) != 3:
            raise ValueError('invalid output event')
        op, path, arg = event
        path = _path(path)
        parent(path)
        if op == 'add':
            if type(arg) is not str or arg not in _KINDS:
                raise ValueError('invalid output kind')
            old = tree.get(path)
            if old is not None and (old != arg or old == 'directory'):
                raise ValueError('ambiguous replacement')
            tree[path] = arg
        elif op == 'remove':
            if arg is not None or path not in tree:
                raise ValueError('unknown removal')
            for key in list(tree):
                if _within(key, path):
                    del tree[key]
        elif op == 'rename':
            target = _path(arg)
            parent(target)
            if path not in tree or _within(target, path) or _within(path, target):
                raise ValueError('unknown or overlapping rename')
            if target in tree and (tree[target] == 'directory' or tree[path] == 'directory'):
                raise ValueError('ambiguous directory replacement')
            moved = [(key, value) for key, value in tree.items() if _within(key, path)]
            for key, _ in moved:
                del tree[key]
            for key, value in moved:
                tree[target + key[len(path):]] = value
        else:
            raise ValueError('unknown output event')
    return {'state': 'PROJECTED', 'outputs': dict(sorted(tree.items()))}


def classify_build_access(direction, *, directory=False, modified=False,
                          declared=False, dependency=False, order_only=False,
                          response=False, depfile=False, auto_snapshot=False):
    """Classify one normalized observation; no alias or completeness inference.

    The flags express already established membership, not path discovery.
    Categories are diagnostics; never narrow the raw conflict footprint.
    """
    flags = (directory, modified, declared, dependency, order_only,
             response, depfile, auto_snapshot)
    if any(type(x) is not bool for x in flags):
        raise ValueError('explicit boolean access attributes required')
    if direction == 'read':
        if depfile:
            raise ValueError('depfile write role on read')
        if auto_snapshot:
            return 'auto-snapshot'
        if directory:
            return 'dir-modified' if modified else 'dir'
        if declared:
            return 'rsp' if response else 'input'
        if dependency:
            return 'dep'
        if order_only:
            return 'order-only'
        return 'hidden'
    if direction == 'write':
        if modified or dependency or order_only or response:
            raise ValueError('read attributes on write')
        if auto_snapshot:
            return 'auto-snapshot'
        if directory:
            return 'dir'
        if declared:
            return 'depfile' if depfile else 'target'
        return 'extra-write'
    raise ValueError('unknown direction')


def capture_footprint(reads, writes, *, finished, drained, dropped, errors):
    """Adapt an actual capture status to the existing observed-footprint shape."""
    if (type(finished) is not bool or type(drained) is not bool
            or type(dropped) is not int or dropped < 0
            or type(errors) is not int or errors < 0):
        raise ValueError('explicit capture completion and loss counts required')
    def names(values):
        if not isinstance(values, (list, tuple)) or len(values) > 100000:
            raise ValueError('bounded resource identities required')
        if any(type(x) is not str or not x or '\0' in x or len(x)>4096 for x in values):
            raise ValueError('invalid resource identity')
        return sorted(set(values))
    return dict(reads=names(reads), writes=names(writes),
                complete=finished and drained and dropped == 0 and errors == 0)


def input_origins(events, *, complete):
    """Distinguish prior input reads from reads of proven self-created data.

    replace means independently proven full replacement of a file; replace-tree
    means proven creation/replacement of a complete subtree, not merely mkdir
    on an existing directory. An ordinary write grants no such conclusion.
    Raw reads are preserved and the result never authorizes cache reuse.
    """
    if type(complete) is not bool or not isinstance(events,(list,tuple)) or len(events)>10000:
        raise ValueError('bounded journal and explicit completeness required')
    files=set()
    trees=set()
    external=set()
    internal=set()
    raw=set()
    for event in events:
        if not isinstance(event,(list,tuple)) or len(event)!=2:
            raise ValueError('invalid origin event')
        op,path=event
        path=_path(path)
        if op=='read':
            raw.add(path)
            if path in files or any(_within(path,p) for p in trees):
                internal.add(path)
            else:
                external.add(path)
        elif op in ('write','replace','replace-tree'):
            files={p for p in files if not (_within(p,path) or _within(path,p))}
            trees={p for p in trees if not (_within(p,path) or _within(path,p))}
            if op=='replace':
                files.add(path)
            elif op=='replace-tree':
                trees.add(path)
        else:
            raise ValueError('unknown origin event')
    return dict(raw_reads=sorted(raw),external_reads=sorted(external) if complete else None,
                self_reads=sorted(internal) if complete else None,
                state='PROJECTED' if complete else 'UNKNOWN')


def select_accesses(rows, *, paths, roles, directions, complete):
    """Select observed request/response access provenance, not a trace collector.

    Rows: request, response, direction, canonical path, role (None for delete).
    Path and role selectors are ORed; direction is a separate required filter.
    Keep positive matches on partial capture, but never certify absence.
    """
    def ident(x):
        return type(x) is str and 0 < len(x) <= 4096 and '\0' not in x
    def seq(x):
        return isinstance(x, (list, tuple)) and len(x) <= 100000
    if (type(complete) is not bool or not all(seq(x) for x in (rows,paths,roles,directions))
            or any(not ident(x) for x in roles) or not (paths or roles)
            or not directions or any(x not in ('read','write','delete') for x in directions)):
        raise ValueError('explicit bounded access query required')
    paths={_path(p) for p in paths}
    roles=set(roles)
    matches=[]
    for row in rows:
        if not isinstance(row,(list,tuple)) or len(row)!=5:
            raise ValueError('invalid access observation')
        req,resp,direction,path,role=row
        if (not ident(req) or not ident(resp) or direction not in ('read','write','delete')
                or (role is not None if direction=='delete' else not ident(role))):
            raise ValueError('invalid access observation identity')
        path=_path(path)
        if direction in directions and (path in paths or role in roles):
            matches.append((req,resp,direction,path,role))
    return dict(state='OBSERVED' if complete else 'UNKNOWN',matches=matches)


def triage_build_change(*, output_changed, input_added, input_removed,
                        changed_inputs, producer_changes, complete):
    """Classify a finite direct upstream association, never infer causality."""
    if (any(type(x) is not bool for x in (output_changed,input_added,input_removed,complete))
            or not isinstance(changed_inputs,(list,tuple)) or len(changed_inputs)>10000
            or type(producer_changes) is not dict or len(producer_changes)>10000
            or any(v is not None and type(v) is not bool for v in producer_changes.values())):
        raise ValueError('explicit build-delta scope required')
    inputs={_path(p) for p in changed_inputs}
    producers={_path(p):v for p,v in producer_changes.items()}
    if not set(producers)<=inputs:
        raise ValueError('producer evidence outside changed-input scope')
    associated=sorted(p for p in inputs if producers.get(p) is True)
    unassociated=sorted(p for p in inputs if producers.get(p) is False)
    unresolved=sorted(p for p in inputs if producers.get(p) is None)
    if not complete:
        state='UNKNOWN'
    elif not output_changed:
        state='NOT_CHANGED'
    elif input_added or input_removed or not inputs or unassociated:
        state='REVIEW'
    elif unresolved:
        state='UNKNOWN'
    else:
        state='UPSTREAM_ASSOCIATED'
    return dict(state=state,associated=associated,unassociated=unassociated,unresolved=unresolved)
