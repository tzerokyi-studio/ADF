"""Reconcile required case IDs against observed terminal outcomes, not counts."""


def assess(required, observed, *, complete):
    def valid_id(value):
        return type(value) is str and bool(value.strip())

    def unknown():
        return {'status': 'UNKNOWN', 'reason': 'invalid or ambiguous inventory'}

    if (type(complete) is not bool or type(required) is not list or not required
            or len(required) > 10000 or not all(map(valid_id, required))
            or len(set(required)) != len(required) or type(observed) is not list
            or len(observed) > 10000):
        return unknown()
    outcomes = {}
    for row in observed:
        if (type(row) not in (tuple, list) or len(row) != 2 or not valid_id(row[0])
                or row[0] in outcomes or type(row[1]) is not str
                or row[1] not in ('pass', 'fail', 'error', 'skip', 'expected_failure')):
            return unknown()
        outcomes[row[0]] = row[1]
    missing = sorted(set(required) - outcomes.keys())
    failed = sorted(i for i in required if outcomes.get(i) in ('fail', 'error'))
    unproven = sorted(i for i in required if outcomes.get(i) in ('skip', 'expected_failure'))
    status = ('FAIL' if failed or (complete and missing) else
              'UNKNOWN' if missing or unproven or not complete else 'PASS')
    return {'status': status, 'missing': missing, 'failed': failed,
            'unproven': unproven, 'unexpected': sorted(outcomes.keys() - set(required))}
