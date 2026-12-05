"""Exact reciprocal-rank bounds for supplied finite ranked prefixes."""
from fractions import Fraction


def assess(rankings, judgments, *, k):
    """One nonempty ordered query mapping, judged relevance bool or absent.

    Lists must contain the actual top min(k, result count) unique IDs.
    Caller establishes completeness of the prefix and judgment provenance.
    Unjudged IDs may be relevant or irrelevant; no score beyond k.
    """
    def name(x):
        return isinstance(x, str) and bool(x)

    unknown = {'state': 'UNKNOWN', 'bounds': None}
    if (type(k) is not int or k < 1 or not isinstance(rankings, dict)
            or not rankings or not isinstance(judgments, dict)
            or rankings.keys() != judgments.keys()):
        return unknown
    bounds = {}
    for query, ranking in rankings.items():
        labels = judgments[query]
        if (not name(query) or not isinstance(ranking, (list, tuple))
                or len(ranking) > k or not all(name(x) for x in ranking)
                or len(set(ranking)) != len(ranking) or not isinstance(labels, dict)
                or not all(name(x) and type(v) is bool for x, v in labels.items())):
            return unknown
        lower = upper = Fraction(0)
        for i, identity in enumerate(ranking, 1):
            if identity not in labels and not upper:
                upper = Fraction(1, i)
            elif labels.get(identity) is True:
                lower = Fraction(1, i)
                if not upper:
                    upper = lower
                break
        bounds[query] = (lower, upper)
    n = len(bounds)
    lo = sum(a for a, _ in bounds.values()) / n
    hi = sum(b for _, b in bounds.values()) / n
    return {'state': 'EXACT' if lo == hi else 'BOUNDED',
            'bounds': (lo, hi), 'per_query': bounds}
