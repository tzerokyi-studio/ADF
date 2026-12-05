"""Exact two-sided sign test over a fixed cohort of independent paired units."""
from fractions import Fraction


def summarize(outcomes):
    """Map unique unit IDs to WIN, LOSS, TIE or UNKNOWN for the candidate.

    Ties are reported but not informative. Unknown units block inference.
    Caller establishes complete matched units, direction, and independence.
    This is not a parity gate, effect-size measure or model judge.
    """
    if not isinstance(outcomes, dict) or not 1 <= len(outcomes) <= 10000:
        raise ValueError('expected 1 to 10000 declared pairs')
    counts = dict.fromkeys(('WIN', 'LOSS', 'TIE', 'UNKNOWN'), 0)
    for key, value in outcomes.items():
        if not isinstance(key, str) or not key.strip() or not isinstance(value, str) or value not in counts:
            raise ValueError('invalid pair')
        counts[value] += 1
    w, l = counts['WIN'], counts['LOSS']
    n = w + l
    p = None
    if n and not counts['UNKNOWN']:
        term = tail = 1
        for i in range(1, min(w, l) + 1):
            term = term * (n - i + 1) // i
            tail += term
        p = min(Fraction(1), Fraction(2 * tail, 2 ** n))
    return {'wins': w, 'losses': l, 'ties': counts['TIE'],
            'unknown': counts['UNKNOWN'], 'informative': n, 'p_two_sided': p}
