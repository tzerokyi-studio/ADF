import asyncio
import unittest


async def scenario(guarded, old_first):
    state = {'generation': 0, 'value': None, 'loading': False}
    gates = [asyncio.Event(), asyncio.Event()]
    started = [asyncio.Event(), asyncio.Event()]

    async def request(i):
        state['generation'] += 1
        generation = state['generation']
        state['loading'] = True
        started[i].set()
        await gates[i].wait()
        if not guarded or state['generation'] == generation:
            state['value'] = i
            state['loading'] = False

    old = asyncio.create_task(request(0))
    await started[0].wait()
    new = asyncio.create_task(request(1))
    await started[1].wait()
    first, second = (0, 1) if old_first else (1, 0)
    tasks = [old, new]
    gates[first].set()
    await tasks[first]
    intermediate = state.copy()
    gates[second].set()
    await tasks[second]
    return intermediate, state


class AsyncResultProbe(unittest.IsolatedAsyncioTestCase):
    async def test_stale_result_overwrites_current(self):
        _, bad = await scenario(False, False)
        _, good = await scenario(True, False)
        self.assertEqual(bad['value'], 0)
        self.assertEqual(good['value'], 1)

    async def test_stale_completion_clears_current_loading(self):
        bad, _ = await scenario(False, True)
        good, final = await scenario(True, True)
        self.assertFalse(bad['loading'])
        self.assertTrue(good['loading'])
        self.assertIsNone(good['value'])
        self.assertEqual(final['value'], 1)
        self.assertFalse(final['loading'])


if __name__ == '__main__':
    unittest.main(verbosity=2)
