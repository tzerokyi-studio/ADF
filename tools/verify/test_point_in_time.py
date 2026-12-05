import sqlite3
import unittest
from point_in_time import assess


class PointInTimeTests(unittest.TestCase):
    def setUp(self):
        self.versions = [('old', 'a', 1, 1), ('late', 'a', 2, 4),
                         ('revision', 'a', 1, 3), ('other', 'b', 2, 2)]
        self.decisions = {'d': ('a', 3)}

    def check(self, selected, complete=True):
        return assess(self.decisions, self.versions, selected, complete=complete)

    def test_late_arrival(self):
        self.assertIn(('d', 'ineligible_version'), self.check({'d': 'late'})['issues'])

    def test_latest_available_revision(self):
        self.assertEqual(self.check({'d': 'revision'})['verdict'], 'PASS')
        self.assertIn(('d', 'not_latest_eligible'), self.check({'d': 'old'})['issues'])

    def test_event_priority(self):
        self.decisions['d'] = ('a', 4)
        self.assertEqual(self.check({'d': 'late'})['verdict'], 'PASS')

    def test_cross_entity(self):
        self.assertEqual(self.check({'d': 'other'})['verdict'], 'FAIL')

    def test_missing_and_incomplete(self):
        self.assertEqual(self.check({})['verdict'], 'UNKNOWN')
        self.assertEqual(self.check({'d': 'revision'}, False)['verdict'], 'UNKNOWN')
        self.assertEqual(self.check({'d': 'old'}, False)['verdict'], 'FAIL')
        self.assertEqual(self.check({'d': 'unseen'}, False)['verdict'], 'UNKNOWN')

    def test_empty_history(self):
        self.decisions['d'] = ('c', 3)
        self.assertEqual(self.check({'d': None})['verdict'], 'PASS')
        self.assertEqual(self.check({'d': None}, False)['verdict'], 'UNKNOWN')

    def test_ties(self):
        self.versions.append(('tie', 'a', 1, 3))
        self.assertEqual(self.check({'d': 'revision'})['verdict'], 'UNKNOWN')

    def test_bad_scope(self):
        self.versions.append(('old', 'a', 1, 1))
        self.assertEqual(self.check({'d': 'old'})['verdict'], 'UNKNOWN')

    def test_actual_sqlite_queries(self):
        with sqlite3.connect(':memory:') as db:
            db.execute('CREATE TABLE features(id, entity, event, available)')
            db.executemany('INSERT INTO features VALUES (?, ?, ?, ?)', self.versions)
            bad = db.execute('SELECT id FROM features WHERE entity=? AND event<=? ORDER BY event DESC, available DESC LIMIT 1', ('a', 3)).fetchone()[0]
            good = db.execute('SELECT id FROM features WHERE entity=? AND event<=? AND available<=? ORDER BY event DESC, available DESC LIMIT 1', ('a', 3, 3)).fetchone()[0]
            self.assertEqual((bad, good), ('late', 'revision'))
            self.assertEqual(self.check({'d': bad})['verdict'], 'FAIL')
            self.assertEqual(self.check({'d': good})['verdict'], 'PASS')
