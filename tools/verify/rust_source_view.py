"""Read-only Rust lexical views; offsets are Python string indices, not byte offsets.

This is a bounded lexical mechanism, not a Rust parser or compilation proof.
The caller owns regex flags, rules, findings, target scope and verdicts.
"""
from dataclasses import dataclass
import re


TOKEN = re.compile(
    r'(?P<line>//[^\n]*)|(?P<block>/\*)'
    r'|(?P<raw>\b(?:br|cr|r)(?P<hash>#*)")'
    r'|(?P<string>(?:\b[bc])?")'
    r"|(?P<char>(?:\bb)?'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|[^\n])|[^'\\\n])')"
)
ESCAPED_STRING_END = re.compile(r'\\[\s\S]|"')


@dataclass(frozen=True)
class SourceView:
    source: str
    spans: tuple

    @classmethod
    def observe(cls, source):
        spans = []
        cursor = 0
        while match := TOKEN.search(source, cursor):
            start, end = match.span()
            kind = match.lastgroup
            if kind == "block":
                depth = 1
                while end < len(source) and depth:
                    if source.startswith("/*", end):
                        depth += 1
                        end += 2
                    elif source.startswith("*/", end):
                        depth -= 1
                        end += 2
                    else:
                        end += 1
                if depth:
                    raise ValueError("unterminated block comment")
            elif kind == "raw":
                terminator = '"' + match.group("hash")
                stop = source.find(terminator, end)
                if stop < 0:
                    raise ValueError("unterminated raw string")
                end = stop + len(terminator)
            elif kind == "string":
                for token in ESCAPED_STRING_END.finditer(source, end):
                    if token.group() == '"':
                        end = token.end()
                        break
                else:
                    raise ValueError("unterminated string")
            spans.append((start, end, "comment" if kind in ("line", "block") else "literal"))
            cursor = end
        return cls(source, tuple(spans))

    def project(self, *, keep_literals):
        """Blank excluded regions, preserving every newline and character offset."""
        parts = []
        cursor = 0
        for start, end, kind in self.spans:
            if kind == "literal" and keep_literals:
                continue
            parts.append(self.source[cursor:start])
            parts.append(re.sub(r"[^\n]", " ", self.source[start:end]))
            cursor = end
        parts.append(self.source[cursor:])
        return "".join(parts)


def without_comments(source):
    return SourceView.observe(source).project(keep_literals=True)


def code_only(source):
    return SourceView.observe(source).project(keep_literals=False)
