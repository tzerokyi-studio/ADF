#!/usr/bin/env python3
"""Observe committed changes or bounded text worktree changes in trusted Git."""
import argparse
from dataclasses import dataclass
from difflib import SequenceMatcher
import hashlib
import json
import os
from pathlib import Path
import re
import stat
import subprocess
from typing import Literal

MAX_TEXT_BYTES = 1024 * 1024
MAX_TEXT_LINES = 20000


@dataclass(frozen=True, slots=True)
class ChangeObservation:
    """Complete path observation, not policy, permission or gate evidence."""

    base: str
    revision: str
    changed_paths: tuple[str, ...]
    kind: Literal['git', 'file-snapshot'] = 'git'

    def __post_init__(self):
        if self.kind not in ('git', 'file-snapshot'):
            raise ValueError('unsupported change observation kind')
        pattern = r'[0-9a-f]{64}' if self.kind == 'file-snapshot' else r'[0-9a-f]{40}|[0-9a-f]{64}'
        if any(not isinstance(oid, str) or not re.fullmatch(pattern, oid)
               for oid in (self.base, self.revision)):
            raise ValueError('exact observation identities required')
        if not isinstance(self.changed_paths, tuple) or any(
                not isinstance(path, str) or not path or '\0' in path
                for path in self.changed_paths):
            raise ValueError('invalid observed paths')

    def record(self):
        result = {'base': self.base, 'revision': self.revision,
                  'changed_paths': list(self.changed_paths), 'change_set_complete': True}
        if self.kind == 'file-snapshot':
            result.update(observation_kind=self.kind,
                          boundary='supplied complete stable file trees; excludes root .git, not proof of historical ancestry')
        return result


def git_reader(repo, *, timeout=None):
    env = {key: value for key, value in os.environ.items()
           if not key.upper().startswith('GIT_')}

    def run(directory, *args):
        return subprocess.run(
            ['git', '--no-replace-objects', '--no-optional-locks', '--literal-pathspecs', '-C', os.fspath(directory),
             '-c', 'core.fsmonitor=false', '-c', 'core.untrackedCache=false', *args],
            env=env, check=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=timeout,
        ).stdout

    root = Path(os.fsdecode(run(repo, 'rev-parse', '--show-toplevel').rstrip(b'\n')))
    return root, lambda *args: run(root, *args)


def validate_range(git, base, revision):
    for oid in (base, revision):
        if not isinstance(oid, str) or not re.fullmatch(r'[0-9a-f]{40}|[0-9a-f]{64}', oid):
            raise ValueError('exact base and target commit IDs required')
        if git('rev-parse', '--verify', oid + '^{commit}').decode().strip() != oid:
            raise ValueError('expected commit ID, not tag or other object')
    git('merge-base', '--is-ancestor', base, revision)


def check_index(git, revision):
    if git('rev-parse', 'HEAD').decode().strip() != revision:
        raise ValueError('HEAD differs from target revision')
    if any(row[:1] == b'S' or row[:1].islower()
           for row in git('ls-files', '-v', '-z').split(b'\0') if row):
        raise ValueError('hidden index entries prevent reliable worktree observation')
    if git('ls-files', '--unmerged', '-z'):
        raise ValueError('unmerged index entries prevent reliable worktree observation')


def diff_paths(git, base, revision=None, *, cached=False):
    raw = git('diff', '--no-ext-diff', '--no-textconv', '--no-renames', '--no-relative',
              '--ignore-submodules=none', '--name-only', '-z',
              *(['--cached'] if cached else []), base, *([revision] if revision else []), '--')
    return [os.fsdecode(p) for p in raw.split(b'\0') if p]


def observe_change(repo, base, revision) -> ChangeObservation:
    _, git = git_reader(repo)
    validate_range(git, base, revision)

    def check_worktree():
        check_index(git, revision)
        if git('status', '--porcelain=v1', '-z', '--untracked-files=all', '--ignore-submodules=none'):
            raise ValueError('worktree has uncommitted changes')

    check_worktree()
    paths = diff_paths(git, base, revision)
    check_worktree()
    return ChangeObservation(base, revision, tuple(paths))


def observe(repo, base, revision):
    return observe_change(repo, base, revision).record()


def old_blob(git, base, path, *, max_bytes=MAX_TEXT_BYTES):
    rows = [row for row in git('ls-tree', '-z', '--full-tree', base, '--', path).split(b'\0') if row]
    if not rows:
        return None
    if len(rows) != 1:
        raise ValueError('ambiguous base path')
    meta, name = rows[0].split(b'\t', 1)
    mode, kind, oid = meta.split()
    if name != os.fsencode(path) or kind != b'blob' or mode not in (b'100644', b'100755'):
        raise ValueError('unsupported base file type')
    size = int(git('cat-file', '-s', oid.decode()))
    if not 0 <= size <= max_bytes:
        raise ValueError('base file exceeds byte limit')
    raw = git('cat-file', 'blob', oid.decode())
    if len(raw) != size:
        raise ValueError('base file size mismatch')
    return raw


def worktree_blob(root, path):
    relative = Path(path)
    if relative.is_absolute() or not relative.parts or '..' in relative.parts:
        raise ValueError('unsupported worktree path')
    target = root
    for i, part in enumerate(relative.parts):
        target = target / part
        try:
            mode = target.lstat().st_mode
        except FileNotFoundError:
            return None
        if i < len(relative.parts) - 1:
            if not stat.S_ISDIR(mode):
                raise ValueError('unsupported parent path')
        elif not stat.S_ISREG(mode):
            raise ValueError('unsupported worktree file type')
    with target.open('rb') as stream:
        blob = stream.read(MAX_TEXT_BYTES + 1)
    if len(blob) > MAX_TEXT_BYTES:
        raise ValueError('worktree file exceeds text limit')
    return blob


def observe_tracked_content(repo, revision, paths):
    """Observe only approved tracked regular-file bytes, not a full worktree.
    The caller binds the repository and target and ensures a stable trusted
    checkout. Missing files are observations; unsupported paths are UNKNOWN
    at the consuming boundary. No CI, file-mode, index-content or liveness proof.
    """
    root, git = git_reader(repo, timeout=10)
    if root.resolve() != Path(repo).resolve():
        raise ValueError('approved repository root required')
    if (not isinstance(paths, list) or not 1 <= len(paths) <= 64
            or any(not isinstance(p,str) or '\\' in p or '\0' in p
                   or any(x in ('','.','..','.git') for x in p.split('/'))
                   for p in paths) or len(set(paths)) != len(paths)):
        raise ValueError('invalid bounded tracked content population')
    validate_range(git,revision,revision)
    check_index(git,revision)
    result = {}
    total = 0
    for path in paths:
        if old_blob(git,revision,path) is None:
            raise ValueError('path absent from approved commit')
        raw = worktree_blob(root,path)
        total += len(raw) if raw is not None else 0
        if total > 8 * MAX_TEXT_BYTES:
            raise ValueError('scoped content byte limit')
        result['file:'+path] = {
            'identity': 'missing' if raw is None else hashlib.sha256(raw).hexdigest(),
            'current': True, 'source': 'local tracked content at '+revision}
    check_index(git,revision)
    return {'revision':revision,'observations':result,
            'boundary':'approved tracked file content only; stable trusted checkout required'}


def text_lines(blob):
    if blob is None or not blob:
        return []
    if b'\0' in blob:
        raise ValueError('binary change outside text scope')
    lines = blob.decode('utf-8').split('\n')
    if lines[-1] == '':
        lines.pop()
    if len(lines) > MAX_TEXT_LINES:
        raise ValueError('file exceeds line limit')
    return [line.removesuffix('\r') for line in lines]


def worktree_delta(repo, base):
    """Net base-to-working-tree text delta; not an index-only or committed receipt."""
    root, git = git_reader(repo)
    revision = git('rev-parse', 'HEAD').decode().strip()
    validate_range(git, base, revision)
    check_index(git, revision)
    paths = set(diff_paths(git, base)) | set(diff_paths(git, base, cached=True))
    paths.update(os.fsdecode(p) for p in git('ls-files', '--others', '--exclude-standard', '-z').split(b'\0') if p)
    changes = []
    for path in sorted(paths):
        old, new = old_blob(git, base, path), worktree_blob(root, path)
        if old == new:
            continue
        before, after = text_lines(old), text_lines(new)
        added, removed = [], []
        for tag, a, b, c, d in SequenceMatcher(None, before, after).get_opcodes():
            if tag in ('replace', 'delete'):
                removed.extend((i + 1, before[i]) for i in range(a, b))
            if tag in ('replace', 'insert'):
                added.extend((i + 1, after[i]) for i in range(c, d))
        changes.append({'path': path, 'deleted': old is not None and new is None,
                        'added': added, 'removed': removed})
    check_index(git, revision)
    return {'base': base, 'head': revision, 'changes': changes}


def snapshot_files(root, *, typed=False):
    """Fingerprint trusted stable snapshots; opt in to typed tree entries."""
    root = Path(root)
    if not stat.S_ISDIR(root.lstat().st_mode):
        raise ValueError('snapshot root must be a real directory')
    files = {}

    def fail(exc):
        raise exc

    for directory, dirs, names in os.walk(root, onerror=fail, followlinks=False):
        parent = Path(directory)
        if parent == root:
            dirs[:] = [d for d in dirs if d != '.git']
            names = [n for n in names if n != '.git']
        for name in dirs[:]:
            path = parent / name
            mode = path.lstat().st_mode
            if typed and stat.S_ISLNK(mode):
                dirs.remove(name)
                names.append(name)
                continue
            if not stat.S_ISDIR(mode):
                raise ValueError('unsupported snapshot directory')
            if typed:
                files[path.relative_to(root).as_posix()] = ['directory', None, stat.S_IMODE(mode)]
        for name in names:
            path = parent / name
            info = path.lstat()
            mode = info.st_mode
            key = path.relative_to(root).as_posix()
            if typed and stat.S_ISLNK(mode):
                files[key] = ['symlink', hashlib.sha256(os.fsencode(os.readlink(path))).hexdigest(), None]
                continue
            if not stat.S_ISREG(mode) or (typed and info.st_nlink != 1):
                raise ValueError('unsupported snapshot file')
            with path.open('rb') as stream:
                digest = hashlib.file_digest(stream, 'sha256').hexdigest()
            files[key] = ['file', digest, stat.S_IMODE(mode)] if typed else [digest, stat.S_IMODE(mode)]
    return files


def observe_snapshot_change(baseline, target) -> ChangeObservation:
    before, after = snapshot_files(baseline), snapshot_files(target)

    def identity(files):
        return hashlib.sha256(json.dumps(files, sort_keys=True, separators=(',', ':')).encode()).hexdigest()

    paths = tuple(sorted(p for p in before.keys() | after.keys() if before.get(p) != after.get(p)))
    return ChangeObservation(identity(before), identity(after), paths, 'file-snapshot')


def observe_snapshots(baseline, target):
    return observe_snapshot_change(baseline, target).record()


def observe_typed_snapshots(baseline, target):
    """Opt-in tree reconciliation, not a mutation or history proof."""
    from keyed_rows import compare_keyed_rows
    before = snapshot_files(baseline, typed=True)
    after = snapshot_files(target, typed=True)
    def identity(entries):
        return hashlib.sha256(json.dumps(['typed-tree@1', entries],
            sort_keys=True, separators=(',', ':')).encode()).hexdigest()
    diff = compare_keyed_rows(((p, *v) for p, v in before.items()),
                              ((p, *v) for p, v in after.items()))
    return dict(base=identity(before), revision=identity(after),
                observation_kind='typed-tree@1', **diff,
                changed_paths=sorted(diff['missing'] + diff['unexpected'] + diff['changed']),
                change_set_complete=True,
                boundary='trusted complete stable descendant trees; excludes root metadata and root .git')


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--repo', required=True)
    p.add_argument('--base')
    p.add_argument('--revision')
    p.add_argument('--snapshot-base', type=Path)
    p.add_argument('--typed-tree', action='store_true', help='include directory and symlink entries in snapshot comparison')
    args = p.parse_args()
    try:
        if args.snapshot_base is not None:
            if args.base is not None or args.revision is not None:
                raise ValueError('choose Git or snapshot observation, not both')
            result = (observe_typed_snapshots if args.typed_tree else observe_snapshots)(args.snapshot_base, args.repo)
        else:
            if args.typed_tree:
                raise ValueError('typed tree requires snapshot baseline')
            result = observe(args.repo, args.base, args.revision)
    except (OSError, ValueError, subprocess.CalledProcessError) as exc:
        print(json.dumps({'change_set_complete': False, 'verdict': 'UNKNOWN', 'error': str(exc)}))
        return 3
    print(json.dumps(result))
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
