import unittest
from vlan_link import assess


def end(tagged=(), native=None):
    return {'tagged': list(tagged), 'untagged': native}


class LinkTests(unittest.TestCase):
    def test_matching_trunk_and_access(self):
        for left, right, shared in ((end([20, 10], 999), end([10, 20], 999), [10, 20, 999]),
                                    (end(native=30), end(native=30), [30]),
                                    (end(), end(), [])):
            self.assertEqual(assess(left, right), {'status': 'PASS', 'shared_vlans': shared, 'mismatches': []})

    def test_missing_tag(self):
        result = assess(end([10, 20]), end([10, 30]))
        self.assertEqual(result, {'status': 'FAIL', 'shared_vlans': [10], 'mismatches': [
            {'kind': 'tagged-unmatched', 'from': 'left', 'vlan': 20},
            {'kind': 'tagged-unmatched', 'from': 'right', 'vlan': 30}]})

    def test_native_translation_and_tag_mismatch(self):
        result = assess(end([10], 20), end([20], 10))
        self.assertEqual(result['status'], 'FAIL')
        self.assertEqual(result['shared_vlans'], [])
        self.assertIn({'kind': 'untagged-mismatch', 'left': 20, 'right': 10}, result['mismatches'])
        self.assertEqual(assess(end(native=20), end([20]))['status'], 'FAIL')
        self.assertEqual(assess(end(native=20), end())['status'], 'FAIL')

    def test_unknown(self):
        for invalid in (None, {}, end([0]), end([4095]), end([True]), end([10, 10]),
                        end([10], 10), end(native='10'), {'tagged': [], 'untagged': None, 'other': 1}):
            self.assertEqual(assess(invalid, end())['status'], 'UNKNOWN')
            self.assertEqual(assess(end(), invalid)['status'], 'UNKNOWN')

    def test_finite_wire_oracle(self):
        from itertools import product
        vlans = (1, 2, 3)
        ends = [end([v for v, state in zip(vlans, states) if state == 1],
                    next((v for v, state in zip(vlans, states) if state == 2), None))
                for states in product(range(3), repeat=3) if states.count(2) <= 1]
        for left, right in product(ends, repeat=2):
            def wires(ep):
                values = {('tag', v): v for v in ep['tagged']}
                if ep['untagged'] is not None:
                    values[('plain', 0)] = ep['untagged']
                return values
            a, b = wires(left), wires(right)
            result = assess(left, right)
            self.assertEqual(result['status'], 'PASS' if a == b else 'FAIL')
            self.assertEqual(result['shared_vlans'], sorted(v for k, v in a.items() if b.get(k) == v))


if __name__ == '__main__':
    unittest.main()
