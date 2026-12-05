import unittest
from tools.analyze.text_rank import suggest_terms


class SuggestTermsTests(unittest.TestCase):
    def test_typo_and_unchanged_query(self):
        corpus = {'a': 'dashboard analytics', 'b': 'typography'}
        self.assertEqual(suggest_terms(corpus, 'dashbaord', min_coverage=1), ['dashboard'])
        self.assertEqual(suggest_terms(corpus, 'dashboard', min_coverage=1), [])

    def test_abstain_and_empty(self):
        self.assertEqual(suggest_terms({'a': 'dashboard'}, 'xyz', min_coverage=1), [])
        self.assertEqual(suggest_terms({}, 'dashbaord', min_coverage=1), [])
        self.assertEqual(suggest_terms({'a': 'dashboard'}, '!!!', min_coverage=1), [])

    def test_candidate_must_pass_original_thresholds(self):
        self.assertEqual(suggest_terms({'a': 'dashboard'}, 'dashbaord', min_coverage=1, min_score=10), [])

    def test_deterministic_order_and_limit(self):
        a = {'1': 'cats', '2': 'cars'}
        b = dict(reversed(list(a.items())))
        self.assertEqual(suggest_terms(a, 'cas', min_coverage=1, limit=1), ['cars'])
        self.assertEqual(suggest_terms(a, 'cas', min_coverage=1), suggest_terms(b, 'cas', min_coverage=1))

    def test_invalid_boundaries(self):
        for kwargs in ({'limit': 0}, {'min_similarity': float('nan')}, {'min_similarity': True}):
            with self.assertRaises(ValueError):
                suggest_terms({}, 'x', min_coverage=1, **kwargs)


    def test_scoped_adapter_opt_in_and_deprecated_exclusion(self):
        from unittest.mock import patch
        from packages.tzaim.design.resource_lookup import ranked_discover
        records = {'dashboard': {}, 'dashbaord': {'status': 'deprecated'}}
        with patch('packages.tzaim.design.resource_lookup._load', return_value=(records, {})):
            normal = ranked_discover('style', 'dashbaord', min_coverage=1)
            self.assertEqual(normal['status'], 'UNKNOWN')
            self.assertNotIn('suggestions', normal)
            hinted = ranked_discover('style', 'dashbaord', min_coverage=1, suggestions=True)
            self.assertEqual(hinted['status'], 'UNKNOWN')
            self.assertEqual(hinted['matches'], [])
            self.assertEqual(hinted['suggestions'], ['dashboard'])
            matched = ranked_discover('style', 'dashboard', min_coverage=1, suggestions=True)
            self.assertEqual(matched['status'], 'MATCHED')
            self.assertNotIn('suggestions', matched)


if __name__ == '__main__':
    unittest.main()
