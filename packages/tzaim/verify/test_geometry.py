import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from geometry import TOKENS, evaluate

T = json.loads(TOKENS.read_text())


def run(*cases):
    return evaluate({'schema': 'adf/tzaim-geometry-observation@1', 'checks': list(cases)}, T)


class GeometryTests(unittest.TestCase):
    def verdict(self, case, expected):
        self.assertEqual(run(case)['verdict'], expected)

    def test_text_clearance(self):
        case = dict(kind='text_clearance', complete=True,
                    inner_boundary=[0, 0, 100, 40],
                    minimum_clearance=dict(left=8, right=8, top=4, bottom=4),
                    ink_bounds=[[8, 4, 84, 32]])
        self.verdict(case, 'PASS')
        self.verdict(case | {'ink_bounds': [[2, 4, 84, 32]]}, 'FAIL')
        self.verdict(case | {'ink_bounds': [[8, 4, 40, 12], [8, 26, 85, 12]]}, 'FAIL')
        self.verdict(case | {'ink_bounds': [[-1, 4, 84, 32]]}, 'FAIL')
        self.verdict(case | {'minimum_clearance': {'top': 4},
                             'ink_bounds': [[-1, 4, 105, 32]]}, 'PASS')
        self.verdict(case | {'complete': False}, 'UNKNOWN')
        self.verdict(case | {'ink_bounds': []}, 'UNKNOWN')
        self.verdict(case | {'minimum_clearance': {'top': True}}, 'UNKNOWN')
        self.verdict(case | {'inner_boundary': [1e308, 0, 1e308, 10]}, 'UNKNOWN')

    def test_flush_both_axes(self):
        first = [0, 0, 20, 10]
        self.verdict(dict(kind='flush', first=first, second=[20, 0, 4, 10], axis='x'), 'PASS')
        self.verdict(dict(kind='flush', first=first, second=[0, 10, 20, 4], axis='y'), 'PASS')
        self.verdict(dict(kind='flush', first=first, second=[21, 0, 4, 10], axis='x'), 'FAIL')
        self.verdict(dict(kind='flush', first=first, second=[19, 0, 4, 10], axis='x'), 'FAIL')
        self.verdict(dict(kind='flush', first=first, second=[20, 12, 4, 10], axis='x'), 'FAIL')

    def test_popup_first_frame_geometry(self):
        base = dict(kind='attached_popup', trigger=[0, 0, 80, 30], direction='down', dpr=2)
        self.verdict(base | {'popup': [0, 29.5, 80, 100]}, 'PASS')
        self.verdict(base | {'popup': [0, 29, 80, 100]}, 'FAIL')
        self.verdict(base | {'popup': [0, 30, 81, 100]}, 'FAIL')
        self.verdict(base | {'popup': [0, 32, 80, 100]}, 'FAIL')
        self.verdict(base | {'popup': [0, -100, 80, 100], 'direction': 'up'}, 'PASS')

    def test_capsule_short_fill(self):
        self.verdict(dict(kind='capsule', paint_rect=[0, 0, 2, 4], radius=1), 'PASS')
        self.verdict(dict(kind='capsule', paint_rect=[0, 0, 100, 4], radius=2), 'PASS')
        self.verdict(dict(kind='capsule', paint_rect=[0, 0, 100, 4], radius=1), 'FAIL')

    def test_fixed_hit(self):
        base = dict(kind='fixed_hit', idle=[0, 0, 36, 36])
        self.verdict(base | {'active': [0, 0, 36, 36]}, 'PASS')
        self.verdict(base | {'active': [1, 0, 36, 36]}, 'FAIL')

    def test_scroll_variant(self):
        self.verdict(dict(kind='scroll_lane', reserved_width=14), 'PASS')
        self.verdict(dict(kind='scroll_lane', reserved_width=10), 'FAIL')

    def test_segment_boundaries(self):
        base = dict(kind='classic_segment_layout', intrinsic_widths=[60, 40], all_icons=True)
        self.verdict(base | {'available': 108, 'layout': 'normal'}, 'PASS')
        self.verdict(base | {'available': 107.9, 'layout': 'compact'}, 'PASS')
        self.verdict(base | {'available': 62, 'layout': 'compact'}, 'PASS')
        self.verdict(base | {'available': 61.9, 'layout': 'overflow'}, 'PASS')
        self.verdict(base | {'available': 80, 'all_icons': False, 'layout': 'overflow'}, 'PASS')
        self.verdict(base | {'available': 62, 'layout': 'normal'}, 'FAIL')

    def test_invalid_evidence(self):
        self.verdict(dict(kind='capsule', paint_rect=[0, 0, 0, 4], radius=0), 'UNKNOWN')
        self.verdict(dict(kind='scroll_lane', reserved_width=float('nan')), 'UNKNOWN')
        self.verdict(dict(kind='scroll_lane', reserved_width=True), 'UNKNOWN')
        self.verdict(dict(kind='unrecognized'), 'UNKNOWN')
        self.verdict(dict(kind='classic_segment_layout', intrinsic_widths=[]), 'UNKNOWN')

    def test_overflowing_geometry(self):
        self.verdict(dict(kind='flush', first=[1e308, 0, 1e308, 10], second=[1e308, 0, 1, 10], axis='x'), 'UNKNOWN')

    def test_mixed_results(self):
        self.assertEqual(run(dict(kind='scroll_lane', reserved_width=14), {})['verdict'], 'UNKNOWN')
        self.assertEqual(run(dict(kind='scroll_lane', reserved_width=13), {})['verdict'], 'FAIL')

    def test_cli(self):
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / 'input.json'
            for width, code, verdict in [(14, 0, 'PASS'), (13, 2, 'FAIL'), ('unknown', 3, 'UNKNOWN')]:
                path.write_text(json.dumps({'schema': 'adf/tzaim-geometry-observation@1', 'checks': [{'kind': 'scroll_lane', 'reserved_width': width}]}))
                result = subprocess.run([sys.executable, str(Path(__file__).with_name('geometry.py')), str(path)], capture_output=True, text=True)
                self.assertEqual(result.returncode, code)
                self.assertEqual(json.loads(result.stdout)['verdict'], verdict)


if __name__ == '__main__':
    unittest.main()
