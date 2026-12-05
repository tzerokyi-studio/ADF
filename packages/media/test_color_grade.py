import unittest
from color_grade import SPACE, cube_text, fit_patch_match, transform


class GradeTests(unittest.TestCase):
    def fit(self, pairs, **kwargs):
        return fit_patch_match(pairs, source_space=SPACE, target_space=SPACE,
                               max_gain_spread=.1, **kwargs)

    def test_fit_and_identity(self):
        src = [(0.3, 0.4, 0.5), (0.4, 0.5, 0.6)]
        ref = [transform(p, (1.4, .9, .8))[0] for p in src]
        result = self.fit([(src, ref), (src, ref)])
        self.assertEqual(result['status'], 'IMPROVED')
        self.assertLess(result['after'][0], 1e-9)
        self.assertEqual(self.fit([(src, src)])['status'], 'IDENTITY')

    def test_unknown_split_guard(self):
        src = [(0.3, 0.4, 0.5)]
        ref = [(0.5, 0.5, 0.5)]
        self.assertEqual(fit_patch_match([], source_space='log', target_space=SPACE,
                         max_gain_spread=.1)['status'], 'UNKNOWN')
        self.assertEqual(self.fit([])['status'], 'UNKNOWN')
        self.assertEqual(self.fit([(src, ref), (src, src)])['status'], 'SPLIT')
        result = self.fit([(src, ref)], guard_pixels=[(1., 1., 1.)])
        self.assertEqual(result['after'][2], 0)
        self.assertEqual(result['status'], 'IDENTITY')

    def test_gamut_and_cube(self):
        out, overflow, compressed = transform((1., 0., 0.), (2., 1., 1.))
        self.assertFalse(overflow)
        self.assertTrue(compressed)
        self.assertTrue(all(0 <= v <= 1 for v in out))
        self.assertTrue(transform((1., 1., 1.), (2., 2., 2.))[1])
        rows = cube_text(size=2).splitlines()[3:]
        self.assertEqual(len(rows), 8)
        self.assertEqual(tuple(map(float, rows[1].split())), (1., 0., 0.))
        self.assertEqual(tuple(map(float, rows[-1].split())), (1., 1., 1.))
        with self.assertRaises(ValueError):
            cube_text(size=1)
        with self.assertRaises(ValueError):
            transform((float('nan'), 0., 0.))


if __name__ == '__main__':
    unittest.main()
