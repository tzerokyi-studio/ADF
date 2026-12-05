import unittest
from bgp_summary import observe

H = 'Neighbor V AS MsgRcvd MsgSent TblVer InQ OutQ Up/Down State/PfxRcd\n'
R = '192.0.2.1 4 65001 10 11 2 0 0 00:01:00 '


class SummaryTests(unittest.TestCase):
    def test_counts(self):
        for count in (0, 12, 4294967295):
            with self.subTest(count=count):
                self.assertEqual(observe(H + R + str(count)), {'status': 'PASS', 'rows': [
                    {'neighbor': '192.0.2.1', 'remote_as': 65001, 'state': 'Established',
                     'prefixes_received': count, 'uptime': '00:01:00'}]})

    def test_states(self):
        for state in ('Active', 'Idle (Admin)', 'Established', 'OpenSent'):
            row = observe(H + R + state)['rows'][0]
            self.assertEqual((row['state'], row['prefixes_received']), (state, None))

    def test_multiple(self):
        self.assertEqual(len(observe(H + R + '0\n' + R.replace('192.0.2.1', '192.0.2.2') + 'Active')['rows']), 2)

    def test_fail_closed(self):
        for raw in ('', R + '0', H + R + '0\ntruncated', H + R + '0\n' + R + '1',
                    H + R.replace('192.0.2.1', '999.0.2.1') + '0', H + R + 'Unknown',
                    H + R + '4294967296', H + R.replace('65001', '0') + '0',
                    H + R.replace('192.0.2.1', '2001:db8::1') + '0', H + R + '-1', None):
            with self.subTest(raw=raw):
                self.assertEqual(observe(raw)['status'], 'UNKNOWN')
                self.assertEqual(observe(raw)['rows'], [])

    def test_empty_block(self):
        self.assertEqual(observe(H), {'status': 'PASS', 'rows': []})


if __name__ == '__main__':
    unittest.main()
