#!/usr/bin/env python3
"""Compare Tzaim counted static findings with a compatible baseline; read-only."""
import argparse
from collections import Counter
import json
from pathlib import Path

from evidence_json import load


def key(row):
    fields = tuple(row[k] for k in ('file', 'id', 'fingerprint'))
    if not all(isinstance(v, str) and v for v in fields):
        raise ValueError('invalid finding identity')
    return fields


def finding_counts(report):
    if (report['schema'] != 'rustify/ui-role-report@1'
            or not isinstance(report['policy_sha256'], str)
            or not report['policy_sha256']
            or not isinstance(report['findings'], list)):
        raise ValueError('invalid finding report')
    actual, hard = Counter(), Counter()
    for row in report['findings']:
        k = key(row)
        if row['severity'] not in ('migration', 'review', 'hard'):
            raise ValueError('invalid severity')
        if 'owner_reason' in row and not (isinstance(row['owner_reason'], str) and row['owner_reason'].strip()):
            raise ValueError('invalid owner reason')
        if row['severity'] == 'hard':
            hard[k] += 1
        elif row['severity'] == 'migration' and 'owner_reason' not in row:
            actual[k] += 1
    return actual, hard


def debt(report):
    return finding_counts(report)[0]


def snapshot(report):
    return {'schema': 'rustify/ui-role-baseline@1',
            'policy_sha256': report['policy_sha256'],
            'owner_manifest_sha256': report.get('owner_manifest_sha256'),
            'debt': [{'file': f, 'id': i, 'fingerprint': h, 'count': n}
                     for (f, i, h), n in sorted(debt(report).items())]}


def compare_debt(report, baseline):
    actual, hard = finding_counts(report)
    if (baseline['schema'] != 'rustify/ui-role-baseline@1'
            or report['policy_sha256'] != baseline['policy_sha256']
            or report.get('owner_manifest_sha256') != baseline.get('owner_manifest_sha256')):
        raise ValueError('incompatible report/baseline policy')
    if not isinstance(baseline['debt'], list):
        raise ValueError('invalid debt list')
    allowed = Counter()
    for row in baseline['debt']:
        k, n = key(row), row['count']
        if k in allowed or type(n) is not int or n < 1:
            raise ValueError('invalid baseline count')
        allowed[k] = n
    return actual - allowed, hard, allowed - actual


def compare_parts(report, baseline):
    """Compatibility projection for existing callers."""
    extra, hard, _ = compare_debt(report, baseline)
    return extra, hard


def compare_migration(report, baseline):
    """Migration-only projection; caller must enforce hard findings."""
    return compare_parts(report, baseline)[0]


def compare(report, baseline):
    migration, hard = compare_parts(report, baseline)
    return migration + hard


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('baseline', type=Path)
    parser.add_argument('report', type=Path)
    parser.add_argument('--same-scope', action='store_true', help='Assert trusted observations cover the same target scope')
    parser.add_argument('--require-live-debt', action='store_true',
                        help='Also fail when baseline debt no longer reproduces in the same scope')
    args = parser.parse_args()
    try:
        if not args.same_scope:
            raise ValueError('same target scope has not been established')
        baseline = load(args.baseline)
        report = load(args.report)
        migration, hard, stale = compare_debt(report, baseline)
        extra = migration + hard
        failed = bool(extra or (args.require_live_debt and stale))
        result = {'verdict': 'FAIL' if failed else 'PASS',
                  'condition': 'no additional counted static migration findings or hard violations',
                  'new_findings': [{'file': f, 'id': i, 'fingerprint': h, 'count': n}
                                   for (f, i, h), n in sorted(extra.items())]}
        if args.require_live_debt:
            result['condition'] += '; all allowed debt must still reproduce'
            result['stale_debt'] = [{'file': f, 'id': i, 'fingerprint': h, 'count': n}
                                    for (f, i, h), n in sorted(stale.items())]
        status = 2 if failed else 0
    except (OSError, ValueError, KeyError, TypeError, AttributeError) as exc:
        result = {'verdict': 'UNKNOWN', 'error': str(exc)}
        status = 3
    print(json.dumps(result, ensure_ascii=False))
    return status


if __name__ == '__main__':
    raise SystemExit(main())
