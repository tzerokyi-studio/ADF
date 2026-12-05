"""Count independently adjudicated review findings against a frozen defect set."""
from fractions import Fraction


def summarize(defects, findings, *, complete):
    """Defects maps unique IDs to IN_DIFF or OUTSIDE_DIFF (not file count).

    Findings maps unique claim IDs to (MATCH, defect ID) or
    (VALID_OTHER|FALSE|UNKNOWN, None). Adjudicate one claim per row externally.
    Multiple claims can match one defect; count that defect only once.
    Caller establishes defect truth, scope, matching and complete review output.
    This neither judges prose nor establishes absence of other defects.
    """
    def identity(value):
        return isinstance(value, str) and bool(value.strip())

    if not isinstance(defects, dict) or not isinstance(findings, dict) or type(complete) is not bool:
        raise ValueError('invalid review cohort')
    groups = ('IN_DIFF', 'OUTSIDE_DIFF')
    if any(not identity(key) or group not in groups for key, group in defects.items()):
        raise ValueError('invalid defect identity or scope')
    counts = dict.fromkeys(('MATCH', 'VALID_OTHER', 'FALSE', 'UNKNOWN'), 0)
    matched = set()
    for key, row in findings.items():
        if not identity(key) or not isinstance(row, (list, tuple)) or len(row) != 2:
            raise ValueError('invalid finding')
        state, target = row
        if not isinstance(state, str) or state not in counts:
            raise ValueError('invalid finding verdict')
        if state == 'MATCH':
            if not identity(target) or target not in defects:
                raise ValueError('match outside frozen defect set')
            matched.add(target)
        elif target is not None:
            raise ValueError('unexpected match target')
        counts[state] += 1
    known = complete and not counts['UNKNOWN']

    def coverage(ids):
        detected = len(matched & ids)
        return {'expected': len(ids), 'detected': detected,
                'recall': Fraction(detected, len(ids)) if known and ids else None}

    return {'claims': counts, 'duplicate_matches': counts['MATCH'] - len(matched),
            'overall': coverage(set(defects)),
            'by_scope': {g: coverage({k for k, v in defects.items() if v == g}) for g in groups},
            'claim_precision': Fraction(counts['MATCH'] + counts['VALID_OTHER'], len(findings))
            if known and findings else None}


def judge_agreement(expected_arms, labels, *, complete):
    """Exact chance-adjusted agreement over independently labeled outputs.

    labels: unique output ID -> (arm, reference label, judge label).
    None denotes an unknown label. Arms and population are caller-frozen.
    No threshold, grading, statistical confidence or evidence authentication.
    """
    from collections import Counter

    def name(value):
        return isinstance(value, str) and bool(value.strip())

    if (type(complete) is not bool or not isinstance(expected_arms, (list, tuple))
            or not expected_arms or not all(map(name, expected_arms))
            or len(set(expected_arms)) != len(expected_arms) or not isinstance(labels, dict)):
        raise ValueError('invalid calibration cohort')
    by_arm = {arm: [] for arm in expected_arms}
    for identity, row in labels.items():
        if (not name(identity) or not isinstance(row, (list, tuple)) or len(row) != 3
                or not name(row[0]) or row[0] not in by_arm
                or any(v is not None and not name(v) for v in row[1:])):
            raise ValueError('invalid calibration label')
        by_arm[row[0]].append(tuple(row[1:]))

    def summarize_pairs(pairs):
        known = [(a, b) for a, b in pairs if a is not None and b is not None]
        n = len(known)
        agree = sum(a == b for a, b in known)
        kappa = None
        if complete and n and n == len(pairs):
            left, right = Counter(a for a, _ in known), Counter(b for _, b in known)
            chance = sum(count * right[label] for label, count in left.items())
            denominator = n*n - chance
            if denominator:
                kappa = Fraction(agree*n - chance, denominator)
        return {'count': len(pairs), 'known': n, 'agree': agree, 'kappa': kappa}

    overall = summarize_pairs([p for rows in by_arm.values() for p in rows])
    if any(not rows for rows in by_arm.values()):
        overall['kappa'] = None
    return {'overall': overall, 'by_arm': {arm: summarize_pairs(rows) for arm, rows in by_arm.items()}}
