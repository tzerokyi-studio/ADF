#!/usr/bin/env python3
"""Check whether a cited committed source file survives unchanged at a new revision."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import stat
import subprocess

from git_delta import git_reader, old_blob, text_lines, validate_range, worktree_blob


def check(repo, base, revision, path, start, end):
    if (not isinstance(path, str) or '\0' in path or
            any(p in ('', '.', '..') for p in path.split('/'))):
        raise ValueError('canonical relative source path required')
    if type(start) is not int or type(end) is not int or not 1 <= start <= end:
        raise ValueError('invalid inclusive line range')
    _, git = git_reader(repo)
    validate_range(git, base, revision)
    original = old_blob(git, base, path)
    if original is None or end > len(text_lines(original)):
        raise ValueError('baseline anchor unavailable')
    candidate = old_blob(git, revision, path)
    same = original == candidate
    return {'verdict': 'PASS' if same else 'FAIL', 'base': base, 'revision': revision,
            'path': path, 'start': start, 'end': end,
            'baseline_sha256': hashlib.sha256(original).hexdigest(),
            'candidate_sha256': hashlib.sha256(candidate).hexdigest() if candidate is not None else None,
            'reason': 'source bytes unchanged' if same else 'source changed or absent; reread required',
            'boundary': 'file identity only; not claim truth, version compatibility or current authority'}


def check_digest(root, expected, path, start, end):
    """Compare current bytes with a previously retained approved anchor digest."""
    if not isinstance(expected, str) or not re.fullmatch(r'[0-9a-f]{64}', expected):
        raise ValueError('exact retained SHA-256 required')
    if (not isinstance(path, str) or '\0' in path or
            any(p in ('', '.', '..') for p in path.split('/'))):
        raise ValueError('canonical relative source path required')
    if type(start) is not int or type(end) is not int or not 1 <= start <= end:
        raise ValueError('invalid inclusive line range')
    root = Path(root)
    if not stat.S_ISDIR(root.lstat().st_mode):
        raise ValueError('source root must be a real directory')
    candidate = worktree_blob(root, path)
    digest = hashlib.sha256(candidate).hexdigest() if candidate is not None else None
    same = digest == expected
    if same and end > len(text_lines(candidate)):
        raise ValueError('invalid retained anchor range')
    return {'verdict': 'PASS' if same else 'FAIL', 'path': path, 'start': start, 'end': end,
            'baseline_sha256': expected, 'candidate_sha256': digest,
            'observation_kind': 'retained-digest',
            'reason': 'source bytes unchanged' if same else 'source changed or absent; reread required',
            'boundary': 'current file identity only; not Git ancestry, claim truth or authority'}


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--repo', required=True)
    p.add_argument('--base')
    p.add_argument('--revision')
    p.add_argument('--baseline-sha256')
    p.add_argument('--path', required=True)
    p.add_argument('--start', required=True, type=int)
    p.add_argument('--end', required=True, type=int)
    args = p.parse_args()
    try:
        if args.baseline_sha256 is not None:
            if args.base is not None or args.revision is not None:
                raise ValueError('choose Git or retained digest, not both')
            result = check_digest(args.repo, args.baseline_sha256, args.path, args.start, args.end)
        else:
            result = check(args.repo, args.base, args.revision, args.path, args.start, args.end)
    except (OSError, ValueError, subprocess.CalledProcessError):
        result = {'verdict': 'UNKNOWN', 'reason': 'unable to establish supported source anchor'}
    print(json.dumps(result))
    return {'PASS': 0, 'FAIL': 2, 'UNKNOWN': 3}[result['verdict']]


if __name__ == '__main__':
    raise SystemExit(main())
