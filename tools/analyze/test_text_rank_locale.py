import unittest
from unittest.mock import patch
from tools.analyze.text_rank import rank, suggest_terms
from packages.tzaim.design.resource_lookup import ranked_discover


class LocaleRankTests(unittest.TestCase):
    def test_opt_in_bilingual_and_symmetric(self):
        docs = {'a': 'dashboard', 'b': 'typography'}
        self.assertEqual(rank(docs, '대시보드', min_coverage=1)['status'], 'UNKNOWN')
        self.assertEqual(rank(docs, '대시보드', min_coverage=1,
                              aliases={'대시보드': 'dashboard'})['matches'][0]['key'], 'a')
        self.assertEqual(rank({'a': 'Ａ１１Ｙ'}, 'accessibility', min_coverage=1,
                              aliases={'a11y': 'accessibility'})['status'], 'MATCHED')

    def test_longest_boundary_and_single_pass(self):
        aliases = {'dark': 'night', 'dark mode': 'dark'}
        self.assertEqual(rank({'a': 'dark mode'}, 'dark mode', min_coverage=1,
                              aliases=aliases)['status'], 'MATCHED')
        self.assertEqual(rank({'a': 'night'}, 'dark mode', min_coverage=1,
                              aliases=aliases)['status'], 'UNKNOWN')
        self.assertEqual(rank({'a': 'navigation'}, 'navbar', min_coverage=1,
                              aliases={'nav': 'navigation'})['status'], 'UNKNOWN')

    def test_arabic_marks_opt_in(self):
        docs = {'a': 'dashboard'}
        self.assertEqual(rank(docs, 'لَوْحَة تَحَكُّم', min_coverage=1,
                              aliases={'لوحة تحكم': 'dashboard'}, arabic_marks=True)['status'], 'MATCHED')
        self.assertEqual(rank(docs, 'لَوْحَة تَحَكُّم', min_coverage=1,
                              aliases={'لوحة تحكم': 'dashboard'})['status'], 'UNKNOWN')

    def test_invalid_normalized_collisions(self):
        for aliases in ({'A': 'one', 'Ａ': 'two'}, {' ': 'one'}, {'a': ''}, {'a': 1}):
            with self.assertRaises(ValueError):
                rank({'a': 'one'}, 'a', min_coverage=1, aliases=aliases)

    def test_suggestions_use_same_normalization(self):
        self.assertEqual(suggest_terms({'a': '대시보드'}, 'dashbaord', min_coverage=1,
                                       aliases={'대시보드': 'dashboard'}), ['dashboard'])

    def test_scoped_adapter(self):
        records = {'dashboard': {}, '대시보드': {'status': 'deprecated'}}
        with patch('packages.tzaim.design.resource_lookup._load', return_value=(records, {})):
            out = ranked_discover('style', '대시보드', min_coverage=1,
                                  aliases={'대시보드': 'dashboard'})
            self.assertEqual([m['key'] for m in out['matches']], ['dashboard'])


if __name__ == '__main__':
    unittest.main()
