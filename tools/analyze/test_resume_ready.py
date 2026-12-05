import unittest
from batch_plan import plan


def unit(uid, deps=()):
    return dict(id=uid, estimate_ms=10, depends_on=list(deps), acceptance='actual check',
                reads=[uid], writes=[], footprint_complete=True, reuse_allowed=True)


def mission():
    return dict(schema='adf/batch-plan@1', budget_ms=30,
                units=[unit('a'), unit('b', ['a']), unit('c'), unit('join', ['b', 'c'])],
                resume=dict(snapshot='a' * 64, scope='fixture', evidence=[]))


def proof(r, uid, verdict='PASS'):
    ctx = plan(r)['resume']
    return dict(unit=uid, snapshot=ctx['snapshot'], scope=ctx['scope'],
                contract_sha256=ctx['contract_sha256'], verdict=verdict, source='fixture')


class ResumeReadyTests(unittest.TestCase):
    def test_failed_dependency_blocks_only_affected_branch(self):
        r = mission()
        self.assertEqual(plan(r)['resume']['dependency_ready'], ['a', 'c'])
        r['resume']['evidence'] = [proof(r, 'a', 'FAIL'), proof(r, 'b'), proof(r, 'c')]
        result = plan(r)['resume']
        self.assertEqual(result['reused'], ['c'])
        self.assertEqual(result['dependency_ready'], ['a'])
        self.assertEqual([p['unit'] for p in result['pending']], ['a', 'b', 'join'])
        r['resume']['evidence'] = [proof(r, 'a'), proof(r, 'c')]
        self.assertEqual(plan(r)['resume']['dependency_ready'], ['b'])
        r['resume']['evidence'].append(proof(r, 'b'))
        self.assertEqual(plan(r)['resume']['dependency_ready'], ['join'])
        r['resume']['evidence'].append(proof(r, 'join'))
        self.assertEqual(plan(r)['decision'], 'NO_PENDING')
        self.assertEqual(plan(r)['resume']['dependency_ready'], [])

    def test_changed_snapshot_cannot_reuse_old_pass(self):
        r = mission()
        r['resume']['evidence'] = [proof(r, u['id']) for u in r['units']]
        self.assertEqual(plan(r)['decision'], 'NO_PENDING')
        r['resume']['snapshot'] = 'b' * 64
        self.assertEqual(plan(r)['resume']['dependency_ready'], ['a', 'c'])
        self.assertEqual(plan(r)['resume']['reused'], [])

    def test_budget_still_blocks_execution(self):
        r = mission()
        r['budget_ms'] = 1
        self.assertEqual(plan(r)['decision'], 'UNKNOWN')
        self.assertEqual(plan(r)['batches'], [])


if __name__ == '__main__':
    unittest.main()
