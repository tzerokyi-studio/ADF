"""Bounded reference model, not an agent runner or evidence validator."""
from itertools import product

from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'tools/verify'))
from mission_gate import VERDICTS, project


def main():
    cases = 0
    for values, complete, mask, scope_ready in product(product(VERDICTS, repeat=3), (False, True), range(8), (False, True)):
        required = dict(zip(('a', 'b', 'c'), values))
        ready = {k for i, k in enumerate(required) if mask & (1 << i)}
        counts, decision, candidates = project(required, complete=complete, ready=ready, scope_ready=scope_ready)
        assert counts == tuple(values.count(s) for s in VERDICTS)
        if complete and values == ('PASS',) * 3:
            assert decision == 'CLOSE' and not candidates
        elif not complete and scope_ready:
            assert decision == 'RESOLVE_SCOPE'
        elif any(required[k] != 'PASS' for k in ready):
            assert decision == 'ADVANCE'
        else:
            assert decision == 'STOP'
        assert all(required[k] != 'PASS' and k in ready for k in candidates)
        cases += 1
    assert project({}, complete=True, ready=set())[1] == 'CLOSE'
    assert project({}, complete=False, ready=set(), scope_ready=True)[1] == 'RESOLVE_SCOPE'
    assert project({}, complete=False, ready=set())[1] == 'STOP'
    assert project({'a': 'PASS'}, complete=True, ready={'a'})[1] == 'CLOSE'
    assert project({'a': 'UNKNOWN'}, complete=True, ready={'a'})[1] == 'ADVANCE'
    assert project({'a': 'FAIL'}, complete=True, ready={'unrelated'})[1] == 'STOP'
    print(f'{cases} finite combinations + 6 boundary assertions passed')


if __name__ == '__main__':
    main()
