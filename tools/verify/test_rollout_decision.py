import copy
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from rollout_decision import decide, confirm_patterns


def record():
    return dict(schema='adf/rollout-observation@1', comparable=True,
                baseline=dict(errors=dict(count=100, total=10000), p95_us=1000, business=100),
                canary=dict(errors=dict(count=100, total=10000), p95_us=1000, business=100,
                            new_client_error_sessions=dict(count=0, total=10000)),
                data_integrity_issue=False, security_issue=False, user_issue_spike=False,
                high_burn_rate=False, budget_remaining_bp=2500, slow_rollout=False, high_risk=False)


class RolloutTests(unittest.TestCase):
    def test_reference_thresholds(self):
        for signal, field, values in [('error_rate', 'errors', [(110,'ADVANCE'), (111,'HOLD'), (200,'HOLD'), (201,'ROLLBACK')]),
                ('p95_latency','p95_us',[(1200,'ADVANCE'),(1201,'HOLD'),(1500,'HOLD'),(1501,'ROLLBACK')]),
                ('new_client_errors','new_client_error_sessions',[(0,'ADVANCE'),(1,'HOLD'),(9,'HOLD'),(11,'ROLLBACK')]),
                ('business','business',[(101,'ADVANCE'),(100,'ADVANCE'),(96,'HOLD'),(94,'ROLLBACK')])]:
            for value, expected in values:
                with self.subTest(signal=signal,value=value):
                    r=record(); r['canary'][field] = dict(count=value,total=10000) if field in ('errors','new_client_error_sessions') else value
                    out=decide(r); self.assertEqual(out['signals'][signal],expected)
                    self.assertEqual(out['recommendation'],expected)

    def test_exact_boundaries_and_zero_baseline(self):
        r=record(); r['canary']['new_client_error_sessions']['count']=10
        self.assertEqual(decide(r)['recommendation'],'HOLD')
        r=record(); r['canary']['business']=95
        self.assertEqual(decide(r)['recommendation'],'HOLD')
        for field in ('errors','p95_us','business'):
            r=record(); r['baseline'][field]=dict(count=0,total=10000) if field=='errors' else 0
            self.assertEqual(decide(r)['recommendation'],'HOLD')

    def test_budget_and_burn(self):
        for bp,slow,risk,expected,policy in [(2001,False,True,'ADVANCE','NORMAL'),(2000,False,False,'HOLD','SLOW_ONLY'),
                (2000,True,False,'ADVANCE','SLOW_ONLY'),(1,True,True,'HOLD','SLOW_ONLY'),(0,True,False,'HOLD','FREEZE'),
                (None,True,False,'HOLD','UNKNOWN')]:
            r=record(); r.update(budget_remaining_bp=bp,slow_rollout=slow,high_risk=risk)
            out=decide(r); self.assertEqual((out['recommendation'],out['budget_policy']),(expected,policy))
        r=record(); r['high_burn_rate']=True
        self.assertEqual(decide(r)['recommendation'],'HOLD')

    def test_critical_overrides_and_missing_evidence(self):
        for flag in ('data_integrity_issue','security_issue','user_issue_spike'):
            r=record(); r['comparable']=False; r[flag]=True
            self.assertEqual(decide(r)['recommendation'],'ROLLBACK')
        for change in (lambda r:r.update(comparable=False),lambda r:r.update(high_burn_rate=None),
                       lambda r:r['canary'].update(p95_us=None)):
            r=record(); change(r); self.assertEqual(decide(r)['recommendation'],'HOLD')
        r=record(); r['canary']['p95_us']=1501; r['canary']['business']=None
        self.assertEqual(decide(r)['recommendation'],'ROLLBACK')

    def test_actual_rate_not_raw_counts_and_read_only(self):
        r=record(); r['canary']['errors']=dict(count=200,total=20000)
        before=copy.deepcopy(r)
        self.assertEqual(decide(r)['recommendation'],'ADVANCE'); self.assertEqual(r,before)

    def test_invalid_and_cli(self):
        tool=Path(__file__).with_name('rollout_decision.py')
        with tempfile.TemporaryDirectory() as d:
            path=Path(d)/'observation.json'
            red=record(); red['security_issue']=True
            malformed=record(); malformed['canary']['errors']['count']=True
            impossible=record(); impossible['canary']['errors']['count']=10001
            stale=record(); stale['comparable']=None
            for raw,code in [(json.dumps(record()),0),(json.dumps(red),2),(json.dumps(malformed),3),
                             (json.dumps(impossible),3),(json.dumps(stale),3),
                             (json.dumps(red).replace('"security_issue": true','"security_issue": true, "security_issue": false'),3),('{}',3)]:
                path.write_text(raw); p=subprocess.run([sys.executable,str(tool),str(path)],capture_output=True,text=True,timeout=10)
                self.assertEqual(p.returncode,code,p.stderr)
                self.assertEqual(json.loads(p.stdout)['recommendation'],{0:'ADVANCE',2:'ROLLBACK',3:'HOLD'}[code])
                self.assertEqual(p.stderr,'')


    def test_confirm_patterns_keeps_incident_history(self):
        rounds = [{'page-a': True, 'page-b': False}, {'page-a': True, 'page-b': True},
                  {'page-a': False, 'page-b': False}, {'page-a': True, 'page-b': True}]
        result = confirm_patterns(rounds, ['page-a', 'page-b'])
        self.assertEqual(result['page-a']['confirmation_rounds'], [2])
        self.assertEqual(result['page-a']['trailing_streak'], 1)
        self.assertEqual(result['page-b']['status'], 'UNCONFIRMED')
        self.assertEqual(confirm_patterns([{'x': True}, {'x': True}, {'x': False}],
                                          ['x'])['x']['status'], 'CONFIRMED')

    def test_unknown_round_cannot_bridge_confirmation(self):
        for gap in (None, {}, {'x': None}):
            result = confirm_patterns([{'x': True}, gap, {'x': True}], ['x'])['x']
            self.assertEqual(result['status'], 'UNKNOWN')
            self.assertEqual(result['confirmation_rounds'], [])
            self.assertEqual(result['trailing_streak'], 1)
        self.assertEqual(confirm_patterns([{'x': True}]*3, ['x'], minimum=3)
                         ['x']['confirmation_rounds'], [3])

    def test_confirm_patterns_invalid(self):
        for rounds, patterns, minimum in (([], ['x'], 2), ([{}], [], 2),
                ([{'x': 1}], ['x'], 2), ([{'other': True}], ['x'], 2),
                ([{}], ['x', 'x'], 2), ([{}], ['x'], True)):
            with self.subTest(rounds=rounds, patterns=patterns), self.assertRaises(ValueError):
                confirm_patterns(rounds, patterns, minimum=minimum)


if __name__=='__main__':
    unittest.main(verbosity=2)
