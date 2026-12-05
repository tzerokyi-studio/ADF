import unittest
from python_declarations import MAX_CHARS, observe


class PythonDeclarationsTests(unittest.TestCase):
    def test_multiline_and_async(self):
        source = 'async def fetch(\n    key,\n):\n    return key\nclass Client:\n    pass\n'
        self.assertEqual(observe(source), [('fetch', 'async-function', 1, 4),
                                          ('Client', 'class', 5, 6)])

    def test_comments_and_strings_are_not_definitions(self):
        self.assertEqual(observe('# def fake():\n"""\ndef fake():\n    pass\n"""\n'), [])

    def test_nested_and_conditional_excluded(self):
        source = 'def outer():\n    def inner(): pass\nif True:\n    def conditional(): pass\n'
        self.assertEqual(observe(source), [('outer', 'function', 1, 2)])

    def test_duplicate_names_remain_locatable(self):
        self.assertEqual(observe('def f(): pass\ndef f(): pass\n'),
                         [('f', 'function', 1, 1), ('f', 'function', 2, 2)])

    def test_decorated_private_definition(self):
        self.assertEqual(observe('@decorator\ndef _helper(): pass\n'),
                         [('_helper', 'function', 2, 2)])

    def test_invalid_source_not_empty_success(self):
        for source in ('def broken(', '\x00', None, ' ' * (MAX_CHARS + 1)):
            with self.subTest(kind=type(source)), self.assertRaises(ValueError):
                observe(source)

    def test_no_execution(self):
        self.assertEqual(observe('raise RuntimeError()\ndef safe(): pass\n'),
                         [('safe', 'function', 2, 2)])
