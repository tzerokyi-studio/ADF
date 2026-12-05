import unittest

from rust_source_view import SourceView, code_only, without_comments


class SourceViewTests(unittest.TestCase):
    def test_same_observation_two_projections(self):
        source = 'let s = r#"// /* \" dbg!(0)"#; // ignored\n/* a /* nested */ b */\ndbg!(1);'
        view = SourceView.observe(source)
        literals = view.project(keep_literals=True)
        code = view.project(keep_literals=False)
        self.assertEqual(literals, without_comments(source))
        self.assertEqual(code, code_only(source))
        self.assertIn('r#"// /* \" dbg!(0)"#', literals)
        self.assertNotIn('dbg!(0)', code)
        self.assertNotIn('nested', literals)
        for result in (literals, code):
            self.assertEqual(len(result), len(source))
            self.assertEqual(result.index('dbg!(1)'), source.index('dbg!(1)'))
            self.assertEqual([i for i, c in enumerate(result) if c == '\n'],
                             [i for i, c in enumerate(source) if c == '\n'])

    def test_rust_literal_forms_and_lifetimes(self):
        source = r"""fn f<'a>(x: &'a str) { let r#type = x; 'outer: loop {
            let _ = ('"', b'\x22', '\u{22}', b"dbg!(2)", c"dbg!(3)",
                     br##"dbg!(4)"##, cr#"dbg!(5)"#, "escaped \" //");
            dbg!(6); break 'outer; } }"""
        code = code_only(source)
        self.assertIn("fn f<'a>(x: &'a str)", code)
        self.assertIn('r#type', code)
        self.assertIn("break 'outer", code)
        self.assertEqual(code.count('dbg!'), 1)
        self.assertIn('dbg!(6)', code)
        self.assertEqual(without_comments(source), source)

    def test_multiline_and_unicode_offsets(self):
        source = '한글 /* x\n y */\nlet s = "가\n나";\nfn f() {}'
        for result in (without_comments(source), code_only(source)):
            self.assertEqual(len(result), len(source))
            self.assertEqual(result.index('fn f'), source.index('fn f'))
            self.assertEqual(result.count('\n'), source.count('\n'))

    def test_malformed_lexical_boundaries_fail_closed(self):
        for source in ('/* nested /* */', 'r##"not closed"#', '"unfinished', 'b"unfinished\\'):
            with self.subTest(source=source):
                with self.assertRaises(ValueError):
                    SourceView.observe(source)


if __name__ == '__main__':
    unittest.main()
