import asyncio
import unittest
from cancel_boundary import assess


class CancelBoundaryTests(unittest.TestCase):
    def check(self, events, complete=True):
        return assess(['w'], events, complete=complete)

    def test_quiescent(self):
        self.assertEqual(self.check([('commit','w'), ('terminal','w'), ('ack',None)])['verdict'], 'PASS')

    def test_terminal_after_ack(self):
        self.assertIn(('terminal_after_ack','w'), self.check([('ack',None), ('terminal','w')], False)['issues'])

    def test_receiver_commit_after_terminal(self):
        self.assertIn(('commit_after_ack','w'), self.check([('terminal','w'), ('ack',None), ('commit','w')])['issues'])

    def test_missing_terminal(self):
        self.assertEqual(self.check([('ack',None)])['verdict'], 'FAIL')
        self.assertEqual(self.check([('ack',None)], False)['verdict'], 'UNKNOWN')

    def test_missing_ack_or_coverage(self):
        self.assertEqual(self.check([('terminal','w')])['verdict'], 'UNKNOWN')
        self.assertEqual(self.check([('terminal','w'), ('ack',None)], False)['verdict'], 'UNKNOWN')

    def test_invalid(self):
        for rows in ([('ack',None), ('ack',None)], [('terminal','w'), ('terminal','w')], [('unknown','w')]):
            self.assertEqual(self.check(rows)['verdict'], 'UNKNOWN')

    def test_unexpected_worker(self):
        self.assertIn(('unexpected_worker','extra'), self.check([('terminal','extra')], False)['issues'])

    def test_actual_asyncio_waiter_timeout_vs_worker(self):
        async def run(wait_for_worker):
            events = []
            started, release = asyncio.Event(), asyncio.Event()
            async def worker():
                started.set()
                try:
                    await release.wait()
                    events.append(('commit','w'))
                finally:
                    events.append(('terminal','w'))
            task = asyncio.create_task(worker())
            await started.wait()
            done, pending = await asyncio.wait({task}, timeout=0)
            self.assertFalse(done)
            self.assertIn(task, pending)
            if wait_for_worker:
                task.cancel()
                with self.assertRaises(asyncio.CancelledError):
                    await task
                events.append(('ack',None))
            else:
                events.append(('ack',None))
                release.set()
                await task
            return events
        bad = asyncio.run(run(False))
        good = asyncio.run(run(True))
        self.assertEqual(bad, [('ack',None), ('commit','w'), ('terminal','w')])
        self.assertEqual(good, [('terminal','w'), ('ack',None)])
        self.assertEqual(self.check(bad)['verdict'], 'FAIL')
        self.assertEqual(self.check(good)['verdict'], 'PASS')
