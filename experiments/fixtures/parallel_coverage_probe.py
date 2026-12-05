"""Actual subprocess coverage fixture; no generic worker runner or agent evaluator."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
PLANNER = ROOT / 'tools/analyze/batch_plan.py'
EXPECTED = {'a': 10, 'b': 20, 'c': 30}


def digest(data):
    return hashlib.sha256(data).hexdigest()


def worker(path, key):
    raw = Path(path).read_bytes()
    value = json.loads(raw)[key]
    print(json.dumps(dict(unit=key, snapshot=digest(raw),
                          method=digest(Path(__file__).read_bytes()), value=value)))


class CoverageTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.target = self.root / 'target.json'
        self.target.write_text(json.dumps(EXPECTED))
        self.method = Path(__file__).resolve()
        self.calls = []

    def plan(self, record):
        path = self.root / 'plan.json'
        path.write_text(json.dumps(record))
        p = subprocess.run([sys.executable, str(PLANNER), str(path)],
                           capture_output=True, text=True, timeout=10, check=True)
        return json.loads(p.stdout)

    def collect(self, overrides=None, retries=None):
        snapshot = digest(self.target.read_bytes())
        method = digest(self.method.read_bytes())
        scope = 'fixture: read JSON value; checker sha256=' + method
        record = dict(schema='adf/batch-plan@1', budget_ms=None,
                      units=[dict(id=k, depends_on=[], acceptance=f'{k} == {v}',
                                  estimate_ms=None, reads=['target'], writes=[],
                                  footprint_complete=True, reuse_allowed=True)
                             for k, v in EXPECTED.items()],
                      resume=dict(snapshot=snapshot, scope=scope, evidence=[]))
        first = self.plan(record)
        self.assertEqual(len(first['independent_pairs']), 3)
        contract = first['resume']['contract_sha256']
        issues, gaps = {}, {}

        def launch(key, override):
            script, path, actual_key = override or (self.method, self.target, key)
            self.calls.append(key)
            return subprocess.Popen([sys.executable, str(script), '--worker', str(path), actual_key],
                                    stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)

        def observe(key, p):
            try:
                out, err = p.communicate(timeout=5)
            except subprocess.TimeoutExpired:
                p.kill(); p.communicate()
                return False
            if p.returncode != 0 or err:
                return False
            try:
                row = json.loads(out)
                if (row['unit'] != key or row['snapshot'] != snapshot or row['method'] != method
                        or type(row['value']) is not int):
                    return False
            except (ValueError, TypeError, KeyError):
                return False
            verdict = 'PASS' if row['value'] == EXPECTED[key] else 'FAIL'
            if verdict == 'FAIL':
                issues[key] = row['value']
            record['resume']['evidence'].append(dict(unit=key, snapshot=snapshot, scope=scope,
                 contract_sha256=contract, verdict=verdict, source=f'fixture observation {key}'))
            return True

        children = {}
        try:
            for key in EXPECTED:
                children[key] = launch(key, (overrides or {}).get(key))
            for key, p in children.items():
                if not observe(key, p):
                    gaps[key] = 'missing or mismatched receipt'
            for key in list(gaps):
                p = launch(key, (retries or {}).get(key))
                children[key] = p
                if observe(key, p):
                    del gaps[key]
        finally:
            for p in children.values():
                if p.poll() is None:
                    p.kill()
                p.communicate()
        self.assertEqual(digest(self.target.read_bytes()), snapshot)
        self.assertEqual(digest(self.method.read_bytes()), method)
        mission = dict(schema='adf/mission-gate@1', revision=snapshot, scope=scope,
                       policy_complete=True, scope_complete=True,
                       facts=dict.fromkeys(('ui_change','rust_effect','capability_change',
                                            'external_impact','preservation_claim'),'no'),
                       required=['fixture.coverage','parent.integration'], evidence=[])
        parent_path = self.root / 'parent.json'
        parent_path.write_text(json.dumps(mission))
        record_path = self.root / 'plan.json'
        record_path.write_text(json.dumps(record))
        current = digest(self.target.read_bytes())
        run = subprocess.run([sys.executable,str(PLANNER),str(record_path),
                 '--mission',str(parent_path),'--gate','fixture.coverage',
                 '--contract-sha256',contract,'--current-revision',current,
                 '--current-snapshot',current,'--current-scope',scope,
                 '--owner-source','fixture actual subprocess observations'],
                 capture_output=True,text=True,timeout=10)
        self.assertEqual(run.returncode,2 if issues else 3,run.stderr)
        handoff = json.loads(run.stdout)
        self.assertEqual(handoff['plan'], self.plan(record))
        self.assertEqual(handoff['coverage_verdict'],
                         'FAIL' if issues else 'UNKNOWN' if gaps else 'PASS')
        self.assertEqual(handoff['mission']['verdict'], 'FAIL' if issues else 'UNKNOWN')
        self.assertFalse(handoff['mission']['close_allowed'])
        return handoff['plan'], issues, gaps

    def test_complete_coverage(self):
        final, issues, gaps = self.collect()
        self.assertEqual(final['decision'], 'NO_PENDING')
        self.assertEqual(final['resume']['reused'], list(EXPECTED))
        self.assertEqual((issues, gaps), ({}, {}))
        self.assertEqual(len(self.calls), 3)

    def test_dropout_does_not_erase_proven_defect(self):
        self.target.write_text(json.dumps(EXPECTED | {'a': 99}))
        broken = (self.method, self.target, 'absent')
        final, issues, gaps = self.collect({'b': broken}, {'b': broken})
        self.assertEqual(issues, {'a': 99})
        self.assertEqual(set(gaps), {'b'})
        self.assertEqual(final['resume']['reused'], ['c'])
        self.assertEqual({p['unit']: p['reason'] for p in final['resume']['pending']},
                         {'a': 'unresolved failure', 'b': 'evidence missing or unknown'})
        self.assertEqual(self.calls.count('b'), 2)

    def test_stale_snapshot_cannot_fill_required_slice(self):
        stale = self.root / 'stale.json'
        stale.write_text(json.dumps(EXPECTED | {'c': 31}))
        wrong = (self.method, stale, 'b')
        final, issues, gaps = self.collect({'b': wrong}, {'b': wrong})
        self.assertEqual(set(gaps), {'b'})
        self.assertEqual(final['resume']['reused'], ['a', 'c'])
        self.assertEqual(issues, {})

    def test_method_mismatch_retried_once(self):
        old = self.root / 'old_checker.py'
        old.write_bytes(self.method.read_bytes() + b'\n# other method\n')
        final, issues, gaps = self.collect({'c': (old, self.target, 'c')})
        self.assertEqual(final['decision'], 'NO_PENDING')
        self.assertEqual((issues, gaps), ({}, {}))
        self.assertEqual(self.calls.count('c'), 2)

    def test_wrong_slice_cannot_fill_gap(self):
        wrong = (self.method, self.target, 'a')
        final, issues, gaps = self.collect({'b': wrong}, {'b': wrong})
        self.assertEqual(set(gaps), {'b'})
        self.assertEqual(final['resume']['reused'], ['a', 'c'])
        self.assertEqual(issues, {})


if __name__ == '__main__':
    if len(sys.argv) == 4 and sys.argv[1] == '--worker':
        worker(sys.argv[2], sys.argv[3])
    else:
        unittest.main(verbosity=2)
