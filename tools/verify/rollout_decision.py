#!/usr/bin/env python3
"""Interpret a scoped rollout observation; never authorize or execute deployment."""
import argparse
from fractions import Fraction
import json
from pathlib import Path

from evidence_json import load, bounded_integer as integer


def flag(value):
    if value is not None and type(value) is not bool:
        raise ValueError('invalid observed flag')
    return value


def rate(value):
    if value is None:
        return None
    n, d = value['count'], value['total']
    if not integer(n) or not integer(d, 1) or n > d:
        raise ValueError('invalid count observation')
    return Fraction(n, d)


def number(value):
    if value is not None and not integer(value):
        raise ValueError('invalid measurement')
    return value


def relative(old, new, green, red):
    if old is None or new is None or old == 0:
        return 'UNKNOWN'
    ratio = Fraction(new, old)
    return 'ROLLBACK' if ratio > red else 'HOLD' if ratio > green else 'ADVANCE'


def decide(record):
    if record['schema'] != 'adf/rollout-observation@1':
        raise ValueError('unsupported schema')
    comparable = flag(record['comparable'])
    old, new = record['baseline'], record['canary']
    error = relative(rate(old['errors']), rate(new['errors']), Fraction(11, 10), 2)
    latency = relative(number(old['p95_us']), number(new['p95_us']), Fraction(6, 5), Fraction(3, 2))
    client = rate(new['new_client_error_sessions'])
    client = ('UNKNOWN' if client is None else 'ROLLBACK' if client > Fraction(1, 1000)
              else 'HOLD' if client else 'ADVANCE')
    b, c = number(old['business']), number(new['business'])
    business = ('UNKNOWN' if b is None or c is None or b == 0 else
                'ROLLBACK' if Fraction(c, b) < Fraction(19, 20) else
                'HOLD' if c < b else 'ADVANCE')
    rows = dict(error_rate=error, p95_latency=latency, new_client_errors=client, business=business)
    if comparable is not True:
        rows = dict.fromkeys(rows, 'UNKNOWN')
    for name in ('data_integrity_issue', 'security_issue', 'user_issue_spike', 'high_burn_rate'):
        observed = flag(record[name])
        rows[name] = ('UNKNOWN' if observed is None else 'ADVANCE' if not observed else
                      'HOLD' if name == 'high_burn_rate' else 'ROLLBACK')
    budget = number(record['budget_remaining_bp'])
    if budget is not None and budget > 10000:
        raise ValueError('invalid budget percentage')
    slow, high_risk = flag(record['slow_rollout']), flag(record['high_risk'])
    budget_policy = ('UNKNOWN' if budget is None else 'FREEZE' if budget == 0 else
                     'SLOW_ONLY' if budget <= 2000 else 'NORMAL')
    rows['budget'] = ('UNKNOWN' if budget is None else 'HOLD' if budget == 0 else
                      'ADVANCE' if budget > 2000 or (slow is True and high_risk is False) else 'HOLD')
    decision = ('ROLLBACK' if 'ROLLBACK' in rows.values() else
                'ADVANCE' if all(v == 'ADVANCE' for v in rows.values()) else 'HOLD')
    return dict(recommendation=decision, signals=rows, budget_policy=budget_policy,
                boundary='reference thresholds only; not deployment or rollback authority')


def confirm_patterns(rounds, patterns, *, minimum=2):
    """Confirm the same baseline-relative pattern across consecutive planned rounds.

    Each position is a distinct planned round; missing keys and None are unknown.
    Caller establishes identity, ordering, baseline and observation validity.
    This diagnostic never suppresses emergency policy or authorizes action.
    """
    if (not isinstance(patterns, (list, tuple)) or not patterns
            or any(not isinstance(p, str) or not p.strip() for p in patterns)
            or len(set(patterns)) != len(patterns)
            or type(minimum) is not int or minimum < 2
            or not isinstance(rounds, (list, tuple)) or not rounds):
        raise ValueError('invalid monitoring scope')
    keys = set(patterns)
    for row in rounds:
        if row is not None and (not isinstance(row, dict) or not set(row) <= keys
                                or any(v is not None and type(v) is not bool for v in row.values())):
            raise ValueError('invalid monitoring round')
    result = {}
    for key in patterns:
        streak = unknown = 0
        confirmed = []
        latest = None
        for i, row in enumerate(rounds, 1):
            latest = None if row is None else row.get(key)
            unknown += latest is None
            streak = streak + 1 if latest is True else 0
            if streak == minimum:
                confirmed.append(i)
        result[key] = {
            'confirmation_rounds': confirmed, 'trailing_streak': streak,
            'unknown_rounds': unknown, 'latest': latest,
            'status': 'CONFIRMED' if confirmed else 'UNKNOWN' if unknown else 'UNCONFIRMED',
        }
    return result


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('record', type=Path)
    args = p.parse_args()
    try:
        result = decide(load(args.record))
    except (OSError, ValueError, TypeError, KeyError, AttributeError, OverflowError):
        result = dict(recommendation='HOLD', reason='invalid or unsupported observation')
    print(json.dumps(result))
    return {'ADVANCE': 0, 'ROLLBACK': 2, 'HOLD': 3}[result['recommendation']]


if __name__ == '__main__':
    raise SystemExit(main())
