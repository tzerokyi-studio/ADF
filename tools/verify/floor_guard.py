#!/usr/bin/env python3
"""Detect quality-floor weakening candidates in an observed text delta."""
import argparse
import json
from pathlib import PurePosixPath
import re
import subprocess

from git_delta import worktree_delta

SUPPRESSIONS = re.compile(r'@ts-ignore|@ts-nocheck|eslint-disable|biome-ignore|# *noqa|# *type: *ignore|istanbul ignore|nosemgrep|gitleaks:allow|Stryker disable')
STUBS = re.compile(r'throw new (Error|NotImplemented).*?[Nn]ot implemented|catch\s*\(\w*\)\s*\{\s*\}|catch\s*\{\s*\}|\bTODO\b|\bpass\s*# *stub')
SKIPS = re.compile(r'\.(skip|todo)\b|\bxit\(|\bxdescribe\(|@pytest\.mark\.skip|t\.Skip\(')
TEST = re.compile(r'\.(test|spec)\.|_test\.|test_')
ASSERT = re.compile(r'\b(expect|assert|should|assert_\w+|debug_assert(?:_\w+)?)\b')
EXCEPTION = re.compile(r'^\|\s*[WE]\d+\s*\|')
MIN_BEFORE = re.compile(r'(>=|>|≥|at least|minimum|\bmin\b|no less than|not fall|not drop)\s*$')
MAX_BEFORE = re.compile(r'(<=|<|≤|at most|maximum|\bmax\b|no more than|under|below|not grow|not exceed)\s*$')
MIN_AFTER = re.compile(r'^\s*\S*\s*(?:\|\s*)?(or more|or higher|must not fall|must not drop)')
MAX_AFTER = re.compile(r'^\s*\S*\s*(?:\|\s*)?(or less|or lower|must not grow|must not exceed)')


def rule_key(text):
    text = text.strip()
    if text.startswith('|'):
        return next((cell.strip() for cell in text.split('|') if cell.strip()), '')
    if text.startswith(('- ', '* ')):
        return text[2:].split(':', 1)[0].strip()
    return None


def thresholds(text):
    result = {'min': [], 'max': [], None: []}
    for m in re.finditer(r'\d+(?:\.\d+)?', text):
        before = text[max(0, m.start() - 24):m.start()].lower()
        after = text[m.end():m.end() + 40].lower()
        direction = ('min' if MIN_BEFORE.search(before) or MIN_AFTER.search(after) else
                     'max' if MAX_BEFORE.search(before) or MAX_AFTER.search(after) else None)
        result[direction].append(float(m.group()))
    return result


def threshold_change(old, new):
    before, after = thresholds(old), thresholds(new)
    for direction, values in before.items():
        for i, value in enumerate(values):
            if i >= len(after[direction]):
                return 'threshold-removed'
            current = after[direction][i]
            if current == value:
                continue
            if direction is None:
                return 'threshold-changed'
            if (direction == 'min' and current < value) or (direction == 'max' and current > value):
                return 'threshold-loosened'
    return None


def inspect(delta):
    findings = []
    for change in delta['changes']:
        path, added, removed = change['path'], change['added'], change['removed']
        is_test = bool(TEST.search(path)) or 'tests' in PurePosixPath(path).parts
        constraints = PurePosixPath(path).name == 'CONSTRAINTS.md'
        rust = PurePosixPath(path).suffix == '.rs'

        def flag(rule, line=None, side='worktree'):
            findings.append({'rule': rule, 'path': path, 'line': line, 'side': side})

        for line, text in added:
            if SUPPRESSIONS.search(text) or (rust and re.search(r'#!?\s*\[\s*allow\s*\(', text)):
                flag('silenced-checker', line)
            if STUBS.search(text) or (rust and re.search(r'\b(?:todo|unimplemented)!\s*\(', text)):
                flag('unfinished-work', line)
            if SKIPS.search(text) or (rust and re.search(r'#\s*\[\s*ignore\b', text)):
                flag('test-made-easier', line)
            if constraints and EXCEPTION.match(text.strip()):
                flag('new-exception', line)
        if is_test and change['deleted']:
            flag('test-deleted', side='base')
        elif is_test:
            for line, text in removed:
                if ASSERT.search(text):
                    flag('assertion-removed', line, 'base')
        if constraints:
            for line, old in removed:
                key = rule_key(old)
                if key is None:
                    continue
                matches = [new for _, new in added if rule_key(new) == key]
                if not matches:
                    if not EXCEPTION.match(old.strip()):
                        flag('rule-removed', line, 'base')
                elif len(matches) != 1:
                    flag('ambiguous-rule', line, 'base')
                else:
                    rule = threshold_change(old, matches[0])
                    if rule:
                        flag(rule, line, 'base')
    return {'verdict': 'FAIL' if findings else 'PASS', 'base': delta['base'], 'head': delta['head'],
            'findings': findings, 'boundary': 'heuristic text floor; not committed or behavioral proof'}


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--repo', required=True)
    p.add_argument('--base', required=True)
    args = p.parse_args()
    try:
        result = inspect(worktree_delta(args.repo, args.base))
    except (OSError, ValueError, TypeError, KeyError, subprocess.CalledProcessError):
        result = {'verdict': 'UNKNOWN', 'error': 'unable to observe supported text delta'}
    print(json.dumps(result))
    return {'PASS': 0, 'FAIL': 2, 'UNKNOWN': 3}[result['verdict']]


if __name__ == '__main__':
    raise SystemExit(main())
