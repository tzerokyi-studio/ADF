import unittest
from prefix_shadow import assess


class PrefixShadowTests(unittest.TestCase):
    def test_union_shadows_without_pair_containment(self):
        r = assess([('a', '10.0.0.0/25', 'allow'),
                    ('b', '10.0.0.128/25', 'deny'),
                    ('c', '10.0.0.0/24', 'allow')])['rules'][2]
        self.assertEqual((r['state'], r['reachable']), ('SHADOWED', 0))
        self.assertEqual(r['earlier'], [{'id': 'a', 'count': 128, 'opposite': False},
                                        {'id': 'b', 'count': 128, 'opposite': True}])

    def test_partial_and_actual_winner(self):
        rows = [('a', '10.0.0.0/25', 'deny'), ('b', '10.0.0.0/24', 'allow'),
                ('c', '10.0.0.0/25', 'allow')]
        r = assess(rows)['rules']
        self.assertEqual((r[1]['state'], r[1]['reachable']), ('PARTIAL', 128))
        self.assertEqual(r[2]['earlier'], [{'id': 'a', 'count': 128, 'opposite': True}])

    def test_disjoint_and_family(self):
        r = assess([('a', '0.0.0.0/0', 'deny'), ('b', '::/0', 'allow')])['rules']
        self.assertEqual([x['state'] for x in r], ['CLEAR', 'CLEAR'])
        self.assertEqual(r[1]['reachable'], 2**128)

    def test_identical_and_order(self):
        a = ('a', '192.0.2.1/32', 'allow')
        b = ('b', '192.0.2.1/32', 'deny')
        for rows in ([a, b], [b, a]):
            r = assess(rows)['rules']
            self.assertEqual((r[0]['reachable'], r[1]['reachable']), (1, 0))
            self.assertEqual(r[1]['earlier'][0]['id'], rows[0][0])

    def test_small_independent_address_oracle(self):
        import ipaddress
        rows = [('a', '192.0.2.4/30', 'deny'), ('b', '192.0.2.0/29', 'allow'),
                ('c', '192.0.2.8/31', 'deny'), ('d', '192.0.2.0/28', 'allow')]
        actual = assess(rows)['rules']
        counts = {key: 0 for key, _, _ in rows}
        for address in ipaddress.ip_network('192.0.2.0/28'):
            winner = next(k for k, c, _ in rows if address in ipaddress.ip_network(c))
            counts[winner] += 1
        self.assertEqual({r['id']: r['reachable'] for r in actual}, counts)

    def test_invalid_is_unknown(self):
        for rows in ([('a', '10.0.0.1/24', 'allow')], [('a', 'garbage', 'deny')],
                     [('a', '::/0', 'jump')], [('a', '::/0', 'allow')] * 2,
                     [('a', '::/0', 'allow')] * 257):
            self.assertEqual(assess(rows)['verdict'], 'UNKNOWN')

    def test_empty(self):
        self.assertEqual(assess([]), {'verdict': 'PASS', 'rules': []})
