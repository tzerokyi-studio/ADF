import sqlite3
import unittest


class TimeAvailabilityProbe(unittest.TestCase):
    def test_historical_timestamp_does_not_prove_availability(self):
        with sqlite3.connect(':memory:') as db:
            db.execute('CREATE TABLE features (event_time INTEGER, available_time INTEGER, value INTEGER)')
            db.executemany('INSERT INTO features VALUES (?, ?, ?)', [(1, 1, 10), (2, 4, 99)])
            decision_time = 3
            historical = db.execute(
                'SELECT value FROM features WHERE event_time <= ? ORDER BY event_time DESC LIMIT 1',
                (decision_time,),
            ).fetchone()[0]
            available = db.execute(
                'SELECT value FROM features WHERE event_time <= ? AND available_time <= ? ORDER BY event_time DESC LIMIT 1',
                (decision_time, decision_time),
            ).fetchone()[0]
            self.assertEqual(historical, 99)
            self.assertEqual(available, 10)


if __name__ == '__main__':
    unittest.main(verbosity=2)
