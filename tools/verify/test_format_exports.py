import base64
import unittest

from github_job import format_exports

PREFIX = 'RUSTIFY'
PATH = 'src/lib.rs'


def export(path=PATH, content='fn main() {}\n', prefix=PREFIX):
    encoded = base64.b64encode(content.encode('utf-8')).decode('ascii')
    return '\n'.join([f'{prefix}_FORMAT_BEGIN:{path}', encoded, f'{prefix}_FORMAT_END:{path}'])


class FormatExportsTests(unittest.TestCase):
    def test_actual_output_preserves_unicode_and_newlines(self):
        expected = 'fn main() { println!("한글"); }\n'
        log = '\n'.join('2026-11-28T01:00:00.000Z \x1b[32m' + line + '\x1b[0m'
                        for line in export(content=expected).splitlines())
        self.assertEqual(format_exports(log, PREFIX, [PATH]), {PATH: expected})

    def test_multiple_outputs_and_other_lines(self):
        log = 'printf RUSTIFY_FORMAT_BEGIN:fake.rs\n' + export() + '\nnoise\n' + export('src/a.rs', '')
        self.assertEqual(format_exports(log, PREFIX, [PATH, 'src/a.rs', 'src/b.rs']),
                         {PATH: 'fn main() {}\n', 'src/a.rs': ''})

    def test_reject_unapproved_duplicate_traversal(self):
        for log, allowed in [(export('src/outside.rs'), [PATH]),
                             (export() + '\n' + export(), [PATH]),
                             (export('../lib.rs'), ['../lib.rs']),
                             (export('C:/lib.rs'), ['C:/lib.rs']),
                             (export('/lib.rs'), ['/lib.rs']),
                             (export(), [PATH, PATH])]:
            with self.subTest(log=log), self.assertRaises(ValueError):
                format_exports(log, PREFIX, allowed)

    def test_reject_missing_malformed_and_wrong_encoding(self):
        good = export().splitlines()
        for log in ('', good[0], '\n'.join(good[:2]), good[2],
                    '\n'.join([good[0], '!!!!', good[2]]),
                    '\n'.join([good[0], '/w==', good[2]]),
                    '\n'.join([good[0], 'Zh==', good[2]]),
                    '\n'.join([good[0], good[1], PREFIX + '_FORMAT_END:src/other.rs'])):
            with self.subTest(log=log), self.assertRaises(ValueError):
                format_exports(log, PREFIX, [PATH])

    def test_bounds_and_marker_validation(self):
        with self.assertRaises(ValueError):
            format_exports(export(content='a' * (1024 * 1024 + 1)), PREFIX, [PATH])
        with self.assertRaises(ValueError):
            format_exports(export(), 'bad prefix', [PATH])
        with self.assertRaises(ValueError):
            format_exports(export(), PREFIX, [])


if __name__ == '__main__':
    unittest.main()
