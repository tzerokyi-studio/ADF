import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from geometry import TOKENS, evaluate

T = json.loads(TOKENS.read_text())
SCHEMA = 'adf/tzaim-geometry-observation@1'


def sample(t, key, goal, origin, capsules, animate=True):
    return dict(time_ms=t, selected=key, goal=goal, rail_left=origin,
                capsules=capsules, animate=animate)


def trace():
    return dict(kind='selection_motion', complete=True, samples=[
        sample(0, 'a', [2, 30], 10, [[12, 30]]),
        sample(10, 'b', [74, 82], 10, [[12, 30]]),
        sample(65, 'b', [74, 82], 110, [[148, 56]]),
        sample(75, 'a', [2, 30], 110, [[110 + 2 + 72 * (65/110)**2 * (3-2*65/110),
                                          30 + 52 * (65/110)**2 * (3-2*65/110)]]),
        sample(185, 'a', [2, 30], 90, [[92, 30]]),
        sample(200, 'a', [8, 44], 90, [[98, 44]]),
        sample(210, 'b', [60, 60], 90, [[150, 60]], animate=False)])


class SelectionMotionTests(unittest.TestCase):
    def verdict(self, case, expected):
        result = evaluate(dict(schema=SCHEMA, checks=[case]), T)
        self.assertEqual(result['verdict'], expected, result)
        return result['checks'][0]

    def test_unequal_widths_reversal_scroll_and_resize(self):
        self.verdict(trace(), 'PASS')

    def test_wrong_screen_coordinates_or_width(self):
        for capsule in ([[48, 56]], [[148, 30]], [[148, 82]]):
            case = trace()
            case['samples'][2]['capsules'] = capsule
            self.verdict(case, 'FAIL')

    def test_duplicate_and_missing_active_capsules(self):
        for capsules in ([], [[148, 56], [184, 82]]):
            case = trace()
            case['samples'][2]['capsules'] = capsules
            self.verdict(case, 'FAIL')

    def test_restart_and_reversal_from_wrong_endpoint(self):
        for capsule in ([[112, 30]], [[184, 82]]):
            case = trace()
            case['samples'][3]['capsules'] = capsule
            self.verdict(case, 'FAIL')

    def test_layout_snap_and_reduced_motion(self):
        for index, capsule in ((5, [[92, 30]]), (6, [[98, 44]])):
            case = trace()
            case['samples'][index]['capsules'] = capsule
            self.verdict(case, 'FAIL')
        case = trace()
        case['samples'] = [sample(0, 'a', [2, 30], 10, [[12, 30]]),
                           sample(10, 'b', [74, 82], 10, [[12, 30]]),
                           sample(65, 'b', [70, 50], 10, [[80, 50]])]
        self.verdict(case, 'PASS')

    def test_absent_selection_clears_history(self):
        case = trace()
        case['samples'] = [sample(0, 'a', [2, 30], 10, [[12, 30]]),
                           sample(10, 'b', [74, 82], 10, [[12, 30]]),
                           sample(20, None, None, 10, []),
                           sample(30, 'b', [74, 82], 20, [[94, 82]])]
        self.verdict(case, 'PASS')
        case['samples'][2]['capsules'] = [[12, 30]]
        self.verdict(case, 'FAIL')
        case['samples'][2]['capsules'] = []
        case['samples'][3]['capsules'] = [[22, 30]]
        self.verdict(case, 'FAIL')

    def test_invalid_and_incomplete(self):
        for key, value in [('selected', ''), ('goal', [1, 0]), ('goal', None),
                           ('rail_left', True), ('capsules', None), ('time_ms', 10),
                           ('animate', 1), ('capsules', [[1, float('nan')]])]:
            case = trace()
            case['samples'][2][key] = value
            self.verdict(case, 'UNKNOWN')
        self.verdict(trace() | {'complete': False}, 'UNKNOWN')

    def test_cli(self):
        with tempfile.TemporaryDirectory() as tmp:
            p = Path(tmp) / 'trace.json'
            case = trace()
            for complete, code in ((True, 0), (False, 3)):
                p.write_text(json.dumps(dict(schema=SCHEMA, checks=[case | {'complete': complete}])))
                run = subprocess.run([sys.executable, str(Path(__file__).with_name('geometry.py')), str(p)],
                                     capture_output=True, text=True, timeout=10)
                self.assertEqual(run.returncode, code, run.stdout + run.stderr)


if __name__ == '__main__':
    unittest.main()
