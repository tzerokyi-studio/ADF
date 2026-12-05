import unittest
from fractions import Fraction
from PIL import Image, ImageDraw, ImageFont
from pixel_contrast import assess, assess_visibility


class VisibilityTests(unittest.TestCase):
    def check(self, req, vis, allowed=0, complete=True):
        return assess_visibility(bytes(req), bytes(vis), size=(len(req), 1),
                                 allowed_loss=allowed, complete=complete)

    def test_visible(self):
        self.assertEqual(self.check([255, 0], [255, 0])['verdict'], 'PASS')

    def test_covered(self):
        r = self.check([255, 255], [255, 0])
        self.assertEqual((r['verdict'], r['covered'], r['first_covered']), ('FAIL', 1, (1, 0)))

    def test_partial(self):
        self.assertEqual(self.check([255], [255], complete=False)['verdict'], 'UNKNOWN')
        self.assertEqual(self.check([255], [0], complete=False)['verdict'], 'FAIL')

    def test_unresolved(self):
        self.assertEqual(self.check([255], [128])['verdict'], 'UNKNOWN')
        self.assertEqual(self.check([255, 255], [0, 128])['verdict'], 'FAIL')

    def test_explicit_tolerance(self):
        self.assertEqual(self.check([255, 255], [0, 255], allowed=1)['verdict'], 'PASS')
        self.assertEqual(self.check([255], [0], allowed=1)['verdict'], 'UNKNOWN')

    def test_invalid(self):
        for req, vis in [([0], [255]), ([1], [255]), ([255], [1]), ([255], [])]:
            self.assertEqual(self.check(req, vis)['verdict'], 'UNKNOWN')
        self.assertEqual(self.check([255], [255], allowed=True)['verdict'], 'UNKNOWN')

    def test_paint_mask(self):
        size = (120, 40)
        ink = Image.new('L', size)
        ImageDraw.Draw(ink).text((6, 6), 'Settings', font=ImageFont.load_default(size=22), fill=255)
        required = ink.point(lambda v: 255 if v >= 128 else 0)
        visible = Image.new('L', size, 255)
        ImageDraw.Draw(visible).rectangle((0, 0, 45, 39), fill=0)
        r = assess_visibility(required.tobytes(), visible.tobytes(), size=size, allowed_loss=0, complete=True)
        self.assertEqual(r['verdict'], 'FAIL')
        self.assertGreater(r['covered'], 0)
        self.assertLess(r['covered'], r['required'])
        border = Image.new('L', size, 255)
        ImageDraw.Draw(border).rectangle((0, 0, 119, 39), outline=0, width=1)
        self.assertEqual(assess_visibility(required.tobytes(), border.tobytes(), size=size,
                                         allowed_loss=0, complete=True)['verdict'], 'PASS')

    def test_glass_contrast_existing_owner(self):
        bg = Image.new('RGBA', (2, 1))
        bg.putdata([(0, 0, 0, 255), (255, 255, 255, 255)])
        glass = Image.alpha_composite(bg, Image.new('RGBA', (2, 1), (255, 255, 255, 64)))
        fg = Image.new('RGB', (2, 1), (255, 255, 255))
        r = assess(fg.tobytes(), glass.convert('RGB').tobytes(), b'\xff\xff',
                   size=(2, 1), threshold=Fraction(9, 2), complete=True)
        self.assertEqual((r['verdict'], r['worst']), ('FAIL', (1, 0)))
        self.assertEqual(assess(fg.tobytes(), glass.convert('RGB').tobytes(), b'\xff\0',
                               size=(2, 1), threshold=Fraction(9, 2), complete=False)['verdict'], 'UNKNOWN')


if __name__ == '__main__':
    unittest.main()
