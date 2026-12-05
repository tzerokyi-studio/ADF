import unittest
from io import BytesIO
from orientation_boxes import project
from PIL import Image, ImageOps


class OrientationTests(unittest.TestCase):
    def test_known_rotation(self):
        self.assertEqual(project(5, 3, 6, [(0, 0, 2, 1)]), ((3, 5), ((2, 0, 3, 2),)))

    def test_known_reflection(self):
        self.assertEqual(project(5, 3, 2, [(0, 0, 2, 1)]), ((5, 3), ((3, 0, 5, 1),)))

    def test_full_bounds(self):
        for o in range(1, 9):
            (w, h), boxes = project(5, 3, o, [(0, 0, 5, 3)])
            self.assertEqual(boxes, ((0, 0, w, h),))

    def test_inverse_and_order(self):
        src = [(0, 0, 2, 1), (1, 1, 5, 3), (0, 0, 2, 1)]
        for o, inverse in enumerate((1, 2, 3, 4, 5, 8, 7, 6), 1):
            (w, h), mapped = project(5, 3, o, src)
            self.assertEqual(project(w, h, inverse, mapped), ((5, 3), tuple(src)))

    def test_exhaustive_pillow_pixel_oracle(self):
        for o in range(1, 9):
            for x0 in range(5):
                for x1 in range(x0+1, 6):
                    for y0 in range(3):
                        for y1 in range(y0+1, 4):
                            box = (x0, y0, x1, y1)
                            image = Image.new('L', (5, 3))
                            image.paste(255, box)
                            image.getexif()[274] = o
                            out = ImageOps.exif_transpose(image)
                            self.assertEqual(project(5, 3, o, [box]), (out.size, (out.getbbox(),)))

    def test_encoded_png_orientation(self):
        image = Image.new('L', (5, 3))
        image.paste(255, (0, 1, 2, 3))
        image.getexif()[274] = 7
        encoded = BytesIO()
        image.save(encoded, format='PNG', exif=image.getexif())
        encoded.seek(0)
        with Image.open(encoded) as decoded:
            o = decoded.getexif()[274]
            out = ImageOps.exif_transpose(decoded)
            self.assertEqual(project(*decoded.size, o, [(0, 1, 2, 3)]), (out.size, (out.getbbox(),)))
            self.assertNotIn(274, out.getexif())

    def test_invalid(self):
        for o, boxes in [(0, []), (True, []), (9, []), (1, [(0, 0, 6, 2)]),
                         (1, [(1, 1, 1, 2)]), (1, [(0, 0, True, 2)]), (1, None)]:
            with self.assertRaises(ValueError):
                project(5, 3, o, boxes)
        with self.assertRaises(ValueError):
            project(0, 3, 1, [])

    def test_empty(self):
        self.assertEqual(project(5, 3, 8, []), ((3, 5), ()))
