import unittest
from itertools import product
from ipaddress import ip_address, ip_network
from peer_prefix import assess


class PeerPrefixTests(unittest.TestCase):
    def test_split_union(self):
        self.assertEqual(assess('192.0.2.0/24', 'a', [['192.0.2.0/25', 'a'], ['192.0.2.128/25', 'a']]),
                         {'status': 'PASS', 'total': 256, 'uncovered': 0, 'by_peer': {'a': 256}})

    def test_more_specific_overrides(self):
        rows = [['0.0.0.0/0', 'a'], ['192.0.2.0/25', 'b'], ['192.0.2.0/26', 'a']]
        expected = {'status': 'FAIL', 'total': 256, 'uncovered': 0, 'by_peer': {'a': 192, 'b': 64}}
        self.assertEqual(assess('192.0.2.0/24', 'a', rows), expected)
        self.assertEqual(assess('192.0.2.0/24', 'a', rows[::-1]), expected)

    def test_uncovered_and_other_peer(self):
        self.assertEqual(assess('192.0.2.0/24', 'a', [['192.0.2.0/26', 'b']]),
                         {'status': 'FAIL', 'total': 256, 'uncovered': 192, 'by_peer': {'b': 64}})

    def test_ipv6_exact(self):
        self.assertEqual(assess('::/0', 'a', [['::/0', 'a'], ['2001:db8::/32', 'b'], ['0.0.0.0/0', 'c']]),
                         {'status': 'FAIL', 'total': 2**128, 'uncovered': 0, 'by_peer': {'a': 2**128-2**96, 'b': 2**96}})

    def test_unknown(self):
        for rows in ([['192.0.2.0/24', 'a'], ['192.0.2.0/24', 'b']], [['192.0.2.1/24', 'a']],
                     [['192.0.2.0/24', '']], [None], None):
            self.assertEqual(assess('192.0.2.0/24', 'a', rows)['status'], 'UNKNOWN')
        self.assertEqual(assess('192.0.2.1/24', 'a', [])['status'], 'UNKNOWN')

    def test_finite_address_oracle(self):
        prefixes = ['192.0.2.0/30', '192.0.2.0/31', '192.0.2.2/31',
                    '192.0.2.0/32', '192.0.2.1/32', '192.0.2.2/32', '192.0.2.3/32']
        for choices in product((None, 'a', 'b'), repeat=len(prefixes)):
            rows = [[prefix, peer] for prefix, peer in zip(prefixes, choices) if peer is not None]
            expected, uncovered = {}, 0
            for offset in range(4):
                address = ip_address(f'192.0.2.{offset}')
                matches = [(ip_network(p).prefixlen, peer) for p, peer in rows if address in ip_network(p)]
                if matches:
                    peer = max(matches)[1]
                    expected[peer] = expected.get(peer, 0) + 1
                else:
                    uncovered += 1
            self.assertEqual(assess(prefixes[0], 'a', rows),
                             {'status': 'PASS' if expected.get('a') == 4 else 'FAIL',
                              'total': 4, 'uncovered': uncovered, 'by_peer': expected})


if __name__ == '__main__':
    unittest.main()
