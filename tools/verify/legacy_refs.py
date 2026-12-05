#!/usr/bin/env python3
"""Check literal removal from two immutable Git trees, not semantic caller coverage."""
import argparse
import hashlib
import json
import os
import subprocess

from git_delta import git_reader, validate_range


def regular_tree(git, revision):
    for row in git('ls-tree', '-r', '-z', '--full-tree', revision).split(b'\0'):
        if not row:
            continue
        meta, _ = row.split(b'\t', 1)
        mode, kind, _ = meta.split()
        if kind != b'blob' or mode not in (b'100644', b'100755'):
            raise ValueError('unsupported tree entry (symlink, submodule or other type)')


def matching_paths(git, revision, literal):
    try:
        data = git('grep', '--no-textconv', '--no-recurse-submodules', '--no-ignore-case',
                   '--no-word-regexp', '--no-invert-match', '--no-color', '--full-name',
                   '-a', '-F', '-l', '-z', '-e', literal, revision, '--')
    except subprocess.CalledProcessError as exc:
        if exc.returncode == 1 and not exc.stdout and not exc.stderr:
            return []
        raise
    prefix = revision.encode() + b':'
    paths = []
    for row in data.split(b'\0'):
        if not row:
            continue
        if not row.startswith(prefix):
            raise ValueError('unexpected grep output')
        paths.append(os.fsdecode(row[len(prefix):]))
    if not paths:
        raise ValueError('empty successful grep output')
    return sorted(set(paths))


def inspect(repo, base, revision, literal):
    if not isinstance(literal, str) or not literal or any(c in literal for c in '\0\r\n'):
        raise ValueError('one nonempty single-line literal required')
    _, git = git_reader(repo)
    validate_range(git, base, revision)
    regular_tree(git, base)
    regular_tree(git, revision)
    before = matching_paths(git, base, literal)
    after = matching_paths(git, revision, literal)
    verdict = 'FAIL' if after else 'PASS' if before else 'UNKNOWN'
    reason = ('literal remains in candidate' if after else 'baseline literal absent' if not before
              else 'observed baseline literal absent in candidate tree')
    return dict(verdict=verdict, reason=reason, base=base, revision=revision,
                literal_sha256=hashlib.sha256(os.fsencode(literal)).hexdigest(),
                baseline_paths=before, candidate_paths=after,
                boundary='literal in tracked regular blobs only; not semantic callers or removal authority')


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--repo', required=True)
    p.add_argument('--base', required=True)
    p.add_argument('--revision', required=True)
    p.add_argument('--literal', required=True)
    args = p.parse_args()
    try:
        result = inspect(args.repo, args.base, args.revision, args.literal)
    except (OSError, ValueError, subprocess.CalledProcessError):
        result = {'verdict': 'UNKNOWN', 'reason': 'unable to inspect supported exact Git trees'}
    print(json.dumps(result))
    return {'PASS': 0, 'FAIL': 2, 'UNKNOWN': 3}[result['verdict']]


if __name__ == '__main__':
    raise SystemExit(main())
