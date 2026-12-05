import unittest
from tools.analyze.text_rank import rank, suggest_terms


class ResultCoverageTests(unittest.TestCase):
    def test_distributed_terms_do_not_count_as_one_hit(self):
        docs = {'a': 'frosted', 'b': 'glass'}
        self.assertEqual(rank(docs, 'frosted glass', min_coverage=1)['status'], 'MATCHED')
        out = rank(docs, 'frosted glass', min_coverage=1, min_result_coverage=1)
        self.assertEqual(out['coverage'], 1)
        self.assertEqual(out['status'], 'UNKNOWN')
        self.assertEqual(out['matches'], [])

    def test_filter_before_limit_and_margin(self):
        docs = {'a': 'glass ' * 20, 'b': 'frosted glass', 'c': 'frosted'}
        out = rank(docs, 'frosted glass', min_coverage=1, min_result_coverage=1, limit=1)
        self.assertEqual([m['key'] for m in out['matches']], ['b'])
        self.assertEqual(out['margin'], out['top_score'])
        self.assertFalse(out['truncated'])

    def test_normalized_terms_and_duplicate_words(self):
        docs = {'a': 'dashboard analytics', 'b': 'dashboard'}
        out = rank(docs, '대시보드 analytics analytics', min_coverage=1,
                   aliases={'대시보드': 'dashboard'}, min_result_coverage=1)
        self.assertEqual([m['key'] for m in out['matches']], ['a'])

    def test_invalid_thresholds(self):
        for value in (-1, 1.1, True, float('nan')):
            with self.assertRaises(ValueError):
                rank({}, 'x', min_coverage=0, min_result_coverage=value)

    def test_suggestions_remain_opt_in_retry(self):
        docs = {'a': 'dashboard'}
        self.assertEqual(suggest_terms(docs, 'dashbaord', min_coverage=1,
                                       min_result_coverage=1), ['dashboard'])

    def test_real_catalog_font_identity(self):
        from packages.tzaim.design.resource_lookup import ranked_discover
        out = ranked_discover('font', 'Noto Sans KR', min_coverage=1,
                              min_result_coverage=1, limit=3)
        self.assertIn('Noto Sans KR', [m['key'] for m in out['matches']])


if __name__ == '__main__':
    unittest.main()
