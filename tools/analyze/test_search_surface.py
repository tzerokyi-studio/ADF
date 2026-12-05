import unittest
from search_surface import head_metadata, canonical_chain


class SearchSurfaceTests(unittest.TestCase):
    def test_actual_head_parse(self):
        html = '''<html><head><title>A &amp; B</title>
        <link rel="CANONICAL" href="/a"><meta name="robots" content="noindex, follow">
        <meta name="description" content="Example"><script type="application/ld+json">{"@type":"Article"}</script>
        <script type="application/ld+json">{invalid}</script></head>
        <body><link rel="canonical" href="/irrelevant"></body></html>'''
        self.assertEqual(head_metadata(html), dict(titles=['A & B'], canonicals=['/a'],
            robots=['noindex, follow'], descriptions=['Example'], json_ld_syntax=[True, False]))
        with self.assertRaises(ValueError):
            head_metadata('<title>No explicit head</title>')

    def test_chain_vs_missing_observation(self):
        a, b = 'https://example.test/a', 'https://example.test/b'
        self.assertEqual(canonical_chain(a,{a:['/b'],b:['/b']}),('self',[a,b]))
        self.assertEqual(canonical_chain(a,{a:['/b'],b:['/a']}),('cycle',[a,b,a]))
        self.assertEqual(canonical_chain(a,{a:['/b']}),('unobserved',[a,b]))
        self.assertEqual(canonical_chain(a,{a:['/b'],b:[]}),('undeclared',[a,b]))

    def test_ambiguous_and_invalid(self):
        a = 'https://example.test/a'
        self.assertEqual(canonical_chain(a,{a:['/b','/c']}),('ambiguous',[a]))
        self.assertEqual(canonical_chain(a,{a:[None]}),('invalid',[a]))
        self.assertEqual(canonical_chain(a,{a:['javascript:void(0)']}),('invalid',[a]))
        with self.assertRaises(ValueError):
            canonical_chain('/a', {})


if __name__ == '__main__':
    unittest.main()
