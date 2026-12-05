import unittest
from context_coverage import context_coverage


class ContextCoverageTests(unittest.TestCase):
    def setUp(self):
        self.gold = {'header': ['a', 'b'], 'later': ['c', 'd']}
        self.yes = ['a', 'b', 'c', 'd']
        self.no = ['noise']

    def measure(self, context):
        return context_coverage(self.gold, self.yes, self.no, context)

    def test_same_aggregate_hides_lost_topic(self):
        header = self.measure([('a', 'official'), ('b', 'official')])
        split = self.measure([('a', 'official'), ('c', 'official')])
        self.assertEqual(header['required_recall'], split['required_recall'])
        self.assertEqual(header['unique_precision'], (2, 2))
        self.assertEqual(header['topic_recall'], {'header': (2, 2), 'later': (0, 2)})
        self.assertEqual(split['topic_recall'], {'header': (1, 2), 'later': (1, 2)})

    def test_duplicate_noise_uses_context_slots(self):
        r = self.measure([('a', 'official'), ('noise', 'template'), ('noise', 'template')])
        self.assertEqual(r['unique_precision'], (1, 2))
        self.assertEqual(r['source_slots'], {'official': 1, 'template': 2})
        self.assertEqual(r['unique_source_chunks'], {'official': 1, 'template': 1})
        self.assertEqual(r['missing_by_topic']['later'], ['c', 'd'])

    def test_unjudged_and_empty_are_not_perfect_precision(self):
        r = self.measure([('a', 'official'), ('unknown', 'other')])
        self.assertIsNone(r['unique_precision'])
        self.assertEqual(r['unjudged'], ['unknown'])
        empty = self.measure([])
        self.assertIsNone(empty['unique_precision'])
        self.assertEqual(empty['required_recall'], (0, 4))

    def test_invalid_judgments_refuse(self):
        with self.assertRaises(ValueError):
            context_coverage(self.gold, self.yes, ['a'], [])
        with self.assertRaises(ValueError):
            context_coverage({'topic': ['unjudged']}, self.yes, self.no, [])
        with self.assertRaises(ValueError):
            self.measure([('a', 'official'), ('a', 'other')])


if __name__ == '__main__':
    unittest.main()
