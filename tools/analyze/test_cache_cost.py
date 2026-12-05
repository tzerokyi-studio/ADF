import unittest
from fractions import Fraction as F
from cache_cost import cache_cost


class CacheCostTests(unittest.TestCase):
    def run_case(self, **changes):
        data = dict(total_input=120000, ordinary=20000, written=10000,
                    read=90000, output=20000, storage_token_hours=0,
                    input_rate=3, write_rate=F(15,4), read_rate=F(3,10),
                    output_rate=15, storage_rate=1)
        return cache_cost(**(data | changes))

    def test_source_example_and_storage(self):
        r = self.run_case()
        self.assertEqual(r['baseline'], F('0.6600'))
        self.assertEqual(r['actual'], F('0.4245'))
        self.assertEqual(r['savings'], F('0.2355'))
        self.assertEqual(r['output_cost'], F('0.3000'))
        self.assertEqual(r['read_token_share'], F(3,4))
        self.assertEqual(self.run_case(storage_token_hours=20000)['actual'], F('0.4445'))

    def test_write_without_read_costs_more(self):
        r = self.run_case(total_input=12000, ordinary=2000, written=10000, read=0, output=2000)
        self.assertEqual(r['savings'], -F('0.0075'))
        self.assertEqual(r['read_token_share'], 0)

    def test_empty_and_large_exact_counts(self):
        r = self.run_case(total_input=0, ordinary=0, written=0, read=0, output=0)
        self.assertIsNone(r['read_token_share'])
        self.assertEqual(r['actual'], 0)
        n = 2**53+1
        r = self.run_case(total_input=n, ordinary=n, written=0, read=0, output=0)
        self.assertEqual(r['actual'], F(3*n,1000000))
        self.assertEqual(r['savings'], 0)

    def test_invalid_or_double_counted_inputs(self):
        for change in [dict(total_input=119999), dict(ordinary=-1), dict(read=True),
                       dict(read_rate=float('nan')), dict(write_rate=-1),
                       dict(storage_token_hours=F(-1,2)), dict(input_rate=0.1)]:
            with self.subTest(change=change), self.assertRaises(ValueError):
                self.run_case(**change)


if __name__ == '__main__':
    unittest.main()
