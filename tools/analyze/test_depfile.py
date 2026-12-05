import unittest
from depfile import parse_records,dependencies


class DepfileTests(unittest.TestCase):
    def test_escaped_names_and_continuations(self):
        data=b'out: a\\ b c\\:d \\\n e\\\\f # comment\nother: z\n'
        self.assertEqual(parse_records(data),[('out',('a b','c:d','e\\f')),('other',('z',))])
        self.assertEqual(dependencies(data,'out')['dependencies'],['a b','c:d','e\\f'])

    def test_absent_duplicate_and_empty(self):
        self.assertEqual(dependencies(b'a: x\na: y','a')['state'],'UNKNOWN')
        self.assertEqual(dependencies(b'a: x','b')['state'],'UNKNOWN')
        self.assertEqual(dependencies(b'a:','a')['dependencies'],[])
        self.assertEqual(dependencies(b'a: x x','a')['dependencies'],['x'])

    def test_unsupported_syntax(self):
        for data in (b'a b: x',b'a: $(wildcard x)',b'a: x; cmd',b'a: x | y',
                     b'a: x\\',b'a: x:y',b'a x',b'a: \0',b'a: \xff'):
            with self.subTest(data=data),self.assertRaises(ValueError):
                parse_records(data)

    def test_escape_boundaries_do_not_silently_change_names(self):
        self.assertEqual(parse_records(b'a: x\\\\\nb: y\n'),[('a',('x\\',)),('b',('y',))])
        self.assertEqual(dependencies(b'a: x\\#y\n','a')['dependencies'],['x#y'])
        for data in (b'a: x\\\n y',b'a: x#y'):
            with self.assertRaises(ValueError):
                parse_records(data)
