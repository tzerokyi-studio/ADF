import unittest
from itertools import product
from redis_script_keys import assess, slot


def crc_oracle(raw):
    crc = 0
    for value in raw:
        crc ^= value << 8
        for _ in range(8):
            crc = ((crc << 1) ^ (0x1021 if crc & 0x8000 else 0)) & 0xffff
    return crc % 16384


class ScriptKeysTests(unittest.TestCase):
    def test_known_vector(self):
        self.assertEqual(slot(b'123456789'), 0x31c3)
        self.assertEqual(slot(b'{user1000}:following'), slot(b'{user1000}:followers'))

    def test_upstream_derived_key_counterexample(self):
        key = b'ratelimit:sliding:42'
        seq = key + b':seq'
        result = assess([key], [key, seq], complete=True)
        self.assertEqual(result['status'], 'FAIL')
        self.assertEqual(result['undeclared_positions'], [1])
        self.assertEqual(len(result['slots']), 2)

    def test_same_slot_not_enough(self):
        key, seq = b'ratelimit:{42}:window', b'ratelimit:{42}:seq'
        self.assertEqual(assess([key], [key, seq], complete=True)['status'], 'FAIL')
        self.assertEqual(assess([key, seq], [key, seq], complete=True),
                         {'status': 'PASS', 'slots': [slot(b'42')], 'undeclared_positions': []})

    def test_unused_declared_keys_still_count(self):
        self.assertEqual(assess([b'a', b'b'], [b'a'], complete=True)['status'], 'FAIL')

    def test_invalid_and_incomplete(self):
        for a, b, c in (([b'a'], [b'a'], False), (['a'], [b'a'], True),
                        ([], [], True), ([b'a'], None, True), ([b'a'], [b'a'], 1)):
            self.assertEqual(assess(a, b, complete=c)['status'], 'UNKNOWN')

    def test_brace_edges(self):
        for key, raw in ((b'a{}b{x}', b'a{}b{x}'), (b'{{x}}', b'{x'),
                         (b'a{x', b'a{x'), (b'a}b{x}y', b'x'),
                         (b'{\x00}', b'\x00'), (b'', b'')):
            self.assertEqual(slot(key), crc_oracle(raw))

    def test_finite_crc_oracle(self):
        for n in range(5):
            for parts in product((b'a', b'{', b'}', b'\xff'), repeat=n):
                key = b''.join(parts)
                opens = [i for i, x in enumerate(key) if x == 123]
                closes = [i for i, x in enumerate(key) if opens and i > opens[0] and x == 125]
                raw = key[opens[0]+1:closes[0]] if closes and closes[0] > opens[0]+1 else key
                self.assertEqual(slot(key), crc_oracle(raw))


if __name__ == '__main__':
    unittest.main()
