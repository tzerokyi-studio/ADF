#!/usr/bin/env python3
"""Bounded read-only Git observations of a trusted local checkout."""
import argparse
from datetime import datetime
import json
import re
import subprocess

from git_delta import git_reader

OID = re.compile(r'(?:[0-9a-f]{40}|[0-9a-f]{64})\Z')
LIMIT = 100


def count(value):
    if type(value) is not int or not 1 <= value <= LIMIT:
        raise ValueError('limit must be 1..100')
    return value


def open_repo(repo):
    root, git = git_reader(repo, timeout=15)
    config = git('config', '--null', '--list').lower()
    for entry in config.split(b'\0'):
        key = entry.split(b'\n', 1)[0]
        if (key == b'extensions.partialclone' or
                (key.startswith(b'remote.') and
                 key.endswith((b'.promisor', b'.partialclonefilter')))):
            raise ValueError('partial clone outside local observation scope')
    return root, git


def resolve(git, ref):
    if not isinstance(ref, str) or not (
            ref == 'HEAD' or OID.fullmatch(ref) or
            ref.startswith(('refs/heads/', 'refs/remotes/', 'refs/tags/'))):
        raise ValueError('use HEAD, full branch/tag ref or exact commit ID')
    if ref != 'HEAD' and not OID.fullmatch(ref):
        git('check-ref-format', ref)
    oid = git('rev-parse', '--verify', '--end-of-options', ref + '^{commit}').decode().strip()
    if not OID.fullmatch(oid):
        raise ValueError('invalid resolved commit')
    return oid


def iso(value):
    if value is None:
        return None
    parsed = datetime.fromisoformat(value.replace('Z', '+00:00'))
    if parsed.tzinfo is None:
        raise ValueError('date must include timezone')
    return parsed


def path_arg(path):
    if path is None:
        return []
    if (not isinstance(path, str) or not path or '\0' in path or
            path.startswith('/') or any(p in ('', '.', '..') for p in path.split('/'))):
        raise ValueError('expected literal repository-relative path')
    return [path]


def limited(rows, limit):
    return {'items': rows[:limit], 'has_more': len(rows) > limit}


def history(repo, ref='HEAD', limit=10, since=None, until=None, path=None):
    limit = count(limit)
    start, end = iso(since), iso(until)
    if start and end and start > end:
        raise ValueError('inverted date interval')
    root, git = open_repo(repo)
    revision = resolve(git, ref)
    shallow = git('rev-parse', '--is-shallow-repository').strip() == b'true'
    args = ['log', '-z', '--no-show-signature', '--no-notes', '--no-decorate',
            '--no-patch', '--format=%H%x00%P%x00%an%x00%aI%x00%cI%x00%B',
            f'--max-count={limit + 1}']
    if start:
        args.append('--since-as-filter=' + start.isoformat())
    if end:
        args.append('--until=' + end.isoformat())
    raw = git(*args, revision, '--', *path_arg(path))
    fields = raw.decode('utf-8', errors='replace').split('\0')
    if fields[-1] != '':
        raise ValueError('unterminated history output')
    fields.pop()
    if len(fields) % 6:
        raise ValueError('invalid history output')
    rows = []
    for i in range(0, len(fields), 6):
        oid, parents, author, authored, committed, message = fields[i:i+6]
        if not OID.fullmatch(oid) or any(not OID.fullmatch(p) for p in parents.split()):
            raise ValueError('invalid commit identity')
        rows.append(dict(sha=oid, parents=parents.split(), author=author,
                         authored_at=authored, committed_at=committed,
                         message=message.rstrip('\n')))
    return dict(repository=str(root), ref=ref, revision=revision,
                shallow=shallow, path=path, since=since, until=until,
                **limited(rows, limit))


def status(repo, limit=100):
    limit = count(limit)
    root, git = open_repo(repo)
    revision = resolve(git, 'HEAD')
    branch = git('rev-parse', '--symbolic-full-name', 'HEAD').decode().strip()
    if branch == 'HEAD':
        branch = None
    flags = git('ls-files', '-v', '-z').split(b'\0')
    hidden = any(row[:1] == b'S' or row[:1].islower() for row in flags if row)
    def read():
        return git('status', '--porcelain=v1', '-z', '--untracked-files=all',
                   '--ignore-submodules=none', '--no-renames')
    raw = read()
    rows = []
    for row in raw.split(b'\0'):
        if not row:
            continue
        if len(row) < 4 or row[2:3] != b' ':
            raise ValueError('invalid status output')
        rows.append(dict(index=chr(row[0]), worktree=chr(row[1]),
                         path=row[3:].decode('utf-8', errors='surrogateescape')))
    if (resolve(git, 'HEAD') != revision or
            git('rev-parse', '--symbolic-full-name', 'HEAD').decode().strip() != (branch or 'HEAD') or
            git('ls-files', '-v', '-z').split(b'\0') != flags or read() != raw):
        raise ValueError('worktree changed during observation')
    return dict(repository=str(root), revision=revision, branch=branch,
                clean=False if rows else (None if hidden else True),
                hidden_index_entries=hidden, **limited(rows, limit))


def branches(repo, scope='all', limit=100, contains=None, not_contains=None):
    limit = count(limit)
    scopes = {'local': ['refs/heads/'], 'tracking': ['refs/remotes/'],
              'all': ['refs/heads/', 'refs/remotes/']}
    if scope not in scopes:
        raise ValueError('scope must be local, tracking or all')
    root, git = open_repo(repo)
    args = ['for-each-ref', '--sort=refname', f'--count={limit + 1}',
            '--format=%(refname)%00%(objectname)%00%(symref)']
    if contains is not None:
        args.append('--contains=' + resolve(git, contains))
    if not_contains is not None:
        args.append('--no-contains=' + resolve(git, not_contains))
    raw = git(*args, *scopes[scope])
    if raw != git(*args, *scopes[scope]):
        raise ValueError('branch inventory changed during observation')
    rows = []
    for row in raw.decode('utf-8', errors='surrogateescape').split('\n'):
        if not row:
            continue
        ref, oid, symbolic = row.split('\0')
        if not OID.fullmatch(oid):
            raise ValueError('invalid branch identity')
        rows.append(dict(ref=ref, sha=oid, symbolic_target=symbolic or None))
    return dict(repository=str(root), scope=scope, contains=contains,
                not_contains=not_contains, **limited(rows, limit))


MAX_PATCH_BYTES = 1024 * 1024


def text_result(raw):
    if len(raw) > MAX_PATCH_BYTES:
        raise ValueError('text output exceeds limit')
    if b'\0' in raw:
        raise ValueError('binary output outside text scope')
    return raw.decode('utf-8')


def patch(repo, mode, base=None, target=None, path=None, context=3):
    if type(context) is not int or not 0 <= context <= 20:
        raise ValueError('context must be 0..20')
    root, git = open_repo(repo)
    revision = resolve(git, 'HEAD')
    args = ['diff', '--no-ext-diff', '--no-textconv', '--no-color',
            '--no-renames', '--ignore-submodules=all', f'--unified={context}']
    endpoints = []
    if mode in ('staged', 'unstaged') and base is None and target is None:
        if mode == 'staged':
            args.append('--cached')
    elif mode == 'worktree' and base is not None and target is None:
        endpoints = [resolve(git, base)]
    elif mode in ('range', 'merge-base') and base is not None and target is not None:
        endpoints = [resolve(git, base), resolve(git, target)]
        if mode == 'merge-base':
            bases = git('merge-base', '--all', *endpoints).decode().splitlines()
            if len(bases) != 1:
                raise ValueError('merge base ambiguous')
            endpoints[0] = bases[0]
    else:
        raise ValueError('invalid patch scope')
    args += endpoints + ['--'] + path_arg(path)
    raw = git(*args)
    if mode in ('staged', 'unstaged', 'worktree'):
        if resolve(git, 'HEAD') != revision or git(*args) != raw:
            raise ValueError('mutable patch changed during observation')
    return dict(repository=str(root), revision=revision, mode=mode,
                endpoints=endpoints, path=path, patch=text_result(raw))


def show(repo, ref='HEAD', path=None):
    root, git = open_repo(repo)
    revision = resolve(git, ref)
    if path is None:
        raw = git('show', '--no-color', '--no-ext-diff', '--no-textconv',
                  '--no-notes', '--no-show-signature', '--format=fuller',
                  '--diff-merges=first-parent', '--ignore-submodules=all',
                  revision, '--')
        return dict(repository=str(root), revision=revision, kind='commit',
                    text=text_result(raw))
    path_arg(path)
    rows = git('ls-tree', '-z', '--full-tree', revision, '--', path).split(b'\0')
    entries = [row for row in rows if row]
    if len(entries) != 1:
        raise ValueError('expected one exact tree entry')
    meta, name = entries[0].split(b'\t', 1)
    mode, kind, oid = meta.decode().split()
    if name.decode('utf-8') != path or not OID.fullmatch(oid):
        raise ValueError('ambiguous tree entry')
    if kind == 'blob' and mode in ('100644', '100755'):
        if int(git('cat-file', '-s', oid)) > MAX_PATCH_BYTES:
            raise ValueError('blob exceeds text limit')
        return dict(repository=str(root), revision=revision, kind=kind,
                    path=path, oid=oid, text=text_result(git('cat-file', 'blob', oid)))
    if kind == 'tree':
        raw = git('ls-tree', '-z', oid)
        if len(raw) > MAX_PATCH_BYTES:
            raise ValueError('tree exceeds output limit')
        items = []
        for row in raw.split(b'\0'):
            if row:
                meta, name = row.split(b'\t', 1)
                mode, entry_kind, entry_oid = meta.decode().split()
                items.append(dict(mode=mode, kind=entry_kind, oid=entry_oid,
                                  name=name.decode('utf-8', errors='surrogateescape')))
        return dict(repository=str(root), revision=revision, kind=kind,
                    path=path, oid=oid, items=items)
    raise ValueError('unsupported object type')


def remotes(repo, limit=100):
    limit = count(limit)
    root, git = open_repo(repo)
    raw = git('remote')
    if raw != git('remote'):
        raise ValueError('remote inventory changed')
    rows = [dict(name=n) for n in raw.decode('utf-8').split('\n') if n]
    return dict(repository=str(root), urls='withheld', **limited(rows, limit))


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--repo', required=True)
    sub = p.add_subparsers(dest='effect', required=True)
    h = sub.add_parser('history')
    h.add_argument('--ref', default='HEAD')
    h.add_argument('--limit', type=int, default=10)
    h.add_argument('--since')
    h.add_argument('--until')
    h.add_argument('--path')
    st = sub.add_parser('status')
    st.add_argument('--limit', type=int, default=100)
    b = sub.add_parser('branches')
    b.add_argument('--scope', choices=['local', 'tracking', 'all'], default='all')
    b.add_argument('--limit', type=int, default=100)
    b.add_argument('--contains')
    b.add_argument('--not-contains')
    d = sub.add_parser('patch')
    d.add_argument('--mode', required=True, choices=['staged', 'unstaged', 'worktree', 'range', 'merge-base'])
    d.add_argument('--base')
    d.add_argument('--target')
    d.add_argument('--path')
    d.add_argument('--context', type=int, default=3)
    sh = sub.add_parser('show')
    sh.add_argument('--ref', default='HEAD')
    sh.add_argument('--path')
    rm = sub.add_parser('remotes')
    rm.add_argument('--limit', type=int, default=100)
    args = vars(p.parse_args())
    effect = args.pop('effect')
    try:
        result = {'history': history, 'status': status, 'branches': branches,
                  'patch': patch, 'show': show, 'remotes': remotes}[effect](**args)
    except (ValueError, OSError, subprocess.SubprocessError, UnicodeError):
        print(json.dumps({'observation': 'UNKNOWN', 'effect': effect,
                          'reason': 'unsupported input or Git observation failed'}))
        return 3
    print(json.dumps({'observation': 'OBSERVED', 'effect': effect, **result}))
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
