"""Exercise empty-fixture blind spots across synthetic sandbox and SQL paths."""
import json
import sqlite3
import unittest


def sandbox(rows, *, broken=False):
    return json.loads(json.dumps([{'id': key, **({} if broken else {'name': name})}
                                  for key, name in rows]))


def database(rows, *, broken=False):
    with sqlite3.connect(':memory:') as db:
        db.execute('CREATE TABLE items(id TEXT PRIMARY KEY, name TEXT)')
        db.executemany('INSERT INTO items VALUES (?,?)', rows)
        db.row_factory = sqlite3.Row
        query = 'SELECT id FROM items' if broken else 'SELECT id,name FROM items'
        return json.loads(json.dumps([dict(row) for row in db.execute(query)]))


def weak_check(result):
    return all('name' in row for row in result)


def assert_contract(case, result, expected):
    case.assertEqual(result, [{'id': key, 'name': name} for key, name in expected])


class NonvacuousTests(unittest.TestCase):
    def test_empty_does_not_exercise_projection(self):
        for provider in (sandbox, database):
            self.assertTrue(weak_check(provider([], broken=True)))
            assert_contract(self, provider([], broken=True), [])
            with self.assertRaises(AssertionError):
                assert_contract(self, provider([], broken=True), [('x', 'Example')])

    def test_each_path_independently_sensitive(self):
        rows = [('x', 'Example')]
        for provider in (sandbox, database):
            assert_contract(self, provider(rows), rows)
            with self.assertRaises(AssertionError):
                assert_contract(self, provider(rows, broken=True), rows)
            assert_contract(self, provider(rows), rows)

    def test_null_is_present_not_omitted(self):
        rows = [('x', None)]
        for provider in (sandbox, database):
            assert_contract(self, provider(rows), rows)
            with self.assertRaises(AssertionError):
                assert_contract(self, provider(rows, broken=True), rows)

    def test_path_parity_is_not_an_oracle(self):
        rows = [('x', 'Example')]
        a, b = sandbox(rows, broken=True), database(rows, broken=True)
        self.assertEqual(a, b)
        for result in (a, b):
            with self.assertRaises(AssertionError):
                assert_contract(self, result, rows)


if __name__ == '__main__':
    unittest.main()
