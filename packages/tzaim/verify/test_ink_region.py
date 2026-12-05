import unittest
from pixel_contrast import measure_ink_region


class InkRegionTests(unittest.TestCase):
    def test_bounds(self):
        m = bytes([0, 255, 0, 0, 0, 0, 255, 0])
        r = measure_ink_region(m, size=(4, 2))
        self.assertEqual((r['verdict'], r['bounds'], r['ink_pixels']), ('PASS', (1, 0, 2, 2), 2))

    def test_padding_clamps(self):
        self.assertEqual(measure_ink_region(b'\xff\0\0\0', size=(2, 2), padding=8)['bounds'], (0, 0, 2, 2))

    def test_disjoint_ink(self):
        m = bytes([255, 0, 0, 0, 255])
        r = measure_ink_region(m, size=(5, 1), proposed=(0, 0, 4, 1))
        self.assertEqual((r['verdict'], r['lost_pixels']), ('FAIL', 1))
        self.assertEqual(measure_ink_region(m, size=(5, 1), proposed=(0, 0, 5, 1))['verdict'], 'PASS')

    def test_single_edge_pixel(self):
        r = measure_ink_region(b'\0\0\0\xff', size=(2, 2), proposed=(1, 1, 1, 1))
        self.assertEqual((r['verdict'], r['bounds']), ('PASS', (1, 1, 1, 1)))

    def test_unknown(self):
        for mask, kw in [(b'\0', {}), (b'\x80', {}), (b'', {}), (b'\xff', {'padding': True}),
                         (b'\xff', {'proposed': (-1, 0, 1, 1)}), (b'\xff', {'proposed': (0, 0, 2, 1)}),
                         (b'\xff', {'size': (True, 1)})]:
            self.assertEqual(measure_ink_region(mask, **({'size': (1, 1)} | kw))['verdict'], 'UNKNOWN')
