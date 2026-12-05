import unittest
from io import BytesIO
from run_replace import replace


class RunReplaceTests(unittest.TestCase):
    def test_split_marker(self):
        self.assertEqual(replace(['pre {{na', 'me}} post'], {'name': '한글'}),
                         ('pre 한글', ' post'))

    def test_nonrecursive(self):
        self.assertEqual(replace(['{{a}}{{b}}'], {'a': '{{b}}', 'b': 'x'}), ('{{b}}x',))

    def test_multiple_and_empty(self):
        self.assertEqual(replace(['{{a', '', '}} / {{b', '}}!'], {'a': '', 'b': 'B'}),
                         ('', '', ' / B', '!'))

    def test_repeat(self):
        self.assertEqual(replace(['{{a}} {{a}}'], {'a': 'x'}), ('x x',))

    def test_exact_scope(self):
        for runs, values in [(['{{x}}'], {}), (['{{x}}'], {'x':'a','y':'b'}),
                             (['{{bad-key}}'], {}), (['{{x'], {'x':'a'}),
                             (['x'], {'x':'a'}), (['}}'], {})]:
            with self.assertRaises(ValueError):
                replace(runs, values)

    def test_literal_braces(self):
        self.assertEqual(replace(['{{{x}}}'], {'x': 'A'}), ('{A}',))
        self.assertEqual(replace(['}{{x}}}'], {'x': 'A'}), ('}A}',))

    def test_no_markers(self):
        self.assertEqual(replace(['a', '', 'b'], {}), ('a', '', 'b'))
        self.assertEqual(replace([], {}), ())

    def test_all_run_splits(self):
        source = 'A{{x}}B{{y}}C'
        for a in range(len(source)+1):
            for b in range(a, len(source)+1):
                runs = [source[:a], source[a:b], source[b:]]
                result = replace(runs, {'x': ' longer {{y}} ', 'y': '한'})
                self.assertEqual(len(result), 3)
                self.assertEqual(''.join(result), 'A longer {{y}} B한C')

    def test_actual_docx_roundtrip(self):
        from docx import Document
        doc = Document()
        p = doc.add_paragraph()
        for text, bold, italic in [('Prefix ', False, False), ('{{na', True, False),
                                    ('me}}', False, False), (' suffix', False, True)]:
            r = p.add_run(text)
            r.bold, r.italic = bold, italic
        self.assertNotIn('{{name}}', [r.text for r in p.runs])
        out = replace([r.text for r in p.runs], {'name': 'A & B <C> {{literal}} 한글'})
        for r, value in zip(p.runs, out):
            if r.text != value:
                r.text = value
        buf = BytesIO()
        doc.save(buf)
        buf.seek(0)
        actual = Document(buf).paragraphs[0]
        self.assertEqual(actual.text, 'Prefix A & B <C> {{literal}} 한글 suffix')
        self.assertEqual([(r.bold,r.italic) for r in actual.runs],
                         [(False,False),(True,False),(False,False),(False,True)])
        self.assertEqual([r.text for r in actual.runs], list(out))


if __name__ == '__main__':
    unittest.main()
