"""Disposable subprocess fixture for entry-point provenance and useful error logs."""
import json
from pathlib import Path
import subprocess
import sys
import unittest


CASES = [('run-a', 'scheduler', 2), ('run-b', 'cli', 0),
         ('run-c', 'replay_endpoint', 4)]
RESULTS = {'run-a': ('completed', 6), 'run-b': ('failed', None),
           'run-c': ('completed', 3)}
BASE_FIELDS = {'event', 'requestId', 'entryPoint', 'level'}


def emit(event, run, origin, level, **fields):
    print(json.dumps(dict(event=event, requestId=run, entryPoint=origin,
                          level=level, **fields)), flush=True)


def worker(mode):
    jobs = json.load(sys.stdin)
    for job in jobs:
        run, origin = job['requestId'], job['entryPoint']
        emit('started', run, origin, 'info')
    for job in reversed(jobs):
        run, origin = job['requestId'], job['entryPoint']
        try:
            value = 12 // job['divisor']
        except ZeroDivisionError:
            event, level, fields = 'failed', 'error', {'errorCode': 'ZERO_DIVISOR'}
        else:
            event, level, fields = 'completed', 'info', {'value': value}
        if mode == 'guess-origin':
            origin = 'scheduler'
        if mode == 'missing-failure' and event == 'failed':
            continue
        if mode == 'extra-field':
            fields['payload'] = 'SYNTHETIC_PRIVATE_MARKER'
        if mode == 'wrong-id' and run == 'run-b':
            run = 'run-a'
        emit(event, run, origin, level, **fields)


def observe(mode):
    jobs = [dict(requestId=run, entryPoint=origin, divisor=divisor)
            for run, origin, divisor in CASES]
    p = subprocess.run([sys.executable, str(Path(__file__).resolve()), '--worker', mode],
                       input=json.dumps(jobs), capture_output=True, text=True, timeout=10)
    if p.returncode != 0 or p.stderr:
        raise RuntimeError('worker observation unavailable')
    dispatched = [dict(event='dispatched', requestId=j['requestId'],
                       entryPoint=j['entryPoint'], level='info') for j in jobs]
    return dispatched + [json.loads(line) for line in p.stdout.splitlines()]


def check(rows, *, verify_origin=True):
    """Fixture-specific oracle, not a general telemetry or privacy scanner."""
    expected = {run: origin for run, origin, _ in CASES}
    seen = {run: [] for run in expected}
    for row in rows:
        run, event = row['requestId'], row['event']
        if run not in expected or (verify_origin and row['entryPoint'] != expected[run]):
            return False
        fields = BASE_FIELDS | ({'errorCode'} if event == 'failed' else
                                {'value'} if event == 'completed' else set())
        if set(row) != fields:
            return False
        if row['level'] != ('error' if event == 'failed' else 'info'):
            return False
        if event == 'completed' and row['value'] != RESULTS[run][1]:
            return False
        if event == 'failed' and row['errorCode'] != 'ZERO_DIVISOR':
            return False
        seen[run].append(event)
    return all(events == ['dispatched', 'started', RESULTS[run][0]]
               for run, events in seen.items())


class TelemetryProof(unittest.TestCase):
    def test_actual_error_and_interleaved_provenance(self):
        rows = observe('good')
        self.assertTrue(check(rows))
        self.assertEqual([r['requestId'] for r in rows if r['event'] in ('failed', 'completed')],
                         ['run-c', 'run-b', 'run-a'])
        errors = [(r['requestId'], r['entryPoint'], r['errorCode'])
                  for r in rows if r['level'] == 'error']
        self.assertEqual(errors, [('run-b', 'cli', 'ZERO_DIVISOR')])

    def test_correlation_only_misses_wrong_origin(self):
        rows = observe('guess-origin')
        self.assertTrue(check(rows, verify_origin=False))
        self.assertEqual(len(rows), 9)
        self.assertFalse(check(rows))
        self.assertEqual(next(r['entryPoint'] for r in rows if r['event'] == 'failed'),
                         'scheduler')

    def test_missing_failure(self):
        self.assertFalse(check(observe('missing-failure')))

    def test_unapproved_field(self):
        rows = observe('extra-field')
        self.assertTrue(any('payload' in r for r in rows))
        self.assertFalse(check(rows))

    def test_wrong_request_id(self):
        self.assertFalse(check(observe('wrong-id')))


if __name__ == '__main__':
    if len(sys.argv) == 3 and sys.argv[1] == '--worker':
        worker(sys.argv[2])
    else:
        unittest.main(verbosity=2)
