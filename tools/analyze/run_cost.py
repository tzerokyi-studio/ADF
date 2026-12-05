"""Cost per verified success across a declared, complete set of attempts."""
from fractions import Fraction


def summarize(attempts):
    """Map unique attempt IDs to (cost, verdict); cost is integer ticks.

    All attempted runs count, including failures. None means unknown cost.
    Verdict is PASS, FAIL or UNKNOWN; zero successes has no finite unit cost.
    Caller must establish cohort completeness and one common cost unit.
    Success bounds describe the declared finite cohort, not population inference.
    """
    if not isinstance(attempts, dict) or not attempts:
        raise ValueError('missing attempts')
    total = passed = failed = unknown = missing = 0
    for key, pair in attempts.items():
        if not isinstance(key, str) or not key.strip() or not isinstance(pair, (tuple, list)) or len(pair) != 2:
            raise ValueError('invalid attempt')
        cost, verdict = pair
        if cost is not None and (type(cost) is not int or cost < 0):
            raise ValueError('invalid cost')
        if verdict not in ('PASS', 'FAIL', 'UNKNOWN'):
            raise ValueError('invalid verdict')
        missing += cost is None
        total += cost if cost is not None else 0
        passed += verdict == 'PASS'
        failed += verdict == 'FAIL'
        unknown += verdict == 'UNKNOWN'
    return {'attempts': len(attempts), 'passed': passed, 'failed': failed,
            'unknown': unknown, 'missing_cost': missing,
            'observed_cost': total,
            'success_rate_bounds': (Fraction(passed, len(attempts)),
                                    Fraction(passed + unknown, len(attempts))),
            'cost_per_pass': Fraction(total, passed) if passed and not missing and not unknown else None}


def exclusive_cost_bounds(total, children, *, complete):
    """Subtract disjoint direct-child inclusive totals; never subtract descendants twice.

    Caller establishes common units, same snapshot and inclusive provider counters.
    An incomplete population or unknown child produces a conservative upper bound.
    None is unobserved, not zero. No cancellation or budget authority.
    """
    if type(complete) is not bool or not isinstance(children, dict):
        raise ValueError('invalid child population')
    if total is not None and (type(total) is not int or total < 0):
        raise ValueError('invalid inclusive total')
    if any(not isinstance(k, str) or not k.strip() or
           (v is not None and (type(v) is not int or v < 0))
           for k, v in children.items()):
        raise ValueError('invalid child observation')
    known = sum(v for v in children.values() if v is not None)
    if total is None:
        return {'lower': None, 'upper': None, 'exact': False}
    if known > total:
        raise ValueError('child total exceeds inclusive parent')
    upper = total - known
    exact = (complete and all(v is not None for v in children.values())) or upper == 0
    return {'lower': upper if exact else 0, 'upper': upper, 'exact': exact}
