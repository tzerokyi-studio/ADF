import unittest
from hashlib import sha256
from itertools import permutations
from span_rewrite import rewrite


class SpanRewriteTests(unittest.TestCase):
    def apply(self, source, edits):
        return rewrite(source, sha256(source).hexdigest(), edits)

    def test_length_change_and_map(self):
        self.assertEqual(self.apply(b'abcDEFghiJKLmn', [('b', 9, 12, b'JKL', b''),
                         ('a', 3, 6, b'DEF', b'12345')]),
                         (b'abc12345ghimn', {'a': (3, 8), 'b': (11, 11)}))

    def test_stale_source_even_when_span_matches(self):
        with self.assertRaises(ValueError):
            rewrite(b'abc!', sha256(b'abc?').hexdigest(), [('a', 0, 1, b'a', b'x')])

    def test_wrong_expected(self):
        with self.assertRaises(ValueError):
            self.apply(b'abc', [('a', 0, 1, b'b', b'x')])

    def test_overlap_and_duplicate(self):
        for rows in ([('a', 0, 2, b'ab', b'x'), ('b', 1, 3, b'bc', b'y')],
                     [('a', 0, 1, b'a', b'x'), ('a', 1, 2, b'b', b'y')]):
            with self.assertRaises(ValueError):
                self.apply(b'abc', rows)

    def test_adjacent_and_nonrecursive(self):
        self.assertEqual(self.apply(b'ab', [('a', 0, 1, b'a', b'b'), ('b', 1, 2, b'b', b'c')]),
                         (b'bc', {'a': (0, 1), 'b': (1, 2)}))

    def test_bytes_not_character_offsets(self):
        source = '한글\r\nA'.encode()
        out, spans = self.apply(source, [('x', 3, 6, '글'.encode(), '자'.encode())])
        self.assertEqual(out.decode(), '한자\r\nA')
        self.assertEqual(out[slice(*spans['x'])], '자'.encode())

    def test_invalid_or_empty(self):
        self.assertEqual(self.apply(b'abc', []), (b'abc', {}))
        for a, b in [(0, 0), (-1, 2), (0, 4), (True, 2)]:
            with self.assertRaises(ValueError):
                self.apply(b'abc', [('a', a, b, b'', b'x')])

    def test_all_disjoint_pairs_against_reverse_slice(self):
        source = b'abcdef'
        ranges = [(a, b) for a in range(6) for b in range(a+1, 7)]
        for a, b in ranges:
            for c, d in ranges:
                if b > c:
                    continue
                edits = [('x', a, b, source[a:b], b'123'), ('y', c, d, source[c:d], b'')]
                expected = source[:c] + source[d:]
                expected = expected[:a] + b'123' + expected[b:]
                for order in permutations(edits):
                    actual, spans = self.apply(source, order)
                    self.assertEqual(actual, expected)
                    self.assertEqual(actual[slice(*spans['x'])], b'123')
                    self.assertEqual(spans['y'][0], c + 3 - (b-a))
