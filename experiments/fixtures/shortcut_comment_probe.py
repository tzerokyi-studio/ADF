"""Exercise native comment discovery for the shortcut-debt preset, not a scanner CLI."""
import io
from pathlib import Path
import re
import sys
import tokenize
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'tools' / 'verify'))
from rust_source_view import SourceView

MARKER = re.compile(r'^(?:#|//|/\*)[ \t]*(?:shortcut|ponytail):[ \t]*(.*)')


def candidates(comments):
    return [(line, match.group(1).strip()) for line, raw in comments
            if (match := MARKER.match(raw))]


def python_comments(source):
    return [(token.start[0], token.string)
            for token in tokenize.generate_tokens(io.StringIO(source).readline)
            if token.type == tokenize.COMMENT]


def rust_comments(source):
    return [(source.count('\n', 0, start) + 1, source[start:end])
            for start, end, kind in SourceView.observe(source).spans
            if kind == 'comment']


class ShortcutCommentTests(unittest.TestCase):
    def test_python_comment_not_string(self):
        source = ('text = "# shortcut: fake, never"\n'
                  '"""\n# ponytail: fake, never\n"""\n'
                  'value = 1 # shortcut: linear search, above 100 entries\n'
                  '# ponytail: no stated trigger\n'
                  '# keyboard shortcut: ctrl+k\n')
        self.assertEqual(candidates(python_comments(source)),
                         [(5, 'linear search, above 100 entries'), (6, 'no stated trigger')])

    def test_rust_comment_not_raw_or_normal_string(self):
        source = ('let s = r#"// shortcut: fake, never"#;\n'
                  'let t = "/* ponytail: fake */";\n'
                  '// shortcut: linear scan, above 100 entries\n'
                  '/* ponytail: one worker */\n'
                  '// keyboard shortcut: ctrl+k\n')
        rows = candidates(rust_comments(source))
        self.assertEqual(rows, [(3, 'linear scan, above 100 entries'), (4, 'one worker */')])

    def test_multiple_comments_same_line(self):
        self.assertEqual(candidates(rust_comments('/* shortcut: a */ /* ponytail: b */')),
                         [(1, 'a */'), (1, 'b */')])

    def test_unterminated_input_not_empty_success(self):
        with self.assertRaises(tokenize.TokenError):
            python_comments('"""unfinished')
        with self.assertRaises(ValueError):
            rust_comments('/* unfinished')

    def test_marker_does_not_establish_semantics(self):
        self.assertEqual(candidates(python_comments('# shortcut: example marker, not an actual deferral')),
                         [(1, 'example marker, not an actual deferral')])


if __name__ == '__main__':
    unittest.main()
