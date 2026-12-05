import unittest
from geometry import TOKENS, evaluate
import json

T = json.loads(TOKENS.read_text())


def check(viewport, track):
    return evaluate({'schema': 'adf/tzaim-geometry-observation@1', 'checks': [
        {'kind': 'panel_scroll_track', 'viewport': viewport, 'track': track}]}, T)['verdict']


class ScrollTrackTests(unittest.TestCase):
    def test_normal_and_short_panels(self):
        self.assertEqual(check([20, 40, 4, 100], [20, 52, 4, 76]), 'PASS')
        self.assertEqual(check([20, 40, 4, 20], [20, 48, 4, 4]), 'PASS')
        self.assertEqual(check([0, 0, 4, 1], [0, .4, 4, .2]), 'PASS')

    def test_no_horizontal_shift_or_unbounded_inset(self):
        for track in ([21, 52, 4, 76], [20, 52, 3, 76], [20, 40, 4, 100], [20, 52, 4, 77]):
            self.assertEqual(check([20, 40, 4, 100], track), 'FAIL')
        self.assertEqual(check([20, 40, 4, 20], [20, 46, 4, 8]), 'FAIL')

    def test_invalid_geometry(self):
        for track in ([20, 48, 4, 0], [20, 48, True, 4], [20, 48, 4, float('nan')]):
            self.assertEqual(check([20, 40, 4, 20], track), 'UNKNOWN')
