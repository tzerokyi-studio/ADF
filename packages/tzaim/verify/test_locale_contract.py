import unittest
from locale_contract import compare


class LocaleContractTests(unittest.TestCase):
    def test_reorder_repeat_and_literal_braces(self):
        self.assertEqual(compare({'greet': '{name}: {count} {{ok}}'},
                                 {'greet': '{count}개 {name} {name} {{확인}}'})['verdict'], 'PASS')

    def test_missing_and_extra_key(self):
        r = compare({'old': 'x'}, {'new': 'y'})
        self.assertEqual(r['verdict'], 'FAIL')
        self.assertEqual(r['issues'], [('old', 'missing_key'), ('new', 'extra_key')])

    def test_same_keys_but_wrong_fields(self):
        for message in ('Hello', '{wrong}', '{name} {extra}', '{{name}}'):
            self.assertEqual(compare({'a': '{name}'}, {'a': message})['verdict'], 'FAIL')

    def test_malformed_target(self):
        self.assertEqual(compare({'a': '{name}'}, {'a': '{name'})['issues'],
                         [('a', 'invalid_target_message')])

    def test_unsupported_grammar_is_unknown(self):
        for message in ('{0}', '{}', '{name!r}', '{name:>4}', '{name.x}', '{name[x]}'):
            self.assertEqual(compare({'a': '{name}'}, {'a': message})['verdict'], 'UNKNOWN')
        self.assertEqual(compare({'a': '{'}, {'a': 'x'})['verdict'], 'UNKNOWN')

    def test_unsupported_catalog_is_unknown(self):
        self.assertEqual(compare({'a': {'nested': 'x'}}, {'a': 'x'})['verdict'], 'UNKNOWN')

    def test_known_failure_retains_unknown(self):
        r = compare({'a': '{name}', 'b': '{0}'}, {'a': 'x', 'b': 'y'})
        self.assertEqual(r['verdict'], 'FAIL')
        self.assertEqual(r['unknown'], [('b', 'unsupported_or_invalid_source')])
