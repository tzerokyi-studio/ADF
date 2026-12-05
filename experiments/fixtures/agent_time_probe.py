"""Prove active elapsed vs lane work using the existing resource-window owner.

Requires the main resource_window.py candidate, either integrated or supplied
from its pinned snapshot on PYTHONPATH; no fallback implementation.
"""
from itertools import product
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'tools' / 'verify'))
from resource_window import assess


def observed_time(rows, *, window, complete):
    result = assess(rows, window=window, capacity=0, complete=complete)
    if result['peak_lower_bound'] is None:
        return None
    segments = result['overloads']
    active = sum(b - a for a, b, _ in segments)
    work = sum((b - a) * n for a, b, n in segments)
    return {'active_bounds': (active, active if complete else window[1] - window[0]),
            'lane_work_bounds': (work, work if complete else None)}


class AgentTimeTests(unittest.TestCase):
    def test_overlap_and_idle_are_distinct(self):
        rows = [('a', 0, 10, 1), ('b', 5, 15, 1), ('c', 20, 25, 1)]
        self.assertEqual(observed_time(rows, window=(0, 30), complete=True),
                         {'active_bounds': (20, 20), 'lane_work_bounds': (25, 25)})

    def test_long_tool_not_discarded_by_gap_heuristic(self):
        gap = 45 * 60
        inferred = gap if gap <= 30 * 60 else 0
        self.assertEqual(inferred, 0)
        self.assertEqual(observed_time([('tool', 0, gap, 1)], window=(0, gap),
                                       complete=True)['active_bounds'], (2700, 2700))

    def test_partial_and_empty(self):
        rows = [('known', -2, 3, 1)]
        self.assertEqual(observed_time(rows, window=(0, 10), complete=False),
                         {'active_bounds': (3, 10), 'lane_work_bounds': (3, None)})
        self.assertEqual(observed_time([], window=(0, 10), complete=False),
                         {'active_bounds': (0, 10), 'lane_work_bounds': (0, None)})
        self.assertEqual(observed_time([], window=(0, 10), complete=True),
                         {'active_bounds': (0, 0), 'lane_work_bounds': (0, 0)})

    def test_invalid_is_not_empty(self):
        self.assertIsNone(observed_time([('a', 0, 2, 1), ('a', 0, 2, 1)],
                                        window=(0, 10), complete=True))

    def test_against_tick_oracle(self):
        intervals = [(a, b) for a in range(-1, 5) for b in range(a + 1, 6)]
        for pair in product(intervals, repeat=2):
            rows = [(str(i), a, b, 1) for i, (a, b) in enumerate(pair)]
            loads = [sum(a <= t < b for a, b in pair) for t in range(4)]
            active = sum(n > 0 for n in loads)
            work = sum(loads)
            self.assertEqual(observed_time(rows, window=(0, 4), complete=True),
                             {'active_bounds': (active, active), 'lane_work_bounds': (work, work)})


if __name__ == '__main__':
    unittest.main()
