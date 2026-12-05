import hashlib
import json
import sqlite3
import unittest

from context_coverage import context_coverage


def identity(key, content):
    return json.dumps([key, hashlib.sha256(content.encode('utf-8')).hexdigest()])


class ContextBindingTests(unittest.TestCase):
    def setUp(self):
        self.db = sqlite3.connect(':memory:')
        self.addCleanup(self.db.close)
        self.db.execute('CREATE VIRTUAL TABLE docs USING fts5(id UNINDEXED, body)')
        self.gold = [('a', 'policy: access allowed'), ('b', 'policy: access expires')]
        self.db.executemany('INSERT INTO docs VALUES (?,?)', self.gold)
        self.required = {k: [identity(k, v)] for k, v in self.gold}

    def retrieve(self):
        return list(self.db.execute("SELECT id,body FROM docs WHERE docs MATCH 'policy' ORDER BY id"))

    def assemble(self, rows, budget):
        result = []
        for key, body in rows:
            if budget <= 0:
                break
            fragment = body[:budget]
            result.append((key, fragment))
            budget -= len(fragment)
        return json.dumps(result, ensure_ascii=False)

    def assess(self, delivered):
        actual = [(identity(k, v), 'document') for k, v in json.loads(delivered)]
        return context_coverage(self.required, [identity(k, v) for k, v in self.gold], [], actual)

    def test_full_context(self):
        self.assertEqual(self.assess(self.assemble(self.retrieve(), 100))['required_recall'], (2, 2))

    def test_truncated_chunk_keeps_name_but_loses_evidence(self):
        retrieved = self.retrieve()
        delivered = self.assemble(retrieved, len(self.gold[0][1]) + 8)
        self.assertEqual([k for k, _ in json.loads(delivered)], ['a', 'b'])
        result = self.assess(delivered)
        self.assertEqual(result['required_recall'], (1, 2))
        self.assertEqual(result['topic_recall']['b'], (0, 1))
        self.assertIsNone(result['unique_precision'])
        self.assertEqual(len(result['unjudged']), 1)

    def test_same_length_replacement(self):
        rows = self.retrieve()
        rows[1] = ('b', 'policy: access forever')
        self.assertEqual(len(rows[1][1]), len(self.gold[1][1]))
        self.assertEqual(self.assess(self.assemble(rows, 100))['required_recall'], (1, 2))

    def test_duplicate_does_not_raise_coverage(self):
        result = self.assess(self.assemble([self.gold[0]] * 2, 100))
        self.assertEqual(result['required_recall'], (1, 2))
        self.assertEqual(result['source_slots'], {'document': 2})
        self.assertEqual(result['unique_source_chunks'], {'document': 1})

    def test_no_delivered_context(self):
        result = self.assess(self.assemble(self.retrieve(), 0))
        self.assertEqual(result['required_recall'], (0, 2))
        self.assertIsNone(result['unique_precision'])
