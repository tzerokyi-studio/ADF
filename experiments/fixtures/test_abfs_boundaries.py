"""Explicit capture loss and conservative retention boundary composition."""
import tempfile
from pathlib import Path
import unittest

from batch_plan import plan
from file_effects import capture_footprint,classify_build_access
from cache_retention import plan_eviction, retention_window, plan_retention_window
from content_cache import cached_observed_bytes


class CaptureTests(unittest.TestCase):
    def test_capture_loss_preserves_positive_contradiction(self):
        obs=capture_footprint(['hidden','hidden'],['output'],finished=True,drained=True,dropped=1,errors=0)
        self.assertEqual(obs,dict(reads=['hidden'],writes=['output'],complete=False))
        unit=dict(id='a',estimate_ms=1,depends_on=[],acceptance='a',
                  reads=[],writes=['output'],footprint_complete=True,observed_footprint=obs)
        other=dict(id='b',estimate_ms=1,depends_on=[],acceptance='b',
                   reads=['output'],writes=[],footprint_complete=True)
        result=plan(dict(schema='adf/batch-plan@1',budget_ms=None,units=[unit,other]))
        self.assertEqual(result['footprint_observations'][0]['undeclared_reads'],['hidden'])

    def test_any_failure_or_unknown_withholds_complete(self):
        good=dict(finished=True,drained=True,dropped=0,errors=0)
        self.assertTrue(capture_footprint([],[],**good)['complete'])
        for k,v in [('finished',False),('drained',False),('dropped',1),('errors',1)]:
            self.assertFalse(capture_footprint([],[],**(good|{k:v}))['complete'])
        with self.assertRaises(ValueError):
            capture_footprint([],[],**(good|{'dropped':None}))

    def test_incomplete_capture_bypasses_existing_cache_hit(self):
        with tempfile.TemporaryDirectory() as tmp:
            db=Path(tmp)/'cache.db'
            def call(complete):
                return cached_observed_bytes(db,b'a','fixture@1',b'',lambda name:b'b',
                    lambda s,c,read:s+read('x'),complete=complete,diagnostics=True)
            self.assertFalse(call(True)[1])
            self.assertTrue(call(True)[1])
            obs=capture_footprint(['x'],[],finished=True,drained=False,dropped=0,errors=0)
            result=call(obs['complete'])
            self.assertFalse(result[1])
            self.assertEqual(result[2]['status'],'incomplete')

    def test_classification_does_not_remove_raw_effects(self):
        self.assertEqual(classify_build_access('read',order_only=True),'order-only')
        self.assertEqual(classify_build_access('read',directory=True,modified=True),'dir-modified')
        self.assertEqual(classify_build_access('read',auto_snapshot=True,declared=True),'auto-snapshot')
        self.assertEqual(capture_footprint(['order','dir'],[],finished=True,drained=True,dropped=0,errors=0)['reads'],['dir','order'])


class RetentionTests(unittest.TestCase):
    def setUp(self):
        self.rows=[('offline',30,0,False,False),('pinned',20,1,True,True),
                   ('unknown',10,2,None,False),('use-unknown',10,3,True,None),
                   ('old',25,4,True,False),('new',15,5,True,False)]

    def test_only_recoverable_unprotected_and_oldest_first(self):
        result=plan_eviction(self.rows,target_bytes=85,complete=True)
        self.assertEqual(result['victims'],['old'])
        self.assertEqual(result['projected_bytes'],85)
        self.assertEqual(result['state'],'TARGET')
        self.assertEqual(result['protected'],['offline','pinned','unknown','use-unknown'])

    def test_shortfall_and_incomplete(self):
        result=plan_eviction(self.rows,target_bytes=0,complete=True)
        self.assertEqual(result['victims'],['old','new'])
        self.assertEqual(result['projected_bytes'],70)
        self.assertEqual(result['state'],'SHORTFALL')
        result=plan_eviction(self.rows,target_bytes=0,complete=False)
        self.assertEqual((result['state'],result['victims'],result['projected_bytes']),('UNKNOWN',[],None))

    def test_no_pressure_ties_and_bad_inventory(self):
        self.assertEqual(plan_eviction(self.rows,target_bytes=110,complete=True)['victims'],[])
        self.assertEqual(plan_eviction([('z',1,0,True,False),('a',1,0,True,False)],target_bytes=1,complete=True)['victims'],['a'])
        with self.assertRaises(ValueError):
            plan_eviction(self.rows+[self.rows[0]],target_bytes=0,complete=True)
        with self.assertRaises(ValueError):
            plan_eviction([('x',True,0,True,False)],target_bytes=0,complete=True)


    def test_watermarks_keep_existing_protection(self):
        r=plan_retention_window(self.rows,start_above=100,target_bytes=80,active=False,complete=True)
        self.assertEqual((r['window'],r['victims'],r['projected_bytes']),('START',['old','new'],70))
        rows=self.rows[:-1]
        r=plan_retention_window(rows,start_above=100,target_bytes=80,active=False,complete=True)
        self.assertEqual((r['window'],r['victims']),('IDLE',[]))
        r=plan_retention_window(rows,start_above=100,target_bytes=80,active=True,complete=True)
        self.assertEqual((r['window'],r['victims']),('CONTINUE',['old']))
        r=plan_retention_window(self.rows,start_above=100,target_bytes=0,active=True,complete=True)
        self.assertEqual((r['state'],r['projected_bytes']),('SHORTFALL',70))

    def test_watermark_boundaries_and_unknown(self):
        def check(n,active,complete=True):
            return retention_window(n,start_above=90,target_bytes=80,active=active,complete=complete)
        self.assertEqual([check(n,False) for n in (80,90,91)],['IDLE','IDLE','START'])
        self.assertEqual([check(n,True) for n in (79,80,81)],['COMPLETE','COMPLETE','CONTINUE'])
        self.assertEqual(check(100,False,False),'UNKNOWN')
        self.assertEqual(plan_retention_window(self.rows,start_above=90,target_bytes=80,
                         active=True,complete=False)['victims'],[])
        with self.assertRaises(ValueError):
            retention_window(90,start_above=80,target_bytes=80,active=False,complete=True)
