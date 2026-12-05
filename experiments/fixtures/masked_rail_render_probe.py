"""Optional SVG raster probe for the fixed-diameter masked rail contract."""
import importlib.util
from io import BytesIO
import unittest


@unittest.skipUnless(importlib.util.find_spec('cairosvg') and importlib.util.find_spec('PIL'),
                     'optional CairoSVG and Pillow required')
class MaskedRailRenderTests(unittest.TestCase):
    def render(self, fraction):
        import cairosvg
        from PIL import Image
        x, y, w, h = 10, 10, 100, 8
        width = w * fraction
        fill = ''
        if fraction > 0:
            fill = (f'<rect x="{x + min(0, width - h)}" y="{y}" '
                    f'width="{max(h, width)}" height="{h}" rx="4" '
                    'fill="white" clip-path="url(#rail)"/>')
        svg = ('<svg xmlns="http://www.w3.org/2000/svg" width="120" height="28">'
               '<defs><clipPath id="rail"><rect x="10" y="10" width="100" height="8" rx="4"/>'
               f'</clipPath></defs>{fill}</svg>')
        return Image.open(BytesIO(cairosvg.svg2png(bytestring=svg.encode(), scale=16))).convert('RGBA').getchannel('A')

    def test_actual_clipped_pixels(self):
        full = self.render(1)
        self.assertIsNone(self.render(0).getbbox())
        previous = None
        for fraction in (0.02, 0.04, 0.08, 0.5, 1):
            mask = self.render(fraction)
            bounds = mask.getbbox()
            self.assertIsNotNone(bounds)
            self.assertLessEqual(abs(bounds[0] - 160), 1)
            self.assertLessEqual(abs(bounds[2] - (10 + 100 * fraction) * 16), 1)
            solid = {i for i, v in enumerate(mask.tobytes()) if v >= 250}
            self.assertTrue(solid <= {i for i, v in enumerate(full.tobytes()) if v > 0})
            if previous is not None:
                self.assertTrue(previous <= solid)
            previous = solid
        self.assertEqual(self.render(1).tobytes(), full.tobytes())


if __name__ == '__main__':
    unittest.main(verbosity=2)
