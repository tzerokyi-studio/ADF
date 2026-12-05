import unittest
from datetime import datetime, timezone
from email.utils import format_datetime
from retry_after import assess


class RetryAfterTests(unittest.TestCase):
    def check(self, value, now=100, budget=60):
        return assess([value], received_at=now, max_wait=budget)

    def test_delta(self):
        self.assertEqual(self.check(' 005\t'), {'status': 'WAIT', 'delay_seconds': 5, 'not_before': 105})
        self.assertEqual(self.check('0')['status'], 'READY')

    def test_budget_never_shortens_delay(self):
        self.assertEqual(self.check('61'), {'status': 'BLOCKED', 'delay_seconds': 61, 'not_before': 161})
        self.assertEqual(self.check('60')['status'], 'WAIT')

    def test_date_and_past(self):
        value = 'Thu, 01 Jan 1970 00:02:00 GMT'
        self.assertEqual(self.check(value), {'status': 'WAIT', 'delay_seconds': 20, 'not_before': 120})
        self.assertEqual(self.check(value, now=130), {'status': 'READY', 'delay_seconds': 0, 'not_before': 130})

    def test_unknown(self):
        for value in ('-1', '1.5', 'NaN', '', '1, 2', '１２', 'Wed, 01 Jan 1970 00:02:00 GMT',
                      'Thu, 01 Jan 1970 00:02:00 +0000', 'Thursday, 01-Jan-70 00:02:00 GMT'):
            self.assertEqual(self.check(value)['status'], 'UNKNOWN', value)
        for fields in ([], ['1', '2'], None):
            self.assertEqual(assess(fields, received_at=100, max_wait=60)['status'], 'UNKNOWN')
        self.assertEqual(assess(['1'], received_at=True, max_wait=60)['status'], 'UNKNOWN')

    def test_finite_date_delta_equivalence(self):
        for now in range(100, 110):
            for delay in range(20):
                date = format_datetime(datetime.fromtimestamp(now + delay, timezone.utc), usegmt=True)
                for budget in range(20):
                    self.assertEqual(self.check(date, now, budget), self.check(str(delay), now, budget))


if __name__ == '__main__':
    unittest.main()
