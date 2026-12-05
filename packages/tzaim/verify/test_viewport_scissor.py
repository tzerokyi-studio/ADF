import unittest
from geometry import evaluate


def check(outer, radius, content):
    return evaluate({'schema': 'adf/tzaim-geometry-observation@1', 'checks': [
        {'kind': 'viewport_scissor', 'outer': outer, 'radius': radius,
         'content': content}]}, {})['verdict']


class ViewportScissorTests(unittest.TestCase):
    def test_normal_and_small_viewports(self):
        self.assertEqual(check([12, 8, 640, 480], 12,
                               [16.51472, 12.51472, 630.97056, 470.97056]), 'PASS')
        self.assertEqual(check([12, 8, 20, 18], 9,
                               [15.63604, 11.63604, 12.72792, 10.72792]), 'PASS')

    def test_square_clip_and_incorrect_radius_rejected(self):
        outer = [12, 8, 640, 480]
        good = [16.51472, 12.51472, 630.97056, 470.97056]
        for radius, content in [(12, outer), (10, good), (12, [12, 8, 630, 470]),
                                (12, [16.51472, 12.51472, 630.97056, 471.5])]:
            self.assertEqual(check(outer, radius, content), 'FAIL')

    def test_invalid_or_degenerate_observation(self):
        for radius in (True, -1, float('nan')):
            self.assertEqual(check([0, 0, 100, 100], radius, [5, 5, 90, 90]), 'UNKNOWN')
        self.assertEqual(check([0, 0, .5, .5], .25, [0, 0, .5, .5]), 'UNKNOWN')
        self.assertEqual(check([0, 0, 100, 100], 12, [0, 0, 0, 10]), 'UNKNOWN')
