#!/usr/bin/env python3
"""Authorized, exact-target local Git mutations in an exclusive trusted worktree."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'verify'))
from git_query import OID, open_repo, path_arg, resolve
from git_delta import check_index, diff_paths


def branch_ref(git, ref):
    if not isinstance(ref, str) or not ref.startswith('refs/heads/'):
        raise ValueError('explicit local branch ref required')
    git('check-ref-format', ref)
    if ref.removeprefix('refs/heads/').startswith('-'):
        raise ValueError('unsupported branch name')
    return ref


def exact(git, value):
    if not isinstance(value, str) or not OID.fullmatch(value) or resolve(git, value) != value:
        raise ValueError('exact commit required')
    return value


def prepare(repo, branch, expected, *, merge_target=None):
    root, git = open_repo(repo)
    branch_ref(git, branch)
    exact(git, expected)
    if (root != Path(repo).resolve() or resolve(git, 'HEAD') != expected or
            git('symbolic-ref', 'HEAD').decode().strip() != branch):
        raise ValueError('repository root, branch or expected HEAD mismatch')
    check_index(git, expected)
    for marker in ('MERGE_HEAD', 'MERGE_AUTOSTASH', 'CHERRY_PICK_HEAD', 'REVERT_HEAD',
                   'rebase-merge', 'rebase-apply', 'sequencer', 'BISECT_START'):
        p = Path(git('rev-parse', '--git-path', marker).decode().strip())
        if marker == 'MERGE_HEAD' and merge_target is not None:
            exact(git, merge_target)
            if not (root / p).is_file() or (root / p).read_text().split() != [merge_target]:
                raise ValueError('approved single merge parent does not match MERGE_HEAD')
        elif (root / p).exists():
            raise ValueError('another Git operation is active')
    if any(row.startswith(b'160000 ') for row in git('ls-files', '--stage', '-z').split(b'\0')):
        raise ValueError('submodule index outside scope')
    return root, git


def raw_status(git):
    return git('status', '--porcelain=v1', '-z', '--untracked-files=all',
               '--ignore-submodules=none', '--no-renames')


def clean(git):
    if raw_status(git):
        raise ValueError('clean worktree required')


def paths_exact(paths):
    if not paths or len(paths) != len(set(paths)):
        raise ValueError('explicit unique paths required')
    for p in paths:
        path_arg(p)
    return set(paths)


def index_map(git):
    result = {}
    for row in git('ls-files', '--stage', '-z').split(b'\0'):
        if row:
            meta, name = row.split(b'\t', 1)
            result[name.decode('utf-8', errors='surrogateescape')] = meta
    return result


def staged_paths(git, expected):
    return set(diff_paths(git, expected, cached=True))


def stage(repo, branch, expected, paths):
    root, git = prepare(repo, branch, expected)
    chosen = paths_exact(paths)
    known = {p.decode('utf-8', errors='surrogateescape')
             for p in git('ls-files', '--cached', '--others', '--exclude-standard', '-z').split(b'\0') if p}
    if not chosen <= known or any((root / p).is_dir() for p in chosen):
        raise ValueError('select existing exact tracked/untracked file paths, not directories')
    before = index_map(git)
    git('add', '--', *paths)
    after = index_map(git)
    changed = {p for p in before.keys() | after.keys() if before.get(p) != after.get(p)}
    if not changed <= chosen or resolve(git, 'HEAD') != expected:
        raise ValueError('unexpected index or HEAD change')
    return dict(revision=expected, changed=sorted(changed),
                staged=sorted(staged_paths(git, expected)))


def unstage(repo, branch, expected, paths):
    _, git = prepare(repo, branch, expected)
    chosen = paths_exact(paths)
    before = index_map(git)
    if not chosen <= staged_paths(git, expected):
        raise ValueError('requested paths are not staged')
    git('restore', '--staged', '--source=' + expected, '--', *paths)
    after = index_map(git)
    if (chosen & staged_paths(git, expected) or
            any(before.get(p) != after.get(p) for p in before.keys() | after.keys() if p not in chosen)
            or resolve(git, 'HEAD') != expected):
        raise ValueError('unexpected unstage result')
    return dict(revision=expected, unstaged=sorted(chosen),
                staged=sorted(staged_paths(git, expected)))


def commit(repo, branch, expected, paths, message, merge_target=None):
    root, git = prepare(repo, branch, expected, merge_target=merge_target)
    chosen = paths_exact(paths)
    if not isinstance(message, str) or not message.strip() or '\0' in message:
        raise ValueError('nonempty commit message required')
    if chosen != staged_paths(git, expected):
        raise ValueError('approved paths must equal the entire staged change')
    approved_tree = git('write-tree').decode().strip()
    git('commit', '--message=' + message)
    revision = resolve(git, 'HEAD')
    parents = git('show', '-s', '--format=%P', revision).decode().split()
    tree = git('rev-parse', revision + '^{tree}').decode().strip()
    approved_parents = [expected] + ([merge_target] if merge_target is not None else [])
    if (parents != approved_parents or tree != approved_tree or
            (root / Path(git('rev-parse', '--git-path', 'MERGE_HEAD').decode().strip())).exists() or
            set(diff_paths(git, expected, revision)) != chosen or
            git('symbolic-ref', 'HEAD').decode().strip() != branch or staged_paths(git, revision)):
        raise ValueError('commit result differs from approved index or parent')
    return dict(revision=revision, parent=expected, parents=parents, tree=tree, paths=sorted(chosen))


def create_branch(repo, branch, expected, new_branch, target):
    _, git = prepare(repo, branch, expected)
    branch_ref(git, new_branch)
    exact(git, target)
    git('update-ref', '--no-deref', new_branch, target, '0' * len(target))
    if resolve(git, new_branch) != target or resolve(git, 'HEAD') != expected:
        raise ValueError('branch result differs')
    return dict(ref=new_branch, revision=target, head=expected)


def switch(repo, branch, expected, new_branch, target):
    _, git = prepare(repo, branch, expected)
    branch_ref(git, new_branch)
    exact(git, target)
    clean(git)
    if resolve(git, new_branch) != target:
        raise ValueError('target branch moved')
    git('switch', '--no-guess', '--no-overwrite-ignore', '--no-recurse-submodules',
        new_branch.removeprefix('refs/heads/'))
    if (resolve(git, 'HEAD') != target or
            git('symbolic-ref', 'HEAD').decode().strip() != new_branch or raw_status(git)):
        raise ValueError('switch result differs')
    return dict(ref=new_branch, revision=target)


def merge_ff(repo, branch, expected, target):
    _, git = prepare(repo, branch, expected)
    exact(git, target)
    clean(git)
    try:
        git('merge-base', '--is-ancestor', target, expected)
    except subprocess.CalledProcessError as exc:
        if exc.returncode != 1:
            raise
    else:
        return dict(ref=branch, revision=expected, parent=expected,
                    outcome='already-contained')
    git('merge-base', '--is-ancestor', expected, target)
    git('merge', '--ff-only', '--commit', '--no-squash', '--no-edit',
        '--no-autostash', '--no-overwrite-ignore', '--no-stat', target)
    if (resolve(git, 'HEAD') != target or
            git('symbolic-ref', 'HEAD').decode().strip() != branch or raw_status(git)):
        raise ValueError('merge result differs')
    return dict(ref=branch, revision=target, parent=expected, outcome='fast-forward')


def merge_commit(repo, branch, expected, target):
    """A separately authorized divergent merge in a clean integration checkout.

    Native preview may write Git objects, never index/worktree/ref. Refuse
    ignored files conservatively rather than risk overwriting them. A native
    write failure is UNKNOWN and requires observation, not blind rollback.
    """
    _, git = prepare(repo, branch, expected)
    exact(git, target)
    clean(git)
    if git('ls-files', '--others', '--ignored', '--exclude-standard', '-z'):
        raise ValueError('divergent merge requires no ignored files in integration worktree')
    for left, right in ((expected, target), (target, expected)):
        try:
            git('merge-base', '--is-ancestor', left, right)
        except subprocess.CalledProcessError as exc:
            if exc.returncode != 1:
                raise
        else:
            raise ValueError('non-divergent target; use merge-ff')
    def no_submodules(revision):
        if any(row.startswith(b'160000 ') for row in
               git('ls-tree', '-r', '-z', revision).split(b'\0')):
            raise ValueError('submodule target outside scope')
    no_submodules(target)
    opts = ('-c', 'merge.directoryRenames=false', '-c', 'rerere.enabled=false')
    before = git('ls-files', '--stage', '-z')
    try:
        raw = git(*opts, 'merge-tree', '--write-tree', '--name-only',
                  '--no-messages', '-z', expected, target)
    except subprocess.CalledProcessError as exc:
        if exc.returncode != 1:
            raise
        fields = exc.stdout.split(b'\0')
        if (len(fields) < 3 or fields[-1] != b'' or
                not OID.fullmatch(fields[0].decode('ascii')) or not all(fields[1:-1])):
            raise ValueError('unusable native conflict observation')
        if (resolve(git, 'HEAD') != expected or
                git('symbolic-ref', 'HEAD').decode().strip() != branch or
                git('ls-files', '--stage', '-z') != before or raw_status(git)):
            raise ValueError('state changed during merge preview')
        return dict(ref=branch, revision=expected, outcome='conflict',
                    conflicts=[os.fsdecode(p) for p in fields[1:-1]])
    fields = raw.split(b'\0')
    if len(fields) != 2 or fields[-1] != b'' or not OID.fullmatch(fields[0].decode('ascii')):
        raise ValueError('unusable native merged tree')
    tree = fields[0].decode('ascii')
    no_submodules(tree)
    _, git = prepare(repo, branch, expected)
    clean(git)
    if git('ls-files', '--stage', '-z') != before or git('ls-files', '--others', '--ignored', '--exclude-standard', '-z'):
        raise ValueError('integration worktree changed during preview')
    git(*opts, 'merge', '--no-ff', '--commit', '--no-squash', '--no-edit',
        '--no-autostash', '--no-overwrite-ignore', '--no-stat', '-s', 'ort',
        '--message=Merge approved commit ' + target, target)
    revision = resolve(git, 'HEAD')
    parents = git('show', '-s', '--format=%P', revision).decode().split()
    if (parents != [expected, target] or git('rev-parse', revision + '^{tree}').decode().strip() != tree
            or git('symbolic-ref', 'HEAD').decode().strip() != branch or raw_status(git)):
        raise ValueError('merge result differs from preview or approved parents')
    return dict(ref=branch, revision=revision, parents=parents, tree=tree,
                outcome='merge-commit')


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--repo', required=True)
    p.add_argument('--branch', required=True)
    p.add_argument('--expected', required=True)
    sub = p.add_subparsers(dest='effect', required=True)
    for name in ('stage', 'unstage', 'commit'):
        q = sub.add_parser(name)
        q.add_argument('--paths', required=True, nargs='+')
        if name == 'commit':
            q.add_argument('--message', required=True)
            q.add_argument('--merge-target')
    for name in ('create-branch', 'switch', 'merge-ff', 'merge-commit'):
        q = sub.add_parser(name)
        q.add_argument('--target', required=True)
        if name in ('create-branch', 'switch'):
            q.add_argument('--new-branch', required=True)
    args = vars(p.parse_args())
    effect = args.pop('effect')
    try:
        result = {'stage': stage, 'unstage': unstage, 'commit': commit,
                  'create-branch': create_branch, 'switch': switch,
                  'merge-ff': merge_ff, 'merge-commit': merge_commit}[effect](**args)
    except (ValueError, OSError, subprocess.SubprocessError, UnicodeError):
        print(json.dumps({'observation': 'UNKNOWN', 'effect': effect,
                          'reason': 'precondition or Git operation failed; reobserve before retry'}))
        return 3
    print(json.dumps({'observation': 'OBSERVED', 'effect': effect, **result}))
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
