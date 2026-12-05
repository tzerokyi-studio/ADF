import unittest
from focus_cycle import assess


class FocusTests(unittest.TestCase):
    def check(self, f, b, restored='open'):
        return assess(['a', 'b', 'c'], f, b, opener='open', restored=restored)

    def test_cycle(self):
        self.assertEqual(self.check('a b c a'.split(), 'a c b a'.split())['verdict'], 'PASS')

    def test_trap_misses_target(self):
        self.assertEqual(self.check(['a','b','a','b'], ['a','b','a','b'])['verdict'], 'FAIL')

    def test_wrong_reverse(self):
        self.assertIn('direction_mismatch', self.check(['a','b','c','a'], ['a','b','c','a'])['issues'])

    def test_escape_with_missing(self):
        r = self.check(['a','outside'], None)
        self.assertEqual(r['verdict'], 'FAIL')
        self.assertIn('forward:escape', r['issues'])
        self.assertTrue(r['unknown'])

    def test_missing(self):
        self.assertEqual(self.check(['a','b',None,'a'], None)['verdict'], 'UNKNOWN')

    def test_restore(self):
        self.assertIn('restoration', self.check(['a','b','c','a'], ['a','c','b','a'], 'other')['issues'])
        self.assertEqual(self.check(['a','b','c','a'], ['a','c','b','a'], None)['verdict'], 'UNKNOWN')

    def test_single_target(self):
        self.assertEqual(assess(['a'], ['a','a'], ['a','a'], opener='open', restored='open')['verdict'], 'PASS')

    def test_invalid_scope(self):
        self.assertEqual(assess(['a','a'], [], [], opener='open', restored='open')['verdict'], 'UNKNOWN')
