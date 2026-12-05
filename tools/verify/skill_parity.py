#!/usr/bin/env python3
"""Judge scoped skill-preservation receipts, not generate or grade agent runs."""
import argparse
import json
from pathlib import Path

from evidence_json import load, nonempty_text as text, hex_identity as digest, contract_hash


def indexed(rows):
    if not isinstance(rows, list) or not rows:
        raise ValueError('nonempty rows required')
    result = {}
    for row in rows:
        name = row['id']
        if not text(name) or name in result:
            raise ValueError('invalid or duplicate ID')
        result[name] = row
    return result


def decide(record):
    if record['schema'] != 'adf/skill-parity@1':
        raise ValueError('unsupported schema')
    c = record['contract']
    for key in ('source_sha256', 'candidate_sha256', 'environment_sha256', 'grader_sha256'):
        if not digest(c[key]):
            raise ValueError('missing contract identity')
    unassisted = 'unassisted_sha256' in c
    if unassisted and not digest(c['unassisted_sha256']):
        raise ValueError('invalid unassisted arm identity')
    arms = ('source', 'candidate', 'unassisted') if unassisted else ('source', 'candidate')
    h = contract_hash(c)
    cases = indexed(c['cases'])
    expected = {}
    for name, case in cases.items():
        if not digest(case['task_sha256']) or type(case['trials']) is not int or not 1 <= case['trials'] <= 100:
            raise ValueError('invalid case contract')
        criteria = indexed(case['criteria'])
        if not all(text(row['effect']) and text(row['requirement']) for row in criteria.values()):
            raise ValueError('criterion lacks an effect or requirement')
        for trial in range(1, case['trials'] + 1):
            expected[name, trial] = criteria
    observations = record['observations']
    if not isinstance(observations, list):
        raise ValueError('invalid observations')
    seen, run_ids = {}, set()
    for obs in observations:
        case, trial, arm = obs['case'], obs['trial'], obs['arm']
        if (type(trial) is not int or (case, trial) not in expected or arm not in arms
                or obs['contract_sha256'] != h or not text(obs['run_id'])
                or not text(obs['artifact'])):
            raise ValueError('unmatched run receipt')
        slot = (case, trial, arm)
        if slot in seen or obs['run_id'] in run_ids:
            raise ValueError('duplicate run receipt')
        run_ids.add(obs['run_id'])
        rows = obs['obligations']
        if not isinstance(rows, list):
            raise ValueError('invalid observations')
        results = {}
        for row in rows:
            gate, verdict, sources = row['gate'], row['verdict'], row['sources']
            if gate not in expected[case, trial] or gate in results or verdict not in ('PASS', 'FAIL', 'UNKNOWN'):
                raise ValueError('invalid criterion observation')
            if not isinstance(sources, list) or not all(text(s) for s in sources):
                raise ValueError('invalid evidence pointers')
            results[gate] = verdict if sources else 'UNKNOWN'
        seen[slot] = results
    comparisons = []
    statuses = {('PASS', 'PASS'): 'PRESERVED', ('PASS', 'FAIL'): 'LOSS',
                ('FAIL', 'PASS'): 'GAIN', ('FAIL', 'FAIL'): 'BOTH_FAIL'}
    for (case, trial), criteria in expected.items():
        for gate, row in criteria.items():
            a, b = (seen.get((case, trial, arm), {}).get(gate, 'UNKNOWN')
                    for arm in ('source', 'candidate'))
            comparisons.append(dict(case=case, trial=trial, gate=gate, effect=row['effect'],
                                    source=a, candidate=b, status=statuses.get((a, b), 'UNKNOWN')))
    coverage = None
    if 'required_effects' in c:
        required = c['required_effects']
        if (not isinstance(required, list) or not required or not all(text(e) for e in required)
                or len(set(required)) != len(required)):
            raise ValueError('invalid required effect inventory')
        missing = sorted(set(required) - {r['effect'] for r in comparisons})
        coverage = dict(verdict='UNKNOWN' if missing else 'PASS', missing=missing)
    states = {r['status'] for r in comparisons}
    verdict = 'FAIL' if 'LOSS' in states else 'PASS' if states == {'PRESERVED'} else 'UNKNOWN'
    if coverage is not None and coverage['missing'] and verdict == 'PASS':
        verdict = 'UNKNOWN'
    result = dict(verdict=verdict, contract_sha256=h, comparisons=comparisons,
                  boundary='declared criteria and observed trials only; not whole-skill equivalence')
    if coverage is not None:
        result['effect_coverage'] = coverage
    if unassisted:
        cells = []
        for row in comparisons:
            grade = seen.get((row['case'], row['trial'], 'unassisted'), {}).get(row['gate'], 'UNKNOWN')
            status = 'UNKNOWN'
            if row['status'] == 'PRESERVED':
                if grade == 'FAIL':
                    status = 'CONTRIBUTION_OBSERVED'
                elif grade == 'PASS':
                    status = 'NO_CONTRIBUTION_OBSERVED'
            cells.append(dict(case=row['case'], trial=row['trial'], gate=row['gate'],
                              effect=row['effect'], unassisted=grade, status=status))
        result['contribution'] = dict(cells=cells,
            boundary='observed matched cells only; not general necessity or absence of value')
    return result


def trial_summary(comparisons):
    """Summarize validated comparison cells, never change the parity verdict."""
    cases = {}
    for cell in comparisons:
        trials = cases.setdefault(cell['case'], {})
        trial = trials.setdefault(cell['trial'], {'source': [], 'candidate': []})
        for arm in trial:
            trial[arm].append(cell[arm])
    summary = []
    for case, trials in cases.items():
        row = {'case': case, 'trials': len(trials)}
        for arm in ('source', 'candidate'):
            statuses = []
            for _, trial in sorted(trials.items()):
                grades = trial[arm]
                statuses.append('FAIL' if 'FAIL' in grades else
                                'PASS' if all(g == 'PASS' for g in grades) else 'UNKNOWN')
            row[arm] = dict(first=statuses[0], passed=statuses.count('PASS'),
                            failed=statuses.count('FAIL'), unknown=statuses.count('UNKNOWN'),
                            any_pass='PASS' if 'PASS' in statuses else
                            'UNKNOWN' if 'UNKNOWN' in statuses else 'FAIL',
                            all_pass='FAIL' if 'FAIL' in statuses else
                            'UNKNOWN' if 'UNKNOWN' in statuses else 'PASS')
        summary.append(row)
    return summary


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('record', type=Path)
    p.add_argument('--trial-summary', action='store_true', help='report observed whole-trial counts')
    args = p.parse_args()
    try:
        result = decide(load(args.record))
        if args.trial_summary:
            result['trial_summary'] = trial_summary(result['comparisons'])
    except (OSError, ValueError, TypeError, KeyError, AttributeError, OverflowError):
        result = dict(verdict='UNKNOWN', reason='invalid or mismatched parity evidence')
    print(json.dumps(result, ensure_ascii=True))
    return {'PASS': 0, 'FAIL': 2, 'UNKNOWN': 3}[result['verdict']]


if __name__ == '__main__':
    raise SystemExit(main())
