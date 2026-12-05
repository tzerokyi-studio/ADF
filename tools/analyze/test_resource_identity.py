import unittest
from unittest.mock import patch
from packages.tzaim.design.resource_lookup import route_identity


class ResourceIdentityTests(unittest.TestCase):
    def setUp(self):
        self.catalogs = {
            'style': {
                'glassmorphism': {'name': 'Glassmorphism', 'aliases': 'Frosted Glass|Glass'},
                'old': {'name': 'Old Style', 'status': 'deprecated',
                        'replacement_domain': 'landing', 'replacement_id': 'hero'},
                'collision': {'aliases': 'Glass'},
            },
            'landing': {'hero': {'name': 'Hero + CTA', 'aliases': ['Hero Focus']}},
            'font': {'Noto Sans KR': {}},
            'palette': {'Glassmorphism': {}},
        }
        self.patcher = patch('packages.tzaim.design.resource_lookup._load',
                             side_effect=lambda kind: (self.catalogs[kind], {}))
        self.loader = self.patcher.start()
        self.addCleanup(self.patcher.stop)

    def test_exact_identity_and_scope(self):
        out = route_identity('  Ｎｏｔｏ Sans KR ', ['font'])
        self.assertEqual(out['status'], 'FOUND')
        self.assertEqual(out['matches'], [{'kind': 'font', 'key': 'Noto Sans KR'}])
        self.loader.assert_called_once_with('font')

    def test_aliases_and_no_substring_activation(self):
        self.assertEqual(route_identity('Frosted Glass', ['style'])['matches'][0]['key'],
                         'glassmorphism')
        self.assertEqual(route_identity('Hero Focus', ['landing'])['status'], 'FOUND')
        self.assertEqual(route_identity('glass app', ['style'])['status'], 'UNKNOWN')

    def test_alias_and_cross_catalog_collision(self):
        out = route_identity('Glass', ['style'], limit=1)
        self.assertEqual((out['status'], out['count'], out['truncated']),
                         ('AMBIGUOUS', 2, True))
        out = route_identity('Glassmorphism', ['style', 'palette'])
        self.assertEqual(out['status'], 'AMBIGUOUS')
        self.assertEqual([m['kind'] for m in out['matches']], ['palette', 'style'])

    def test_deprecated_is_not_activated_or_followed(self):
        out = route_identity('Old Style', ['style'])
        self.assertEqual(out['status'], 'DEPRECATED')
        self.assertEqual(out['matches'][0]['replacement'], {'kind': 'landing', 'key': 'hero'})
        self.loader.assert_called_once_with('style')

    def test_suggestions_are_canonical_retry_keys(self):
        out = route_identity('Noto Snas KR', ['font'], suggestions=True)
        self.assertEqual(out['status'], 'UNKNOWN')
        self.assertEqual(out['matches'], [])
        self.assertEqual(out['suggestions'], [{'kind': 'font', 'key': 'Noto Sans KR'}])
        self.assertEqual(route_identity('Old Styl', ['style'], suggestions=True)['suggestions'], [])
        self.assertEqual(route_identity('Noto Snas KR', ['font'])['suggestions'], [])

    def test_invalid_scope_and_limits(self):
        for kinds in ([], ['missing'], ['font', 'font'], 'font'):
            with self.assertRaises(ValueError):
                route_identity('x', kinds)
        with self.assertRaises(ValueError):
            route_identity('x', ['font'], limit=True)


if __name__ == '__main__':
    unittest.main()
