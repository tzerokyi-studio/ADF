import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from geometry import evaluate


def sample(t, opened, phase, visible, *, animate=True, content=200, hits=None):
    return dict(time_ms=t, open=opened, animate=animate, phase=phase,
                visible_width=visible, content_width=content,
                workspace_width=500-visible, hit_spans=[[0, 36]] if hits is None else hits)


def trace():
    return dict(kind='sidebar_motion', complete=True, initial_open=True,
                full_width=200, rail_width=40, total_width=500, samples=[
                    sample(0, False, 1, 200),
                    sample(50, False, .84375, 175),
                    sample(100, True, .5, 120),
                    sample(200, True, .75, 160),
                    sample(300, True, 1, 200),
                    sample(400, False, 0, 40, animate=False, content=None)])


class SidebarMotionTests(unittest.TestCase):
    def verdict(self, observation, expected):
        result = evaluate(dict(schema='adf/tzaim-geometry-observation@1', checks=[observation]), {})
        self.assertEqual(result['verdict'], expected, result)
        return result['checks'][0]

    def test_reversal_and_reduced_motion(self):
        self.verdict(trace(), 'PASS')
        case = trace()
        case['initial_open'] = False
        case['samples'] = [sample(0, True, 0, 40, content=None),
                           sample(100, True, .5, 120),
                           sample(200, True, 1, 200)]
        self.verdict(case, 'PASS')

    def test_reverse_from_current_not_endpoint(self):
        case = trace()
        case['samples'][2] = sample(100, True, 0, 40, content=None)
        result = self.verdict(case, 'FAIL')
        self.assertIn({'sample': 2, 'kind': 'phase'}, result['evidence']['defects'])

    def test_no_squash_or_sibling_lag(self):
        for key, value in [('content_width', 120), ('workspace_width', 300), ('visible_width', 121)]:
            case = trace()
            case['samples'][2][key] = value
            self.verdict(case, 'FAIL')

    def test_hidden_input_and_empty_span(self):
        case = trace()
        case['samples'][2]['hit_spans'] = [[0, 36], [110, 140]]
        self.verdict(case, 'FAIL')
        case['samples'][2]['hit_spans'] = [[-1, 20]]
        self.verdict(case, 'FAIL')
        case['samples'][2]['hit_spans'] = [[10, 10]]
        self.verdict(case, 'UNKNOWN')

    def test_settling_and_repeated_request(self):
        case = trace()
        case['samples'][4] = sample(300, True, .99, 198.4)
        self.verdict(case, 'FAIL')
        case = trace()
        case['samples'][5] = sample(400, False, 1, 200, animate=False)
        self.verdict(case, 'FAIL')

    def test_incomplete_or_invalid_trace(self):
        for key, value in [('complete', False), ('full_width', 20), ('rail_width', -1),
                           ('initial_open', 1), ('samples', [])]:
            case = trace(); case[key] = value
            self.verdict(case, 'UNKNOWN')
        for key, value in [('time_ms', 0), ('open', 1), ('phase', float('nan')),
                           ('phase', 1.1), ('hit_spans', None), ('content_width', None)]:
            case = trace(); case['samples'][2][key] = value
            self.verdict(case, 'UNKNOWN')

    def test_cli(self):
        with tempfile.TemporaryDirectory() as tmp:
            p = Path(tmp) / 'record.json'
            for complete, expected in [(True, 0), (False, 3)]:
                p.write_text(json.dumps(dict(schema='adf/tzaim-geometry-observation@1', checks=[trace() | {'complete': complete}])))
                result = subprocess.run([sys.executable, str(Path(__file__).with_name('geometry.py')), str(p)], capture_output=True, text=True, timeout=10)
                self.assertEqual(result.returncode, expected, result.stdout + result.stderr)


if __name__ == '__main__':
    unittest.main()
