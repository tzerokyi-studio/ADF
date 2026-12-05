#!/usr/bin/env python3
"""Promote a review finding into a tested, versioned Rustify feedback rule.

This tool accepts machine-readable evidence, not a freeform instruction.
It updates Rustify's canonical rulepack and creates a permanent positive/
negative regression case. After review/merge, the downstream sync Action
mirrors the policy into downstream consumer's worker/PR gates.
"""
import argparse
import json
from pathlib import Path
import re
import sys

import q7_static_gate as gate
from evidence_json import load as read_json

SCHEMA = "rustify/q7-feedback-proposal@1"
SCHEMA_V2 = "rustify/q7-feedback-proposal@2"
CASES = Path(__file__).with_name("q7_feedback_cases")
MAX_SAMPLE = 8000


def promote(proposal_path, rules=gate.DEFAULT_RULES, cases=CASES):
    evidence = read_json(Path(proposal_path))
    required = {"schema", "source_pr", "original_blob_sha", "rustify_sha",
                "expected", "actual", "rule", "positive_rust", "negative_rust"}
    if not isinstance(evidence, dict):
        raise ValueError("invalid feedback evidence schema")
    schema = evidence.get("schema")
    if schema == SCHEMA:
        if set(evidence) != required:
            raise ValueError("invalid feedback evidence schema")
        origin = "rustify_generated"
    elif schema == SCHEMA_V2:
        if set(evidence) != required | {"conversion_origin", "original_source_path"}:
            raise ValueError("invalid feedback evidence schema")
        origin = evidence["conversion_origin"]
        if origin not in ("manual_port", "rustify_generated"):
            raise ValueError("unknown conversion origin")
        path = evidence["original_source_path"]
        if (not isinstance(path, str) or not path.startswith("codebase/")
                or not path.endswith(".cs") or
                any(part in ("", ".", "..") for part in path.split("/"))):
            raise ValueError("invalid original source path")
    else:
        raise ValueError("invalid feedback evidence schema")
    if type(evidence["source_pr"]) is not int or evidence["source_pr"] <= 0:
        raise ValueError("real source PR required")
    if (not isinstance(evidence["original_blob_sha"], str)
            or not re.fullmatch("[0-9a-f]{40}", evidence["original_blob_sha"])):
        raise ValueError("missing immutable source pin")
    rustify_sha = evidence["rustify_sha"]
    if origin == "manual_port":
        if rustify_sha is not None:
            raise ValueError("manual port must not claim a Rustify tool SHA")
    elif not isinstance(rustify_sha, str) or not re.fullmatch("[0-9a-f]{40}", rustify_sha):
        raise ValueError("missing immutable Rustify compiler pin")
    for key in ("expected", "actual", "positive_rust", "negative_rust"):
        if not isinstance(evidence[key], str) or not 0 < len(evidence[key]) <= MAX_SAMPLE:
            raise ValueError("concrete positive/negative reproduction required")
    policy, _ = gate.load(rules)
    rule = evidence["rule"]
    if not isinstance(rule, dict) or set(rule) != {"id", "pattern", "description"}:
        raise ValueError("rule must have ID, regex, description")
    if not isinstance(rule["id"], str) or not re.fullmatch("[a-z][a-z0-9_]{3,64}", rule["id"]):
        raise ValueError("invalid rule ID")
    if not isinstance(rule["pattern"], str) or not 0 < len(rule["pattern"]) <= 200:
        raise ValueError("invalid pattern length")
    if any(item["id"] == rule["id"] for item in policy["rules"]):
        raise ValueError("rule already registered")
    regex = re.compile(rule["pattern"], re.MULTILINE)
    positive = bool(regex.search(gate.code_only(evidence["positive_rust"])))
    negative = bool(regex.search(gate.code_only(evidence["negative_rust"])))
    if not positive or negative:
        raise ValueError("feedback rule does not distinguish reproduced bad/good Rust")
    if type(policy.get("revision")) is not int or policy["revision"] < 1:
        raise ValueError("cannot increment invalid policy revision")
    policy["revision"] += 1
    policy["rules"].append(rule)
    cases = Path(cases)
    path = cases / (rule["id"] + ".json")
    if path.exists():
        raise ValueError("regression case already exists")
    cases.mkdir(parents=True, exist_ok=True)
    with path.open("x", encoding="utf-8") as out:
        json.dump(evidence, out, ensure_ascii=False, indent=2)
        out.write("\n")
    Path(rules).write_text(json.dumps(policy, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    return {"status": "PROMOTED_PENDING_REVIEW", "rule": rule["id"],
            "conversion_origin": origin, "rustify_regression_proven": False,
            "policy_revision": policy["revision"], "regression_case": str(path)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--proposal", required=True)
    parser.add_argument("--rules", default=str(gate.DEFAULT_RULES))
    parser.add_argument("--cases", default=str(CASES))
    args = parser.parse_args()
    try:
        print(json.dumps(promote(args.proposal, args.rules, args.cases)))
        return 0
    except (ValueError, KeyError, TypeError, OSError, re.error) as exc:
        print("RUSTIFY_FEEDBACK_PROMOTION_FAILED " + str(exc), file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
