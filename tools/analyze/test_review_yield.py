import unittest
from fractions import Fraction
from review_yield import summarize, judge_agreement


class ReviewYieldTests(unittest.TestCase):
    def test_duplicate_does_not_inflate_recall_and_false_claim_costs_precision(self):
        defects = {'a': 'IN_DIFF', 'b': 'OUTSIDE_DIFF'}
        claims = {'1': ('MATCH', 'a'), '2': ('MATCH', 'a'), '3': ('FALSE', None)}
        r = summarize(defects, claims, complete=True)
        self.assertEqual(r['overall']['recall'], Fraction(1, 2))
        self.assertEqual(r['duplicate_matches'], 1)
        self.assertEqual(r['claim_precision'], Fraction(2, 3))
        self.assertEqual(r['by_scope']['OUTSIDE_DIFF']['recall'], 0)

    def test_scope_and_valid_unplanted_issue(self):
        r = summarize({'a': 'IN_DIFF', 'b': 'OUTSIDE_DIFF', 'c': 'OUTSIDE_DIFF'},
                      {'1': ('MATCH', 'b'), '2': ('VALID_OTHER', None)}, complete=True)
        self.assertEqual(r['by_scope']['OUTSIDE_DIFF']['recall'], Fraction(1, 2))
        self.assertEqual(r['overall']['recall'], Fraction(1, 3))
        self.assertEqual(r['claim_precision'], 1)

    def test_no_planted_defects_clean_control(self):
        r = summarize({}, {'1': ('FALSE', None)}, complete=True)
        self.assertIsNone(r['overall']['recall'])
        self.assertEqual(r['claim_precision'], 0)
        self.assertIsNone(summarize({}, {}, complete=True)['claim_precision'])

    def test_complete_empty_report_is_a_miss(self):
        r = summarize({'a': 'IN_DIFF'}, {}, complete=True)
        self.assertEqual(r['overall']['recall'], 0)
        self.assertIsNone(r['claim_precision'])
        self.assertIsNone(r['by_scope']['OUTSIDE_DIFF']['recall'])

    def test_unknown_or_incomplete_not_a_miss(self):
        for claims, complete in [({'1': ('UNKNOWN', None)}, True), ({}, False)]:
            r = summarize({'a': 'IN_DIFF'}, claims, complete=complete)
            self.assertIsNone(r['overall']['recall'])
            self.assertIsNone(r['claim_precision'])

    def test_invalid_inputs(self):
        for defects, claims, complete in [({'a': 'OTHER'}, {}, True),
                                         ({'': 'IN_DIFF'}, {}, True),
                                         ({}, {'1': ('MATCH', 'x')}, True),
                                         ({}, {'1': ('FALSE', 'x')}, True),
                                         ({}, {'1': ('PASS', None)}, True),
                                         ({}, {'1': ([], None)}, True),
                                         ({}, {'': ('FALSE', None)}, True),
                                         ({}, {}, 1)]:
            with self.subTest(defects=defects, claims=claims, complete=complete), self.assertRaises(ValueError):
                summarize(defects, claims, complete=complete)

    def test_same_recall_different_review_precision(self):
        defects = {'a': 'OUTSIDE_DIFF'}
        concise = summarize(defects, {'1': ('MATCH', 'a')}, complete=True)
        noisy = summarize(defects, {'1': ('MATCH', 'a'), '2': ('FALSE', None)}, complete=True)
        self.assertEqual(concise['overall'], noisy['overall'])
        self.assertEqual((concise['claim_precision'], noisy['claim_precision']), (1, Fraction(1, 2)))


    def test_judge_agreement_per_arm_exposes_masked_failure(self):
        labels = {f'a{i}': ('a', str(i % 2), str(i % 2)) for i in range(20)}
        labels.update({'b0': ('b', '0', '1'), 'b1': ('b', '1', '0')})
        result = judge_agreement(['a', 'b'], labels, complete=True)
        self.assertEqual(result['overall']['kappa'], Fraction(9, 11))
        self.assertEqual(result['by_arm']['a']['kappa'], 1)
        self.assertEqual(result['by_arm']['b']['kappa'], -1)

    def test_judge_agreement_unknown_and_constant(self):
        self.assertIsNone(judge_agreement(['a'], {'1': ('a', 'yes', 'yes')},
                                          complete=True)['overall']['kappa'])
        labels = {'1': ('a', 'yes', 'yes'), '2': ('a', 'no', 'no')}
        self.assertIsNone(judge_agreement(['a'], labels, complete=False)['overall']['kappa'])
        absent = judge_agreement(['a', 'b'], labels, complete=True)
        self.assertIsNone(absent['by_arm']['b']['kappa'])
        self.assertIsNone(absent['overall']['kappa'])
        labels['3'] = ('a', 'yes', None)
        self.assertIsNone(judge_agreement(['a'], labels, complete=True)['overall']['kappa'])

    def test_judge_agreement_invalid(self):
        for arms, labels in (([], {}), (['a', 'a'], {}), (['a'], {'1': ('b', 'x', 'x')}),
                             (['a'], {'1': ('a', True, 'x')})):
            with self.assertRaises(ValueError):
                judge_agreement(arms, labels, complete=True)
