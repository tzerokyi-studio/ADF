import unittest
from github_project import next_item_page, reconcile_item_batch


class ProjectPageTests(unittest.TestCase):
    def setUp(self):
        self.request = dict(method='list_project_items', owner='team',
                            owner_type='org', project_number=2,
                            query='is:issue state:open', fields=['123'], perPage=10)

    def page(self, more, cursor=None):
        return dict(items=[], pageInfo=dict(hasNextPage=more, nextCursor=cursor))

    def test_scope_kept_and_terminal(self):
        r = self.request
        p = next_item_page(r, self.page(True, 'a'))
        self.assertEqual(p, dict(r, after='a'))
        p['fields'].append('456')
        self.assertEqual(r['fields'], ['123'])
        p = next_item_page(r, self.page(True, 'a'))
        q = next_item_page(p, self.page(True, 'b'))
        self.assertEqual(q, dict(r, after='b'))
        self.assertIsNone(next_item_page(q, self.page(False), ['a']))

    def test_unknown_and_cycles(self):
        for page in ({}, {'items': []}, self.page(True), self.page('true', 'a')):
            with self.assertRaises(ValueError):
                next_item_page(self.request, page)
        for cursor in ('a', 'b'):
            with self.assertRaises(ValueError):
                next_item_page(dict(self.request, after='b'), self.page(True, cursor), ['a'])

    def test_scope_rejections(self):
        for patch in (dict(field_names=['Status']), dict(perPage=51), dict(before='a'),
                      dict(project_number=True), dict(fields=['x','x'])):
            with self.assertRaises(ValueError):
                next_item_page(dict(self.request, **patch), self.page(True, 'a'))


    def test_typed_page_envelope_and_wrong_method(self):
        p = self.page(True, 'a')
        typed = dict(method='list_project_items', items=p)
        self.assertEqual(next_item_page(self.request, typed), dict(self.request, after='a'))
        with self.assertRaises(ValueError):
            next_item_page(self.request, dict(method='list_project_fields', items=p))
        self.assertIsNone(next_item_page(self.request, dict(method='list_project_items',
                                                           items=self.page(False))))


class ProjectBatchTests(unittest.TestCase):
    def payload(self):
        return dict(total=3, succeeded=1, failed=1, unknown=1, results=[
            dict(index=2, status='unknown', ref=dict(node_id='C'),
                 error=dict(code='mutation_unconfirmed', message='transport')),
            dict(index=0, status='succeeded', ref=dict(node_id='A'), item=dict(node_id='A')),
            dict(index=1, status='failed', ref=dict(node_id='B'),
                 error=dict(code='invalid_item_ref', message='missing'))])

    def test_partial_legacy_and_typed_results(self):
        expected = dict(succeeded=['A'], failed=['B'], unknown=['C'], complete=False)
        ids = ['A', 'B', 'C']
        self.assertEqual(reconcile_item_batch(ids, self.payload()), expected)
        self.assertEqual(reconcile_item_batch(ids, dict(method='update_project_items',
                                                        batch=self.payload())), expected)
        self.assertEqual(reconcile_item_batch(ids, None),
                         dict(succeeded=[], failed=[], unknown=ids, complete=False))

    def test_mismatch_rejected(self):
        ids = ['A', 'B', 'C']
        for change in ('count', 'index', 'ref', 'success', 'missing', 'wrong_method'):
            p = self.payload()
            if change == 'count':
                p['succeeded'] = 2
            elif change == 'index':
                p['results'][1]['index'] = 2
            elif change == 'ref':
                p['results'][0]['ref'] = dict(node_id='B')
            elif change == 'success':
                p['results'][1]['item']['node_id'] = 'B'
            elif change == 'missing':
                p['results'].pop()
            else:
                p = dict(method='update_project_item', batch=p)
            with self.subTest(change=change), self.assertRaises(ValueError):
                reconcile_item_batch(ids, p)
        with self.assertRaises(ValueError):
            reconcile_item_batch(['A', 'A'], None)

    def test_all_acknowledged(self):
        p = dict(total=1, succeeded=1, failed=0, unknown=0, results=[
            dict(index=0, status='succeeded', ref=dict(node_id='A'), item=dict(node_id='A'))])
        self.assertEqual(reconcile_item_batch(['A'], p),
                         dict(succeeded=['A'], failed=[], unknown=[], complete=True))
