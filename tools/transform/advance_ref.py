#!/usr/bin/env python3
"""Advance one existing branch of an authorized isolated bare Git repository."""
import argparse
import json
import os
import subprocess

from tools.verify.git_delta import validate_range


def advance(repo, ref, expected, desired):
    def git(*args):
        return subprocess.run(['git', '-C', os.fspath(repo), *args], check=True,
                              stdout=subprocess.PIPE, stderr=subprocess.PIPE).stdout

    if not isinstance(ref, str) or not ref.startswith('refs/heads/'):
        raise ValueError('one explicit branch ref required')
    git('check-ref-format', ref)
    if git('rev-parse', '--is-bare-repository').strip() != b'true':
        raise ValueError('bare repository required')
    entries = git('worktree', 'list', '--porcelain', '-z').split(b'\0')
    if sum(x.startswith(b'worktree ') for x in entries) != 1 or b'bare' not in entries:
        raise ValueError('linked worktrees not supported')
    if expected == desired:
        raise ValueError('distinct expected and desired commits required')
    validate_range(git, expected, desired)

    def current():
        try:
            git('symbolic-ref', '--quiet', ref)
        except subprocess.CalledProcessError as exc:
            if exc.returncode != 1:
                raise
        else:
            raise ValueError('symbolic branch not supported')
        return git('show-ref', '--verify', '--hash', ref).decode('ascii').strip()

    def result(state, observed, reason):
        return dict(state=state, ref=ref, expected=expected, desired=desired,
                    observed=observed, reason=reason)

    before = current()
    if before == desired:
        return result('AT_TARGET', before, 'target already observed; no write')
    if before != expected:
        return result('CONFLICT', before, 'unexpected branch state; no write')
    try:
        git('update-ref', '--no-deref', ref, desired, expected)
    except subprocess.CalledProcessError:
        after = current()
        if after == desired:
            return result('AT_TARGET', after, 'target observed after update error')
        if after != expected:
            return result('CONFLICT', after, 'branch moved; no retry')
        return result('UNKNOWN', after, 'update failed; no automatic retry')
    after = current()
    if after == desired:
        return result('AT_TARGET', after, 'compare-and-swap succeeded; target observed')
    return result('CONFLICT', after, 'branch changed after successful update')


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--repo', required=True)
    p.add_argument('--ref', required=True)
    p.add_argument('--expected', required=True)
    p.add_argument('--desired', required=True)
    args = p.parse_args()
    try:
        result = advance(args.repo, args.ref, args.expected, args.desired)
    except (OSError, ValueError, subprocess.CalledProcessError):
        result = {'state': 'UNKNOWN', 'reason': 'unable to establish supported branch state; reobserve before retry'}
    print(json.dumps(result))
    return {'AT_TARGET': 0, 'CONFLICT': 2, 'UNKNOWN': 3}[result['state']]


if __name__ == '__main__':
    raise SystemExit(main())
