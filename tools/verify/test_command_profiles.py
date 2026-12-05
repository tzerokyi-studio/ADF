import shlex
import unittest
from pathlib import Path

from docs_governance.command_profiles import argparse_profile, compare

ROOT = Path(__file__).resolve().parents[2]


class CommandProfileTests(unittest.TestCase):
    def test_actual_adf_documented_commands(self):
        calls = {}
        profiles = {}
        for doc, script, flag in (
                ('SKILL_PARITY.md', 'skill_parity.py', '--trial-summary'),
                ('COUNTED_REGRESSION.md', 'counted_regression.py', '--require-live-debt')):
            text = (ROOT / 'tools/verify' / doc).read_text()
            lines = [line for line in text.splitlines() if line.startswith('python3 tools/verify/' + script + ' ')]
            argv = [shlex.split(line) for line in lines]
            selected = [a for a in argv if flag in a]
            self.assertEqual(len(selected), 1)
            source = (ROOT / 'tools/verify' / script).read_text()
            cmd = 'tools/verify/' + script
            profiles[cmd] = argparse_profile(source)
            calls[doc] = (cmd, [a for a in selected[0][2:] if a.startswith('--')])
        self.assertEqual({v['verdict'] for v in compare(calls, profiles).values()}, {'PASS'})
        calls['bad'] = ('tools/verify/skill_parity.py', ['--trial-sumary'])
        self.assertEqual(compare(calls, profiles)['bad']['unknown_flags'], ['--trial-sumary'])
        self.assertEqual(compare(calls, profiles)['bad']['verdict'], 'FAIL')

    def test_static_profile_boundary(self):
        source = """import argparse
def main():
    p = argparse.ArgumentParser(add_help=False)
    p.add_argument('path')
    p.add_argument('--foo', '-f')
    args = p.parse_args()
"""
        self.assertEqual(argparse_profile(source), ('CHECKED', frozenset({'--foo'})))
        for variant in (
            source.replace("p.add_argument('--foo', '-f')", "p.add_argument(*flags)"),
            source.replace("p.add_argument('--foo', '-f')", "if enabled: p.add_argument('--foo')"),
            source.replace("p.add_argument('--foo', '-f')", "configure(p)"),
            source.replace("p.add_argument('--foo', '-f')", "q = p"),
            source.replace("p.add_argument('--foo', '-f')", "p.add_subparsers()"),
            source.replace("add_help=False", "prefix_chars='+'"),
            "not valid python !",
        ):
            with self.subTest(variant=variant):
                self.assertEqual(argparse_profile(variant)[0], 'UNCHECKED')

    def test_missing_unknown_and_checked_empty_are_distinct(self):
        calls = {'a': ('absent', ['--x']), 'b': ('unknown', ['--x']),
                 'c': ('empty', ['--x']), 'd': ('empty', [])}
        profiles = {'absent': ('MISSING', frozenset()), 'empty': ('CHECKED', frozenset())}
        result = compare(calls, profiles)
        self.assertEqual([result[k]['verdict'] for k in calls], ['FAIL', 'UNKNOWN', 'FAIL', 'PASS'])

    def test_invalid_input(self):
        with self.assertRaises(ValueError):
            compare({}, {})
        with self.assertRaises(ValueError):
            compare({'call': ('cmd', ['not-an-option'])}, {})
        with self.assertRaises(ValueError):
            compare({'call': ('cmd', ['--x'])}, {'cmd': ('UNCHECKED', frozenset({'--x'}))})


if __name__ == '__main__':
    unittest.main()
