import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from batch_plan import plan


def unit(uid, cost=10, deps=(), reads=(), writes=(), complete=True):
    return dict(id=uid, estimate_ms=cost, depends_on=list(deps), acceptance='observable result',
                reads=list(reads), writes=list(writes), footprint_complete=complete)


def record(*units, budget=30):
    return dict(schema='adf/batch-plan@1', budget_ms=budget, units=list(units))


class BatchPlanTests(unittest.TestCase):
    def test_simple_and_no_budget_do_not_split(self):
        self.assertEqual(plan(record(unit('a')))['batches'], [['a']])
        self.assertEqual(plan(record(unit('a', None), unit('b', None), budget=None))['batches'], [['a', 'b']])
        self.assertEqual(plan(record(unit('a'), unit('b'), unit('c')))['decision'], 'SINGLE')

    def test_budget_preserves_whole_units_and_order(self):
        r = plan(record(unit('a', 20), unit('b', 20, deps=['a']), unit('c', 10, deps=['b'])))
        self.assertEqual(r['decision'], 'SPLIT')
        self.assertEqual(r['batches'], [['a'], ['b', 'c']])
        self.assertEqual(r['independent_pairs'], [])

    def test_unknown_estimate_or_oversize_not_silently_split(self):
        for cost in (None, 31):
            r = plan(record(unit('a'), unit('big', cost)))
            self.assertEqual(r['decision'], 'UNKNOWN')
            self.assertEqual(r['blocked_units'], ['big'])
            self.assertEqual(r['batches'], [])

    def test_dependency_and_shared_resource_conflicts(self):
        units = [unit('contract', writes=['api']), unit('backend', deps=['contract'], reads=['api'], writes=['server']),
                 unit('frontend', deps=['contract'], reads=['api'], writes=['client']),
                 unit('integration', deps=['backend', 'frontend'], reads=['server', 'client'])]
        r = plan(record(*units, budget=None))
        self.assertEqual(r['independent_pairs'], [['backend', 'frontend']])
        self.assertEqual(plan(record(unit('a', writes=['same']), unit('b', writes=['same'])))['independent_pairs'], [])
        self.assertEqual(plan(record(unit('a', reads=['same']), unit('b', writes=['same'])))['independent_pairs'], [])
        self.assertEqual(plan(record(unit('a', reads=['same']), unit('b', reads=['same'])))['independent_pairs'], [['a', 'b']])

    def test_incomplete_footprints_not_parallel(self):
        self.assertEqual(plan(record(unit('a', complete=False), unit('b')))['independent_pairs'], [])

    def test_observed_hidden_read_and_write(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / 'declared').write_bytes(b'a')
            (root / 'hidden').write_bytes(b'b')
            observed_reads, observed_writes = [], []

            def read(name):
                value = (root / name).read_bytes()
                observed_reads.append(name)
                return value

            def write(name, value):
                (root / name).write_bytes(value)
                observed_writes.append(name)

            self.assertEqual(read('declared') + read('hidden'), b'ab')
            write('extra', b'ab')
            self.assertEqual((root / 'extra').read_bytes(), b'ab')
            a = unit('a', reads=['declared'])
            b = unit('b', writes=['hidden'])
            c = unit('c', reads=['extra'])
            self.assertIn(['a', 'b'], plan(record(a, b, c))['independent_pairs'])
            self.assertIn(['a', 'c'], plan(record(a, b, c))['independent_pairs'])
            a['observed_footprint'] = dict(reads=observed_reads, writes=observed_writes, complete=True)
            r = record(a, b, c)
            before = json.dumps(r)
            result = plan(r)
            self.assertEqual(result['independent_pairs'], [['b', 'c']])
            self.assertEqual(result['footprint_observations'], [{
                'unit': 'a', 'status': 'CONTRADICTION',
                'undeclared_reads': ['hidden'], 'undeclared_writes': ['extra'],
                'unobserved_declared_reads': [], 'unobserved_declared_writes': []}])
            self.assertEqual(json.dumps(r), before)

    def test_observed_partial_cannot_establish_independence(self):
        a = unit('a', reads=['declared'])
        a['observed_footprint'] = dict(reads=[], writes=[], complete=False)
        r = plan(record(a, unit('b')))
        self.assertEqual(r['independent_pairs'], [])
        self.assertEqual(r['footprint_observations'][0]['status'], 'UNKNOWN')
        self.assertIsNone(r['footprint_observations'][0]['unobserved_declared_reads'])
        a['observed_footprint']['writes'] = ['extra']
        self.assertEqual(plan(record(a, unit('b')))['footprint_observations'][0]['status'],
                         'CONTRADICTION')

    def test_observed_absence_does_not_narrow_declared_resources(self):
        a = unit('a', reads=['future'], writes=['out'])
        a['observed_footprint'] = dict(reads=[], writes=[], complete=True)
        result = plan(record(a, unit('b', writes=['future']), unit('c', reads=['out'])))
        self.assertEqual(result['independent_pairs'], [['b', 'c']])
        self.assertEqual(result['footprint_observations'][0]['unobserved_declared_reads'], ['future'])
        self.assertEqual(result['footprint_observations'][0]['unobserved_declared_writes'], ['out'])
        a['footprint_complete'] = False
        self.assertEqual(plan(record(a, unit('b')))['independent_pairs'], [])

    def test_observed_invalid_inputs(self):
        for obs in (None, {}, dict(reads=['x', 'x'], writes=[], complete=True),
                    dict(reads=[], writes=[], complete=1),
                    dict(reads=[], writes=[], complete=True, extra='bad')):
            with self.subTest(obs=obs), self.assertRaises(ValueError):
                plan(record(unit('a') | {'observed_footprint': obs}))

    def test_reject_bad_plans(self):
        for r in (record(), record(unit('a'), unit('a')), record(unit('a', deps=['b']), unit('b')),
                  record(unit('a', deps=['a'])), record(unit('a', True)), record(unit('a') | {'acceptance': ''}),
                  record(unit('a') | {'footprint_complete': 'yes'}), record(unit('a'), budget=0)):
            with self.subTest(r=r), self.assertRaises(ValueError):
                plan(r)

    def test_deterministic_read_only(self):
        r = record(unit('a', 15), unit('b', 20))
        before = json.dumps(r)
        self.assertEqual(plan(r), plan(r))
        self.assertEqual(json.dumps(r), before)

    def test_cli_exit_codes(self):
        with tempfile.TemporaryDirectory() as tmp:
            p = Path(tmp) / 'plan.json'
            for value, code, decision in [(record(unit('a')), 0, 'SINGLE'),
                                          (record(unit('a', 40)), 3, 'UNKNOWN'), ({}, 3, 'UNKNOWN')]:
                p.write_text(json.dumps(value))
                proc = subprocess.run([sys.executable, str(Path(__file__).with_name('batch_plan.py')), str(p)],
                                      capture_output=True, text=True)
                self.assertEqual(proc.returncode, code)
                self.assertEqual(json.loads(proc.stdout)['decision'], decision)


class ResumeTests(unittest.TestCase):
    def make(self, *units):
        return record(*(u | {'reuse_allowed': True} for u in units)) | {
            'resume': dict(snapshot='a' * 64, scope='fixture/python', evidence=[])}

    def proof(self, r, uid, **changes):
        ctx = plan(r)['resume']
        return dict(unit=uid, snapshot=ctx['snapshot'], scope=ctx['scope'],
                    contract_sha256=ctx['contract_sha256'], verdict='PASS', source='fixture:actual-observation') | changes

    def test_partial_timeout_and_completed(self):
        r = self.make(unit('a', 20), unit('b', 20), unit('join', 10, deps=['a', 'b']))
        r['resume']['evidence'] = [self.proof(r, 'a'), self.proof(r, 'b', verdict='UNKNOWN')]
        result = plan(r)
        self.assertEqual(result['resume']['reused'], ['a'])
        self.assertEqual(result['batches'], [['b', 'join']])
        self.assertEqual([p['unit'] for p in result['resume']['pending']], ['b', 'join'])
        r['resume']['evidence'] = [self.proof(r, uid) for uid in ('a', 'b', 'join')]
        self.assertEqual(plan(r)['decision'], 'NO_PENDING')
        self.assertEqual(plan(r)['batches'], [])

    def test_stale_context_or_changed_contract(self):
        r = self.make(unit('a'))
        good = self.proof(r, 'a')
        for bad in (good | {'snapshot': 'b' * 64}, good | {'scope': 'elsewhere'},
                    good | {'contract_sha256': 'c' * 64}):
            r['resume']['evidence'] = [bad]
            self.assertEqual(plan(r)['resume']['reused'], [])
        r['resume']['evidence'] = [good]
        r['units'][0]['estimate_ms'] = 999
        self.assertEqual(plan(r)['decision'], 'NO_PENDING')
        r['units'][0]['acceptance'] = 'different proof'
        self.assertEqual(plan(r)['decision'], 'UNKNOWN')
        self.assertEqual(plan(r)['resume']['reused'], [])

    def test_conflict_and_prerequisite(self):
        r = self.make(unit('a'), unit('b', deps=['a']), unit('c'))
        r['resume']['evidence'] = [self.proof(r, 'a'), self.proof(r, 'b'), self.proof(r, 'c'),
                                   self.proof(r, 'a', verdict='FAIL')]
        result = plan(r)
        self.assertEqual(result['resume']['reused'], ['c'])
        self.assertEqual(result['resume']['pending'], [{'unit': 'a', 'reason': 'unresolved failure'},
                         {'unit': 'b', 'reason': 'prerequisite not reused'}])
        self.assertEqual(result['batches'], [['a', 'b']])

    def test_observed_resume_blocks_affected_and_preserves_independent_receipt(self):
        r = self.make(unit('a'), unit('b', deps=['a']), unit('c'))
        r['resume']['evidence'] = [self.proof(r, uid) for uid in ('a', 'b', 'c')]
        for observation in (dict(reads=['hidden'], writes=[], complete=True),
                            dict(reads=[], writes=['out'], complete=True),
                            dict(reads=[], writes=[], complete=False)):
            r['units'][0]['observed_footprint'] = observation
            before = json.dumps(r)
            result = plan(r)
            self.assertEqual(result['decision'], 'UNKNOWN')
            self.assertEqual(result['blocked_units'], ['a'])
            self.assertEqual(result['batches'], [])
            self.assertEqual(result['resume']['reused'], ['c'])
            self.assertEqual(result['resume']['dependency_ready'], [])
            self.assertEqual(result['resume']['pending'], [
                {'unit': 'a', 'reason': 'observed footprint unresolved'},
                {'unit': 'b', 'reason': 'prerequisite not reused'}])
            self.assertEqual(json.dumps(r), before)

    def test_observed_matching_resume_never_grants_reuse(self):
        r = self.make(unit('a'))
        r['units'][0]['observed_footprint'] = dict(reads=[], writes=[], complete=True)
        self.assertEqual(plan(r)['resume']['reused'], [])
        r['resume']['evidence'] = [self.proof(r, 'a')]
        self.assertEqual(plan(r)['decision'], 'NO_PENDING')

    def test_no_policy_bypass(self):
        r = self.make(unit('a'), unit('b', deps=['a']))
        r['units'][0]['reuse_allowed'] = False
        r['resume']['evidence'] = [self.proof(r, 'a'), self.proof(r, 'b')]
        self.assertEqual(plan(r)['resume']['reused'], [])
        self.assertEqual(plan(r)['resume']['pending'][0]['reason'], 'policy requires rerun')

    def test_observed_failure_separate_from_reuse_policy(self):
        r = self.make(unit('a'), unit('b', deps=['a']), unit('c'))
        r['units'][0]['reuse_allowed'] = False
        r['resume']['evidence'] = [self.proof(r, 'a', verdict='FAIL'),
                                   self.proof(r, 'b'), self.proof(r, 'c', snapshot='b'*64)]
        result = plan(r)['resume']
        self.assertEqual(result['pending'][0]['reason'], 'policy requires rerun')
        self.assertEqual({row['unit']: row['verdict'] for row in result['observations']},
                         {'a':'FAIL','b':'PASS','c':'UNKNOWN'})
        self.assertEqual(result['reused'], [])

    def test_reject_unsafe_or_malformed(self):
        for u in (unit('a', writes=['repo']), unit('a', complete=False)):
            with self.assertRaises(ValueError):
                plan(self.make(u))
        r = self.make(unit('a'))
        r['resume']['evidence'] = [self.proof(r, 'a', source='')]
        with self.assertRaises(ValueError):
            plan(r)
        r['resume']['evidence'] = []
        del r['units'][0]['reuse_allowed']
        with self.assertRaises(KeyError):
            plan(r)

    def test_guarded_resume_cli_preserves_scope_and_ready_units(self):
        r = self.make(unit('a'),unit('b',deps=['a']))
        r['resume']['evidence'] = [self.proof(r,'a')]
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp)/'plan.json'
            path.write_text(json.dumps(r))
            cmd = [sys.executable,str(Path(__file__).with_name('batch_plan.py')),str(path)]
            def run(*args):
                proc = subprocess.run(cmd+list(args),capture_output=True,text=True)
                return proc.returncode,json.loads(proc.stdout)
            scope = r['resume']['scope']
            snapshot = r['resume']['snapshot']
            code,result=run('--current-snapshot',snapshot,'--current-scope',scope)
            self.assertEqual(code,0)
            self.assertEqual(result['ready'],['b'])
            self.assertFalse(result['close_allowed'])
            code,result=run('--current-snapshot','b'*64,'--current-scope',scope)
            self.assertEqual(code,3)
            self.assertFalse(result['close_allowed'])
            self.assertEqual(run('--current-snapshot',snapshot)[0],3)
            self.assertEqual(run('--gate','coverage')[0],3)
            r['resume']['evidence'].append(self.proof(r,'b'))
            path.write_text(json.dumps(r))
            code,result=run('--current-snapshot',snapshot,'--current-scope',scope)
            self.assertEqual(code,0)
            self.assertTrue(result['close_allowed'])

    def test_repeatable_no_mutation_and_cli(self):
        r = self.make(unit('a'), unit('b'))
        r['resume']['evidence'] = [self.proof(r, 'a')]
        before = json.dumps(r)
        expected = plan(r)
        self.assertEqual(plan(r), expected)
        self.assertEqual(json.dumps(r), before)
        with tempfile.TemporaryDirectory() as tmp:
            p = Path(tmp) / 'plan.json'
            p.write_text(before)
            proc = subprocess.run([sys.executable, str(Path(__file__).with_name('batch_plan.py')), str(p)],
                                  capture_output=True, text=True)
            self.assertEqual(proc.returncode, 0)
            self.assertEqual(json.loads(proc.stdout), expected)


class PendingBatchTests(unittest.TestCase):
    def test_boundaries_and_empty(self):
        from batch_plan import pending_batch_trigger as trigger
        def t(n,a): return trigger(n,a,count_above=100,age_above=604800,complete=True)
        self.assertEqual([t(n,a) for n,a in [(0,999999),(100,604800),(101,0),(1,604801),(1,604800)]],
                         ['EMPTY','WAIT','DUE','DUE','WAIT'])

    def test_partial_observations(self):
        from batch_plan import pending_batch_trigger as trigger
        def t(n,a,c): return trigger(n,a,count_above=100,age_above=100,complete=c)
        self.assertEqual(t(101,None,False),'DUE')
        self.assertEqual(t(1,101,False),'DUE')
        self.assertEqual(t(0,101,False),'UNKNOWN')
        self.assertEqual(t(None,101,True),'UNKNOWN')
        self.assertEqual(t(1,None,True),'UNKNOWN')
        self.assertEqual(t(0,None,True),'EMPTY')
        with self.assertRaises(ValueError):
            t(1,-1,True)


class DirtyDirectoryFrontierTests(unittest.TestCase):
    def test_dirty_child_before_parent_and_excluded(self):
        from batch_plan import dirty_directory_frontier as frontier
        rows=[('',True,False,True),('a',True,False,True),('a/b',True,False,True),
              ('x',True,True,True),('y',False,False,True)]
        self.assertEqual(frontier(rows,complete=True),
                         dict(state='OBSERVED',ready=['a/b'],blocked=[]))
        rows[2]=('a/b',False,False,True)
        self.assertEqual(frontier(rows,complete=True)['ready'],['a'])
        rows[1]=('a',False,False,True)
        self.assertEqual(frontier(rows,complete=True)['ready'],[''])

    def test_unknown_locked_and_incomplete(self):
        from batch_plan import dirty_directory_frontier as frontier
        rows=[('',True,False,True),('a',True,False,False),('a/b',True,False,True),
              ('b',True,False,True),('c',None,False,True),('d',True,None,True)]
        self.assertEqual(frontier(rows,complete=True),
                         dict(state='PARTIAL',ready=['b'],blocked=['a','c','d']))
        self.assertEqual(frontier(rows,complete=False)['ready'],[])
        with self.assertRaises(ValueError):
            frontier([rows[0],rows[2]],complete=True)
        with self.assertRaises(ValueError):
            frontier([rows[0],rows[0]],complete=True)


if __name__ == '__main__':
    unittest.main()
