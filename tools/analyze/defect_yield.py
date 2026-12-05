"""Report defect detection over declared opportunities, not just working tests."""
from fractions import Fraction


def summarize(opportunities):
    """Map unique, predeclared defect opportunity IDs to observed states.

    KILLED/SURVIVED require a valid baseline test and a real targeted mutant.
    NO_TEST and INVALID_TEST are known absence of a valid detector.
    UNKNOWN is unresolved evidence, not a miss. No mutation or grading here.
    Caller owns cohort completeness, valid mutants and evidence provenance.
    """
    if not isinstance(opportunities, dict) or not opportunities:
        raise ValueError('missing declared opportunities')
    counts = dict.fromkeys(('NO_TEST', 'INVALID_TEST', 'KILLED', 'SURVIVED', 'UNKNOWN'), 0)
    for key, state in opportunities.items():
        if not isinstance(key, str) or not key.strip() or not isinstance(state, str) or state not in counts:
            raise ValueError('invalid opportunity')
        counts[state] += 1
    n = len(opportunities)
    killed = counts['KILLED']
    valid = killed + counts['SURVIVED']
    known = not counts['UNKNOWN']
    return {'counts': counts, 'opportunities': n, 'valid': valid,
            'valid_test_rate': Fraction(valid, n) if known else None,
            'overall_detection': Fraction(killed, n) if known else None,
            'conditional_detection': Fraction(killed, valid) if known and valid else None}
