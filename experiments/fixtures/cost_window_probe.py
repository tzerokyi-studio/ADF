from collections import defaultdict
from unittest import TestCase, main


class CostWindowProbe(TestCase):
    def test_latest_snapshot_is_total_not_daily_usage(self):
        rows = [('s', '2026-11-26', 0), ('s', '2026-11-27', 4),
                ('s', '2026-11-28', 9)]
        latest = {session: (day, amount) for session, day, amount in rows}
        self.assertEqual(sum(amount for _, amount in latest.values()), 9)
        attributed = defaultdict(int)
        for day, amount in latest.values():
            attributed[day] += amount
        self.assertEqual(dict(attributed), {'2026-11-28': 9})
        deltas = {day: amount - previous[2]
                  for previous, (_, day, amount) in zip(rows, rows[1:])}
        self.assertEqual(deltas, {'2026-11-27': 4, '2026-11-28': 5})
        self.assertEqual(sum(deltas.values()), 9)


if __name__ == '__main__':
    main(verbosity=2)
