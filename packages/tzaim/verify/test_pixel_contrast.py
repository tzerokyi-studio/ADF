import unittest
from fractions import Fraction
from PIL import Image
from pixel_contrast import assess


class PixelContrastTests(unittest.TestCase):
    def check(self, painted, backdrop, mask=b'\xff', threshold=Fraction(9,2), complete=True):
        return assess(painted, backdrop, mask, size=(len(mask), 1),
                      threshold=threshold, complete=complete)

    def test_black_white(self):
        r = self.check(b'\0'*3, b'\xff'*3)
        self.assertAlmostEqual(r['minimum'], 21)
        self.assertEqual(r['verdict'], 'PASS')

    def test_same_color(self):
        self.assertEqual(self.check(b'\x88'*3, b'\x88'*3)['verdict'], 'FAIL')

    def test_actual_alpha_composite(self):
        bg = Image.new('RGBA', (2, 1))
        bg.putdata([(0,0,0,255), (255,255,255,255)])
        overlay = Image.new('RGBA', (2,1), (255,255,255,128))
        actual = Image.alpha_composite(bg, overlay).convert('RGB')
        self.assertEqual([actual.getpixel((x, 0)) for x in range(2)], [(128,128,128), (255,255,255)])
        r = self.check(actual.tobytes(), bg.convert('RGB').tobytes(), b'\xff\xff')
        self.assertEqual((r['verdict'], r['minimum'], r['worst']), ('FAIL', 1.0, (1,0)))
        self.assertEqual(self.check(actual.tobytes(), bg.convert('RGB').tobytes(), b'\xff\0')['verdict'], 'PASS')

    def test_low_luminance_branch(self):
        r = self.check(bytes([10]*3), bytes([0]*3), threshold=Fraction(2))
        self.assertAlmostEqual(r['minimum'], ((10/255)/12.92 + .05)/.05)

    def test_partial(self):
        self.assertEqual(self.check(b'\0'*3,b'\xff'*3,complete=False)['verdict'], 'UNKNOWN')
        self.assertEqual(self.check(b'\0'*3,b'\0'*3,complete=False)['verdict'], 'FAIL')

    def test_borderline(self):
        self.assertEqual(self.check(b'\0'*3,b'\xff'*3,threshold=21)['verdict'], 'UNKNOWN')

    def test_empty_or_invalid(self):
        for p,b,m in [(b'',b'',b'\xff'),(b'\0'*3,b'\0'*3,b'\x80'),(b'\0'*3,b'\0'*3,b'\0')]:
            self.assertIsNone(self.check(p,b,m)['minimum'])
        self.assertEqual(self.check(b'\0'*3,b'\xff'*3,threshold=True)['verdict'], 'UNKNOWN')

    def test_row_major_coordinate(self):
        r = assess(b'\0'*12,b'\xff'*9+b'\0'*3,b'\xff'*4,size=(2,2),threshold=4,complete=True)
        self.assertEqual(r['worst'], (1,1))
        self.assertEqual(r['samples'], 4)
