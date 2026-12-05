#!/usr/bin/env python3
"""Interpret scoped Semgrep, axe or pa11y JSON reports; never launch a scanner."""
import argparse
import json
from evidence_json import load, nonempty_text as text
from pathlib import Path
from urllib.parse import urlsplit

LEVELS = {
    'semgrep': ({'INFO', 'WARNING', 'ERROR', 'LOW', 'MEDIUM', 'HIGH', 'CRITICAL'},
                {'ERROR', 'HIGH', 'CRITICAL'}),
    'axe': ({'minor', 'moderate', 'serious', 'critical'}, {'serious', 'critical'}),
    'pa11y': ({'minor', 'moderate', 'serious'}, {'serious'}),
}


def web_url(value):
    if not text(value) or any(c.isspace() or ord(c) < 32 for c in value):
        return False
    try:
        url = urlsplit(value)
        _ = url.port
        return url.scheme in ('http', 'https') and bool(url.hostname)
    except ValueError:
        return False


def normalize(tool, report, observed_target=None):
    """Return observed targets and levels, or reject an incomplete report."""
    if tool == 'semgrep':
        targets = report['paths']['scanned']
        errors = report['errors']
        findings = report['results']
        if (not isinstance(errors, list) or errors or not isinstance(findings, list)
                or not isinstance(targets, list) or not targets or not all(text(p) for p in targets)):
            raise ValueError('incomplete semgrep report')
        levels = [row['extra']['severity'] for row in findings]
    elif tool == 'axe':
        if not isinstance(report, list) or not report:
            raise ValueError('incomplete axe report')
        targets, levels = [], []
        for page in report:
            if not web_url(page['url']) or not isinstance(page['violations'], list):
                raise ValueError('incomplete axe page')
            targets.append(page['url'])
            levels.extend(row['impact'] for row in page['violations'])
    elif tool == 'pa11y':
        if not web_url(observed_target) or not isinstance(report, list):
            raise ValueError('incomplete pa11y report or target observation')
        targets, levels = [observed_target], []
        mapping = {1: ('error', 'serious'), 2: ('warning', 'moderate'), 3: ('notice', 'minor')}
        for row in report:
            code = row['typeCode']
            if type(code) is not int or code not in mapping:
                raise ValueError('unsupported pa11y typeCode')
            kind, level = mapping[code]
            if 'type' in row and row['type'] != kind:
                raise ValueError('inconsistent pa11y type')
            levels.append(level)
    else:
        raise ValueError('unsupported scanner')
    allowed, _ = LEVELS[tool]
    if any(not isinstance(level, str) or level not in allowed for level in levels):
        raise ValueError('unsupported severity')
    return set(targets), levels


def assess(tool, report, expected_targets, scanner_exit, *, observed_target=None):
    """Assess thresholds only for a successful scan with the approved target set."""
    if type(scanner_exit) is not int or scanner_exit not in ((0, 2) if tool == 'pa11y' else (0,)):
        raise ValueError('scanner did not exit successfully')
    if (not isinstance(expected_targets, list) or not expected_targets
            or not all(text(p) for p in expected_targets)
            or len(expected_targets) != len(set(expected_targets))):
        raise ValueError('nonempty unique approved target list required')
    if tool != 'pa11y' and observed_target is not None:
        raise ValueError('external target observation only supported for pa11y')
    targets, levels = normalize(tool, report, observed_target)
    if targets != set(expected_targets):
        raise ValueError('observed target set differs from approved target set')
    blocking = sum(level in LEVELS[tool][1] for level in levels)
    if tool == 'pa11y' and scanner_exit == 2 and not blocking:
        raise ValueError('pa11y violation exit without an error finding')
    return {'verdict': 'FAIL' if blocking else 'PASS', 'scanner': tool,
            'target_count': len(targets), 'finding_count': len(levels), 'blocking_count': blocking,
            'boundary': 'report threshold only; scanner configuration and provenance are caller-verified'}


class Parser(argparse.ArgumentParser):
    def error(self, message):
        raise ValueError(message)


def main():
    parser = Parser(description=__doc__)
    parser.add_argument('scanner', choices=tuple(LEVELS))
    parser.add_argument('report', type=Path)
    parser.add_argument('--targets', required=True, type=Path, help='Approved JSON array of exact targets')
    parser.add_argument('--scanner-exit', required=True, type=int)
    parser.add_argument('--observed-target', help='Trusted observed URL of one pa11y run')
    try:
        args = parser.parse_args()
        result = assess(args.scanner, load(args.report),
                        load(args.targets), args.scanner_exit, observed_target=args.observed_target)
    except (OSError, ValueError, TypeError, KeyError, AttributeError):
        result = {'verdict': 'UNKNOWN', 'error': 'unusable report, scanner result or approved target set'}
    print(json.dumps(result))
    return {'PASS': 0, 'FAIL': 2, 'UNKNOWN': 3}[result['verdict']]


if __name__ == '__main__':
    raise SystemExit(main())
