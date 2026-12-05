#!/usr/bin/env python3
"""Feedback promotion must never accept findings without a pinned reproduction."""
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
import sys
sys.path.insert(0, str(ROOT))
import q7_feedback_promote as promote
import q7_static_gate as gate


class PromoteTests(unittest.TestCase):
    def fixture(self, root):
        rules = root / "policy.json"
        rules.write_bytes(gate.DEFAULT_RULES.read_bytes())
        evidence = {
            "schema": promote.SCHEMA,
            "source_pr": 372,
            "original_blob_sha": "a" * 40,
            "rustify_sha": "b" * 40,
            "expected": "no production debug output",
            "actual": "emitted dbg!()",
            "rule": {"id": "new_review_rule", "pattern": r"\bdebug_assert!\s*\(",
                     "description": "Block debug assertion in supplied sample"},
            "positive_rust": "pub fn x() { debug_assert!(true); }",
            "negative_rust": "pub fn x() { let _ = true; }"
        }
        src = root / "proposal.json"
        src.write_text(json.dumps(evidence))
        return rules, src, evidence

    def test_promotion_adds_one_rule_and_permanent_case(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            rules, src, data = self.fixture(root)
            result = promote.promote(src, rules, root / "cases")
            self.assertEqual(result["status"], "PROMOTED_PENDING_REVIEW")
            self.assertEqual(gate.load(rules)[0]["revision"],
                             gate.load(gate.DEFAULT_RULES)[0]["revision"] + 1)
            case = json.loads((root / "cases/new_review_rule.json").read_text())
            self.assertEqual(case["source_pr"], 372)
            with self.assertRaisesRegex(ValueError, "already registered"):
                promote.promote(src, rules, root / "cases")

    def test_ambiguous_proposal_cannot_write_policy_or_case(self):
        import evidence_json
        self.assertIs(promote.read_json, evidence_json.load)
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            rules, src, data = self.fixture(root)
            before = rules.read_bytes()
            src.write_text(json.dumps(data)[:-1] + ', "source_pr": 999}')
            with self.assertRaises(ValueError):
                promote.promote(src, rules, root / "cases")
            self.assertEqual(rules.read_bytes(), before)
            self.assertFalse((root / "cases").exists())

    def test_promotion_uses_same_multiline_observation_as_gate(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            rules, src, data = self.fixture(root)
            data["rule"]["pattern"] = r"^debug_assert!\("
            data["positive_rust"] = "/* comment\n*/\ndebug_assert!(true);"
            data["negative_rust"] = 'let s = r#"debug_assert!(true)"#;'
            src.write_text(json.dumps(data))
            promote.promote(src, rules, root / "cases")
            candidate = root / "lib.rs"
            candidate.write_text(data["positive_rust"])
            self.assertIn(data["rule"]["id"], [f["id"] for f in gate.check([candidate], rules)["findings"]])
            candidate.write_text(data["negative_rust"])
            self.assertNotIn(data["rule"]["id"], [f["id"] for f in gate.check([candidate], rules)["findings"]])

    def test_negative_reproducer_must_not_match(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            rules, src, data = self.fixture(root)
            data["negative_rust"] = data["positive_rust"]
            src.write_text(json.dumps(data))
            with self.assertRaisesRegex(ValueError, "does not distinguish"):
                promote.promote(src, rules, root / "cases")
            self.assertFalse((root / "cases").exists())

    def test_source_provenance_must_be_real(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            rules, src, data = self.fixture(root)
            data["rustify_sha"] = "unverified"
            src.write_text(json.dumps(data))
            with self.assertRaisesRegex(ValueError, "compiler pin"):
                promote.promote(src, rules, root / "cases")


    def test_manual_port_v2_accepts_null_rustify_sha(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            rules, src, data = self.fixture(root)
            data.update({"schema": promote.SCHEMA_V2,
                         "source_pr": 493,
                         "original_source_path": "codebase/SelectableSelect.cs",
                         "conversion_origin": "manual_port", "rustify_sha": None})
            src.write_text(json.dumps(data))
            outcome = promote.promote(src, rules, root / "cases")
            self.assertEqual(outcome["conversion_origin"], "manual_port")
            self.assertFalse(outcome["rustify_regression_proven"])
            case = json.loads((root / "cases/new_review_rule.json").read_text())
            self.assertIsNone(case["rustify_sha"])

    def test_manual_port_cannot_steal_generator_provenance(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            rules, src, data = self.fixture(root)
            data.update({"schema": promote.SCHEMA_V2,
                         "original_source_path": "codebase/A.cs",
                         "conversion_origin": "manual_port"})
            src.write_text(json.dumps(data))
            with self.assertRaisesRegex(ValueError, "must not claim"):
                promote.promote(src, rules, root / "cases")
            self.assertFalse((root / "cases").exists())

    def test_generated_v2_needs_tool_sha_and_valid_source_path(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            rules, src, data = self.fixture(root)
            data.update({"schema": promote.SCHEMA_V2,
                         "original_source_path": "codebase/A.cs",
                         "conversion_origin": "rustify_generated", "rustify_sha": None})
            src.write_text(json.dumps(data))
            with self.assertRaisesRegex(ValueError, "compiler pin"):
                promote.promote(src, rules, root / "cases")
            data["rustify_sha"] = "b" * 40
            data["original_source_path"] = "codebase/../outside.cs"
            src.write_text(json.dumps(data))
            with self.assertRaisesRegex(ValueError, "source path"):
                promote.promote(src, rules, root / "cases")
            data["original_source_path"] = "codebase/A.cs"
            src.write_text(json.dumps(data))
            self.assertEqual(promote.promote(src, rules, root / "cases")["conversion_origin"],
                             "rustify_generated")

    def test_v2_unknown_origin_and_schema_fail_closed(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            rules, src, data = self.fixture(root)
            data.update({"schema": promote.SCHEMA_V2,
                         "original_source_path": "codebase/A.cs",
                         "conversion_origin": "unknown"})
            src.write_text(json.dumps(data))
            with self.assertRaisesRegex(ValueError, "unknown conversion origin"):
                promote.promote(src, rules, root / "cases")
            data["schema"] = "rustify/q7-feedback-proposal@999"
            src.write_text(json.dumps(data))
            with self.assertRaisesRegex(ValueError, "evidence schema"):
                promote.promote(src, rules, root / "cases")

if __name__ == "__main__":
    unittest.main()
