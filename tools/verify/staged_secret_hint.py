#!/usr/bin/env python3
"""Read-only staged-diff keyword hint; never a clean-secret verdict."""
import argparse
import json
import os
import subprocess

PATTERN = 'password|secret|api_key|token'


def scan(repo, show_paths=False):
    def git(*args):
        return subprocess.run(['git', '--no-optional-locks', '-C', os.fspath(repo),
                               '-c', 'core.fsmonitor=false', *args], check=True,
                              stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=30).stdout

    if git('rev-parse', '--is-inside-work-tree').strip() != b'true':
        raise ValueError('worktree required')
    if git('ls-files', '--unmerged', '-z'):
        raise ValueError('unmerged index')
    raw = git('diff', '--cached', '--no-ext-diff', '--no-textconv', '--no-relative',
              '-i', '-G' + PATTERN, '--name-only', '-z', '--')
    paths = [os.fsdecode(p) for p in raw.split(b'\0') if p]
    result = {'decision': 'REVIEW' if paths else 'NO_HINT', 'count': len(paths)}
    if show_paths:
        result['paths'] = paths
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--repo', required=True)
    parser.add_argument('--show-paths', action='store_true', help='local private review only')
    args = parser.parse_args()
    try:
        result = scan(args.repo, args.show_paths)
    except (OSError, ValueError, subprocess.SubprocessError):
        result = {'decision': 'UNKNOWN', 'reason': 'unable to inspect staged diff'}
    print(json.dumps(result, ensure_ascii=True))
    return {'NO_HINT': 0, 'REVIEW': 2, 'UNKNOWN': 3}[result['decision']]


if __name__ == '__main__':
    raise SystemExit(main())
