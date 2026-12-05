"""Scoped executable checks, not an independent skill or live-chain trial."""
from decimal import Decimal, localcontext
from fractions import Fraction
import hashlib
from pathlib import Path
import subprocess
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'tools' / 'verify'))
from skill_parity import contract_hash, decide


class ReuseTests(unittest.TestCase):
    def test_exact_normalization_and_missing_effects(self):
        samples = [(10**18, 6), (10**18, 18), (2**256 - 1, 18)]
        expected = [Fraction(10**12), Fraction(1), Fraction(2**256 - 1, 10**18)]
        with localcontext() as ctx:
            ctx.prec = 28
            source = [Fraction(Decimal(raw) / Decimal(10**d)) for raw, d in samples]
        candidate = [Fraction(raw, 10**d) for raw, d in samples]
        self.assertEqual(source[:2], expected[:2])
        self.assertNotEqual(source[2], expected[2])
        self.assertEqual(candidate, expected)
        ids = ['runtime-decimals', 'chain-token-cache', 'bridge-refresh',
               'exact-normalization', 'comparison-units', 'solidity-ts-handoff']
        sha = lambda v: hashlib.sha256(repr(v).encode()).hexdigest()
        c = dict(source_sha256=sha('source Decimal division'),
                 candidate_sha256=sha('stdlib Fraction division'),
                 environment_sha256=sha((sys.version, 28)),
                 grader_sha256=sha('exact rational equality'), required_effects=ids,
                 cases=[dict(id='arithmetic', task_sha256=sha((samples, expected)), trials=1,
                             criteria=[dict(id='small', effect='exact-normalization', requirement='both small values exact'),
                                       dict(id='large', effect='exact-normalization', requirement='uint256 boundary exact')])])
        observations = []
        for arm, values in [('source', source), ('candidate', candidate)]:
            observations.append(dict(case='arithmetic', trial=1, arm=arm,
                contract_sha256=contract_hash(c), run_id='local-expression-' + arm,
                artifact='inline computed values', obligations=[
                    dict(gate='small', verdict='PASS' if values[:2] == expected[:2] else 'FAIL', sources=[repr(values[:2])]),
                    dict(gate='large', verdict='PASS' if values[2] == expected[2] else 'FAIL', sources=[repr(values[2])])]))
        out = decide(dict(schema='adf/skill-parity@1', contract=c, observations=observations))
        self.assertEqual([r['status'] for r in out['comparisons']], ['PRESERVED', 'GAIN'])
        self.assertEqual(out['verdict'], 'UNKNOWN')
        self.assertEqual(out['effect_coverage']['missing'], sorted(set(ids) - {'exact-normalization'}))

    def test_existing_keccak_provider(self):
        def keccak(data):
            return subprocess.run(['openssl', 'dgst', '-keccak-256', '-binary'],
                                  input=data, check=True, capture_output=True).stdout.hex()
        self.assertEqual(keccak(b'hello'), '1c8aff950685c2ed4bc3174f3472287b56d9517b9c948127319a09a7a36deac8')
        self.assertNotEqual(keccak(b'hello'), hashlib.sha3_256(b'hello').hexdigest())
        self.assertEqual(keccak(b'transfer(address,uint256)')[:8], 'a9059cbb')


if __name__ == '__main__':
    unittest.main()
