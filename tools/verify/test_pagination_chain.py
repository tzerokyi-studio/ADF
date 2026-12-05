import unittest
from pagination_chain import assess


def page(request, next_cursor, ids, snapshot='s1'):
    return dict(request=request, next=next_cursor, ids=ids, snapshot=snapshot)


class PaginationTests(unittest.TestCase):
    def check(self, pages, expected=None):
        return assess(pages, snapshot='s1', expected_ids=expected)

    def test_complete_with_empty_middle(self):
        p = [page(None, 'a', ['1']), page('a', 'b', []), page('b', None, ['2'])]
        r = self.check(p, ['2', '1'])
        self.assertEqual((r['chain'], r['coverage']), ('PASS', 'PASS'))

    def test_chain_not_coverage(self):
        r = self.check([page(None, None, ['1'])])
        self.assertEqual((r['chain'], r['coverage']), ('PASS', 'UNKNOWN'))

    def test_same_count_wrong_ids(self):
        r = self.check([page(None, None, ['1', '3'])], ['1', '2'])
        self.assertEqual((r['chain'], r['coverage']), ('PASS', 'FAIL'))
        self.assertEqual((r['missing'], r['unexpected']), (['2'], ['3']))

    def test_duplicate_within_or_across_pages(self):
        for p in ([page(None, None, ['1', '1'])],
                  [page(None, 'a', ['1']), page('a', None, ['1'])]):
            r = self.check(p)
            self.assertEqual((r['chain'], r['duplicates']), ('FAIL', ['1']))

    def test_cycle_and_skipped_cursor(self):
        for p in ([page(None, 'a', []), page('a', 'a', [])],
                  [page(None, 'a', []), page('b', None, [])],
                  [page(None, None, []), page(None, None, [])]):
            self.assertEqual(self.check(p)['chain'], 'FAIL')

    def test_snapshot_changes_or_missing(self):
        self.assertEqual(self.check([page(None, None, [], 's2')])['chain'], 'FAIL')
        self.assertEqual(self.check([page(None, None, [], None)])['chain'], 'UNKNOWN')

    def test_truncated_trace(self):
        for p in ([], [page(None, 'a', ['1'])], [page(None, 'a', []), {}]):
            r = self.check(p, ['1'])
            self.assertEqual((r['chain'], r['coverage']), ('UNKNOWN', 'UNKNOWN'))

    def test_explicit_empty_inventory(self):
        r = self.check([page(None, None, [])], [])
        self.assertEqual((r['chain'], r['coverage']), ('PASS', 'PASS'))

    def test_invalid_expected_inventory(self):
        for inventory in (['1', '1'], [1], '1'):
            self.assertTrue(self.check([page(None, None, [])], inventory)['invalid'])

    def test_known_failure_survives_missing(self):
        r = self.check([page(None, 'a', ['1', '1']), {}])
        self.assertEqual(r['chain'], 'FAIL')
        self.assertTrue(r['unknown'])


if __name__ == '__main__':
    unittest.main()
