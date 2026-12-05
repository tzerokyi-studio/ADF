import unittest
from text_equivalence import assess


class TextTests(unittest.TestCase):
    def test_canonical_hangul(self):
        r = assess({'a': '한'}, {'a': '\u1112\u1161\u11ab'})
        self.assertEqual((r['verdict'], r['canonical_only']), ('PASS', ['a']))

    def test_yoruba_marks(self):
        self.assertEqual(assess({'a': 'ọ́'}, {'a': 'o\u0323\u0301'})['verdict'], 'PASS')
        self.assertEqual(assess({'a': 'ọ́'}, {'a': 'o'})['verdict'], 'FAIL')

    def test_compatibility_not_canonical(self):
        for a, b in [('Ａ', 'A'), ('①', '1'), ('ﬁ', 'fi'), ('Straße', 'strasse')]:
            self.assertEqual(assess({'a': a}, {'a': b})['verdict'], 'FAIL')

    def test_invisible_changes(self):
        for a, b in [('👩\u200d💻', '👩💻'), ('✈️', '✈'), ('a b', 'ab')]:
            self.assertEqual(assess({'a': a}, {'a': b})['verdict'], 'FAIL')

    def test_keys_exact(self):
        r = assess({'é': 'a'}, {'e\u0301': 'a'})
        self.assertEqual(r['issues'], [('e\u0301', 'unexpected_id'), ('é', 'missing_id')])

    def test_invalid(self):
        for bad in ({'a': '\ud800'}, {'a': None}, {1: 'a'}, []):
            self.assertEqual(assess(bad, {})['verdict'], 'UNKNOWN')
