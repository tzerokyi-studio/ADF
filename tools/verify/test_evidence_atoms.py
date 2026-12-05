import hashlib
import json
import unittest
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'analyze'))
import batch_plan
import premise_review

import evidence_json as common
import metric_trial
import skill_parity
import rollout_decision
import report_gate
import rust_gate


class EvidenceAtomsTests(unittest.TestCase):
    def test_shared_identity_and_text(self):
        self.assertIs(metric_trial.text, common.nonempty_text)
        self.assertIs(skill_parity.text, common.nonempty_text)
        self.assertIs(report_gate.text, common.nonempty_text)
        self.assertIs(rust_gate.nonempty, common.nonempty_text)
        self.assertIs(metric_trial.digest, skill_parity.digest)
        self.assertIs(batch_plan.nonempty, common.nonempty_text)
        self.assertIs(premise_review.text, common.nonempty_text)
        self.assertIs(batch_plan.digest, common.hex_identity)
        self.assertIs(premise_review.digest, common.hex_identity)
        self.assertIs(batch_plan.contract_hash, common.contract_hash)
        for value in ('', '  ', None, True, 1, []):
            self.assertFalse(common.nonempty_text(value))
        self.assertTrue(common.nonempty_text(' 한글 '))
        for value in ('a'*63, 'A'*64, 'g'*64, 'a'*64+'\n', True, None):
            self.assertFalse(common.hex_identity(value))
        self.assertTrue(common.hex_identity('a'*64))
        self.assertFalse(common.hex_identity('a'*40))
        self.assertTrue(common.hex_identity('a'*40, (40, 64)))

    def test_integer_boundary(self):
        self.assertIs(metric_trial.integer, rollout_decision.integer)
        for value in (True, False, 1.0, -1, 2**53, None):
            self.assertFalse(common.bounded_integer(value))
        self.assertTrue(common.bounded_integer(0))
        self.assertTrue(common.bounded_integer(2**53-1))
        self.assertFalse(common.bounded_integer(0, 1))

    def test_hash_compatibility(self):
        self.assertIs(metric_trial.contract_hash, skill_parity.contract_hash)
        for value in ({'z': '한글', 'a': [1, True, None]}, [{'id': 'a', 'reads': []}], {}):
            expected = hashlib.sha256(json.dumps(value, sort_keys=True, separators=(',', ':'), allow_nan=False).encode()).hexdigest()
            self.assertEqual(common.contract_hash(value), expected)
        with self.assertRaises(ValueError):
            common.contract_hash({'x': float('nan')})
