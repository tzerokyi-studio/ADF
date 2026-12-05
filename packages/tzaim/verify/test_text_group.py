import unittest
from geometry import heading_group, text_line_measure


class TextGroupTests(unittest.TestCase):
    def test_group(self):
        c = dict(complete=True, previous=[0, 0, 80, 20], heading=[0, 36, 70, 10],
                 content=[0, 50, 90, 30], minimum_gap_difference=8)
        self.assertTrue(heading_group(c)[0])
        self.assertFalse(heading_group(c | {'heading': [0, 28, 70, 10]})[0])
        self.assertFalse(heading_group(c | {'content': [0, 60, 90, 30]})[0])

    def test_group_unknown(self):
        c = dict(complete=True, previous=[0, 0, 80, 20], heading=[0, 36, 70, 10],
                 content=[0, 50, 90, 30], minimum_gap_difference=8)
        for patch in ({'complete': False}, {'heading': [100, 36, 70, 10]},
                      {'content': [0, 40, 90, 30]}, {'minimum_gap_difference': True},
                      {'previous': [1e308, 0, 1e308, 20]}):
            with self.assertRaises(ValueError):
                heading_group(c | patch)

    def test_spanning_heading_does_not_join_separate_columns(self):
        c = dict(complete=True, previous=[0, 0, 40, 20], heading=[0, 36, 100, 10],
                 content=[60, 50, 40, 30], minimum_gap_difference=8)
        with self.assertRaises(ValueError):
            heading_group(c)
        with self.assertRaises(ValueError):
            heading_group(c | {'content': [40, 50, 40, 30]})
        self.assertTrue(heading_group(c | {'content': [30, 50, 40, 30]})[0])

    def test_measure(self):
        c = dict(complete=True, line_widths=[90, 80], maximum_width=100)
        self.assertTrue(text_line_measure(c)[0])
        self.assertFalse(text_line_measure(c | {'line_widths': [101, 20]})[0])
        self.assertTrue(text_line_measure(c | {'line_widths': [90, 10]})[0])
        self.assertFalse(text_line_measure(c | {'line_widths': [90, 10], 'minimum_tail_ratio': .4})[0])
        self.assertTrue(text_line_measure(c | {'minimum_tail_ratio': .4})[0])

    def test_measure_unknown(self):
        c = dict(complete=True, line_widths=[90, 80], maximum_width=100)
        for patch in ({'complete': False}, {'line_widths': []}, {'line_widths': [0]},
                      {'line_widths': [float('nan')]}, {'maximum_width': False},
                      {'minimum_tail_ratio': 2}, {'line_widths': [90], 'minimum_tail_ratio': .4}):
            with self.assertRaises(ValueError):
                text_line_measure(c | patch)
