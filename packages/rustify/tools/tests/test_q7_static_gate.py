#!/usr/bin/env python3
"""Q7 post-emission rulepack regressions; no network, Cargo or C# execution."""
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest

SCRIPT = Path(__file__).resolve().parents[1] / "q7_static_gate.py"
spec = importlib.util.spec_from_file_location("q7_static_gate", SCRIPT)
gate = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gate)


class Q7StaticGateTests(unittest.TestCase):
    def test_valid_port_passes_without_parity_claim(self):
        with tempfile.TemporaryDirectory() as d:
            src = Path(d) / "lib.rs"
            src.write_text("pub fn sum(a: i32, b: i32) -> i32 { a + b }\n")
            result = gate.check([src])
            self.assertEqual(result["status"], "PASS_STATIC_POLICY_ONLY")
            self.assertFalse(result["rust_compiled"])
            self.assertFalse(result["behavior_parity_verified"])
            self.assertEqual(len(result["policy_sha256"]), 64)

    def test_feedback_rule_rejects_emitted_debug_macro(self):
        with tempfile.TemporaryDirectory() as d:
            src = Path(d) / "lib.rs"
            src.write_text("pub fn run() { dbg!(1); }\n")
            result = gate.check([src])
            self.assertEqual(result["status"], "FAIL")
            self.assertIn("debug_macro", [x["id"] for x in result["findings"]])

    def test_comments_and_strings_are_not_false_violations(self):
        with tempfile.TemporaryDirectory() as d:
            src = Path(d) / "lib.rs"
            src.write_text('pub fn label() -> &\x27static str { // dbg!(1)\n  "dbg!(2)"\n}\n')
            self.assertEqual(gate.check([src])["status"], "PASS_STATIC_POLICY_ONLY")

    def test_all_promoted_feedback_cases_replay(self):
        cases = SCRIPT.parent / "q7_feedback_cases"
        for path in sorted(cases.glob("*.json")) if cases.exists() else []:
            case = json.loads(path.read_text(encoding="utf-8"))
            rule = next((r for r in gate.load(gate.DEFAULT_RULES)[0]["rules"]
                         if r["id"] == case["rule"]["id"]), None)
            self.assertIsNotNone(rule, path.name)
            self.assertTrue(__import__("re").search(rule["pattern"],
                            gate.code_only(case["positive_rust"]), __import__("re").MULTILINE), path.name)
            self.assertFalse(__import__("re").search(rule["pattern"],
                             gate.code_only(case["negative_rust"]), __import__("re").MULTILINE), path.name)

    def test_shared_view_lexical_edges_and_real_code(self):
        from rust_source_view import code_only
        self.assertIs(gate.code_only, code_only)
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "lib.rs"
            path.write_text('/* /* nested */ dbg!(1); */\nlet s = r#"x" dbg!(2)"#;\n', encoding="utf-8")
            self.assertEqual(gate.check([path])["status"], "PASS_STATIC_POLICY_ONLY")
            path.write_text('/* /* nested */ dbg!(1); */\nlet s = r#"x" dbg!(2)"#;\ndbg!(3);\n', encoding="utf-8")
            self.assertEqual([f["id"] for f in gate.check([path])["findings"]], ["debug_macro"])
            path.write_text('/* unfinished', encoding="utf-8")
            with self.assertRaises(ValueError):
                gate.check([path])

    def test_shared_json_boundary_rejects_ambiguous_policy(self):
        import evidence_json
        self.assertIs(gate.read_json, evidence_json.load)
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "rules.json"
            original = gate.DEFAULT_RULES.read_text(encoding="utf-8").strip()
            path.write_text(original[:-1] + ', "rules": []}', encoding="utf-8")
            with self.assertRaises(ValueError):
                gate.load(path)

    def test_empty_inputs_and_duplicate_rules_fail_closed(self):
        with self.assertRaisesRegex(ValueError, "no emitted"):
            gate.check([])
        with tempfile.TemporaryDirectory() as d:
            policy = json.loads(gate.DEFAULT_RULES.read_text())
            policy["rules"].append(dict(policy["rules"][0]))
            path = Path(d) / "duplicates.json"
            path.write_text(json.dumps(policy))
            with self.assertRaisesRegex(ValueError, "duplicate"):
                gate.load(path)


if __name__ == "__main__":
    unittest.main()
