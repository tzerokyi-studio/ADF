import unittest
from datetime import datetime, timezone
from wall_time import resolve


class WallTimeTests(unittest.TestCase):
    def test_unique(self):
        r = resolve(datetime(2024, 1, 15, 9), 'Asia/Seoul')
        self.assertEqual(r, {'state': 'UNIQUE', 'utc': (datetime(2024, 1, 15, tzinfo=timezone.utc),)})

    def test_gap(self):
        self.assertEqual(resolve(datetime(2024, 3, 10, 2, 30), 'America/New_York')['state'], 'GAP')

    def test_fold(self):
        r = resolve(datetime(2024, 11, 3, 1, 30), 'America/New_York')
        self.assertEqual(r['state'], 'AMBIGUOUS')
        self.assertEqual(r['utc'], tuple(datetime(2024, 11, 3, h, 30, tzinfo=timezone.utc) for h in (5, 6)))

    def test_half_hour_fold(self):
        r = resolve(datetime(2024, 4, 7, 1, 45), 'Australia/Lord_Howe')
        self.assertEqual(r['state'], 'AMBIGUOUS')
        self.assertEqual((r['utc'][1] - r['utc'][0]).total_seconds(), 1800)

    def test_skipped_day(self):
        self.assertEqual(resolve(datetime(2011, 12, 30, 12), 'Pacific/Apia')['state'], 'GAP')

    def test_unknown(self):
        for local, zone in ((datetime(2024, 1, 1), 'Invalid/Zone'),
                            (datetime(2024, 1, 1, tzinfo=timezone.utc), 'UTC'),
                            (datetime(2024, 1, 1, fold=1), 'UTC'),
                            ('2024-01-01', 'UTC'), (datetime(2024, 1, 1), '/etc/passwd')):
            self.assertEqual(resolve(local, zone)['state'], 'UNKNOWN')
