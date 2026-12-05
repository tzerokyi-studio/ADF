#!/usr/bin/env python3
"""Rustify Q7 post-emission feedback gate (stdlib, zero-install).

The registry is machine readable. downstream consumer mirrors this exact rulepack and
uses it in worker preflight, immutable completion, and PR CI. This tool never
claims Rust compilation, source-language execution, or behavioral equivalence.
"""
import argparse
import hashlib
import json
from pathlib import Path
import re
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "tools" / "verify"))
from evidence_json import load as read_json
from rust_source_view import code_only

DEFAULT_RULES = Path(__file__).with_name("q7_static_rules.json")
SCHEMA = "rustify/q7-static-rulepack@1"


def load(path):
    obj = read_json(Path(path))
    if obj.get("schema") != SCHEMA or not isinstance(obj.get("rules"), list):
        raise ValueError("bad rulepack schema")
    seen = set()
    for rule in obj["rules"]:
        if set(rule) != {"id", "pattern", "description"}:
            raise ValueError("unexpected rule fields")
        name = rule["id"]
        if not isinstance(name, str) or not re.fullmatch(r"[a-z][a-z0-9_]{3,64}", name) or name in seen:
            raise ValueError("bad/duplicate rule ID")
        if not isinstance(rule["pattern"], str) or len(rule["pattern"]) > 200:
            raise ValueError("rule pattern too long")
        re.compile(rule["pattern"])
        seen.add(name)
    digest = hashlib.sha256(json.dumps(obj, sort_keys=True, separators=(",", ":"),
                                      ensure_ascii=False).encode("utf-8")).hexdigest()
    return obj, digest


def check(paths, policy=DEFAULT_RULES):
    rules, digest = load(policy)
    if not paths:
        raise ValueError("no emitted Rust files")
    findings = []
    for raw in paths:
        path = Path(raw)
        if not path.is_file() or path.is_symlink() or path.suffix != ".rs":
            raise ValueError("Rust input is missing/symlinked/not .rs: " + str(path))
        code = code_only(path.read_text(encoding="utf-8"))
        for rule in rules["rules"]:
            if re.search(rule["pattern"], code, re.MULTILINE):
                findings.append({"file": str(path), "id": rule["id"],
                                 "description": rule["description"]})
    return {"schema": "rustify/q7-post-emission@1",
            "policy_sha256": digest,
            "files_scanned": len(paths),
            "status": "FAIL" if findings else "PASS_STATIC_POLICY_ONLY",
            "findings": findings,
            "rust_compiled": False,
            "behavior_parity_verified": False}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rules", default=str(DEFAULT_RULES))
    parser.add_argument("--rust", nargs="+", required=True)
    parser.add_argument("--report", help="write JSON report, even if policy violations")
    args = parser.parse_args(argv)
    try:
        result = check(args.rust, args.rules)
        if args.report:
            Path(args.report).write_text(json.dumps(result, indent=2) + "\n")
        print(json.dumps(result, ensure_ascii=False))
        return 2 if result["status"] == "FAIL" else 0
    except (OSError, ValueError, KeyError, TypeError, AttributeError, re.error) as exc:
        print("RUSTIFY_Q7_GATE_FAIL_CLOSED " + str(exc), file=sys.stderr)
        return 3


if __name__ == "__main__":
    sys.exit(main())
