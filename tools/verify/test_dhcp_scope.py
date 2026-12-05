import unittest
from itertools import combinations_with_replacement, product
from dhcp_scope import assess

N = '192.0.2.0/29'


def ip(n):
    return f'192.0.2.{n}'


def pool(a, b):
    return [ip(a), ip(b)]


class ScopeTests(unittest.TestCase):
    def test_disjoint_and_adjacent(self):
        self.assertEqual(assess(N, [pool(2, 3), pool(4, 5)], {'gateway': ip(1), 'nas': ip(6)}),
                         {'status': 'PASS', 'findings': []})
        self.assertEqual(assess(N, [], {})['status'], 'PASS')

    def test_inclusive_overlap(self):
        self.assertIn({'kind': 'pool-overlap', 'pools': [0, 1]},
                      assess(N, [pool(2, 4), pool(4, 5)], {})['findings'])

    def test_fixed_collisions(self):
        findings = assess(N, [pool(2, 4)], {'gateway': ip(2), 'nas': ip(2)})['findings']
        self.assertIn({'kind': 'fixed-collision', 'ip': ip(2), 'owners': ['gateway', 'nas']}, findings)
        self.assertIn({'kind': 'fixed-in-pool', 'owner': 'gateway', 'pool': 0}, findings)

    def test_network_broadcast_and_external(self):
        result = assess(N, [pool(0, 2), pool(6, 8)], {'a': ip(0), 'b': ip(7), 'c': ip(8)})
        self.assertEqual(result['status'], 'FAIL')
        self.assertEqual(result['findings'], [
            {'kind': 'pool-outside-host-range', 'pool': 0},
            {'kind': 'pool-outside-host-range', 'pool': 1},
            {'kind': 'fixed-outside-host-range', 'owner': 'a'},
            {'kind': 'fixed-in-pool', 'owner': 'a', 'pool': 0},
            {'kind': 'fixed-outside-host-range', 'owner': 'b'},
            {'kind': 'fixed-in-pool', 'owner': 'b', 'pool': 1},
            {'kind': 'fixed-outside-host-range', 'owner': 'c'},
            {'kind': 'fixed-in-pool', 'owner': 'c', 'pool': 1},
        ])

    def test_unknown(self):
        for args in ((N, [pool(4, 2)], {}), (N, [[True, ip(2)]], {}),
                     ('192.0.2.1/29', [], {}), ('192.0.2.0/31', [], {}),
                     ('2001:db8::/64', [], {}), (N, [], {'': ip(1)}), (N, None, {})):
            self.assertEqual(assess(*args)['status'], 'UNKNOWN')

    def test_finite_allocation_oracle(self):
        ranges = list(combinations_with_replacement(range(1, 7), 2))
        for (a, b), (c, d), fixed in product(ranges, ranges, range(1, 7)):
            left, right = set(range(a, b + 1)), set(range(c, d + 1))
            expected = not (left & right or fixed in left or fixed in right)
            result = assess(N, [pool(a, b), pool(c, d)], {'reserved': ip(fixed)})
            self.assertEqual(result['status'] == 'PASS', expected)


if __name__ == '__main__':
    unittest.main()
