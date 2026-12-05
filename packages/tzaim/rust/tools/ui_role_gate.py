#!/usr/bin/env python3
"""Rustify UI role inventory and non-regression gate (dev-only, stdlib).

Source heuristics are intentionally not an AST, screenshot, or acceptance test.
Review findings are obligations, not defects inferred from a regex. Existing
migration findings may be grandfathered by exact file/rule/matched-text counts;
new bypasses fail CI. Never run or modify the inspected application.
"""
import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path
import re
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[4] / "tools" / "verify"))
from counted_regression import compare_migration as compare, debt, snapshot, finding_counts
from evidence_json import load as read_json
from rust_source_view import without_comments as source_without_comments

RULES = Path(__file__).with_name("ui_role_rules.json")
SCHEMA = "rustify/ui-role-policy@1"


def load_rules(path):
    policy = read_json(Path(path))
    if policy.get("schema") != SCHEMA or not policy.get("rules"):
        raise ValueError("invalid UI policy")
    seen = set()
    for rule in policy["rules"]:
        if set(rule) != {"id", "role", "owner", "pattern", "description", "severity"}:
            raise ValueError("invalid rule fields")
        if not re.fullmatch(r"UI\d{3}", rule["id"]) or rule["id"] in seen:
            raise ValueError("invalid or duplicate rule id")
        if rule["severity"] not in {"migration", "review", "hard"}:
            raise ValueError("invalid severity")
        seen.add(rule["id"])
        re.compile(rule["pattern"])
    return policy, hashlib.sha256(path.read_bytes()).hexdigest()

def scan(root, targets, rules=RULES):
    policy, digest = load_rules(rules)
    root = root.resolve()
    files = set()
    for name in targets:
        p = root / name
        if not p.exists() or p.is_symlink() or not p.resolve().is_relative_to(root):
            raise ValueError(f"invalid target: {name}")
        for file in (p.rglob("*.rs") if p.is_dir() else [p]):
            if file.is_symlink() or not file.is_file() or file.suffix != ".rs" or not file.resolve().is_relative_to(root):
                raise ValueError(f"invalid Rust file: {file}")
            files.add(file)
    if not files:
        raise ValueError("no Rust files")
    findings = []
    for file in sorted(files):
        code = source_without_comments(file.read_text(encoding="utf-8"))
        rel = file.relative_to(root).as_posix()
        for rule in policy["rules"]:
            for match in re.finditer(rule["pattern"], code):
                line = code[code.rfind("\n", 0, match.start()) + 1:code.find("\n", match.end()) if "\n" in code[match.end():] else len(code)]
                snippet = " ".join(line.split())
                fingerprint = hashlib.sha256(snippet.encode()).hexdigest()[:20]
                findings.append({"file": rel, "line": code.count("\n", 0, match.start()) + 1,
                                 "id": rule["id"], "role": rule["role"], "owner": rule["owner"],
                                 "severity": rule["severity"], "fingerprint": fingerprint, "source": snippet,
                                 "description": rule["description"]})
    return {"schema": "rustify/ui-role-report@1", "policy_sha256": digest,
            "files_scanned": len(files), "findings": findings,
            "native_pixels_verified": False, "interaction_verified": False}

def classify_owner_sites(report, manifest, strict=True):
    """Allow only reviewed exact source sites, never blanket file exemptions."""
    payload = read_json(manifest)
    if payload.get("schema") != "rustify/ui-role-owners@1" or not isinstance(payload.get("sites"), list):
        raise ValueError("invalid owner manifest")
    entries = {}
    for site in payload["sites"]:
        if (set(site) != {"file", "id", "source", "count", "reason"}
                or not all(isinstance(site[k], str) and site[k].strip()
                           for k in ("file", "id", "source", "reason"))
                or type(site["count"]) is not int or site["count"] < 1):
            raise ValueError("invalid owner site")
        key = (site["file"], site["id"], site["source"])
        if key in entries:
            raise ValueError("duplicate owner site")
        entries[key] = site
    seen = Counter()
    for finding in report["findings"]:
        key = (finding["file"], finding["id"], finding["source"])
        if key in entries:
            if finding["severity"] == "hard":
                raise ValueError(f"hard rule cannot be exempted: {finding['id']} {finding['file']}")
            seen[key] += 1
            site = entries[key]
            if seen[key] <= site["count"]:
                finding["owner_reason"] = site["reason"]
    if strict:
        for key, site in entries.items():
            if seen[key] != site["count"]:
                raise ValueError(f"owner site count changed: {key[0]} {key[1]} (expected {site['count']}, got {seen[key]})")
    report["owner_manifest_sha256"] = hashlib.sha256(manifest.read_bytes()).hexdigest()
    report["classified_owner_sites"] = sum("owner_reason" in f for f in report["findings"])
    return report

def suggest(report):
    """Return scoped migration hints; lexical matches do not authorize patches."""
    result = []
    for f in report["findings"]:
        if "owner_reason" in f:
            continue
        key = (f["id"], f["owner"])
        if key == ("UI040", "chrome_controls::settings_button"):
            api = "tzaim_ui::components::chrome_controls::settings_button(ui, accessible_name)"
            bind = ["actual settings command", "localized accessible_name", "existing navigation callback"]
        elif key == ("UI041", "chrome_controls::theme_toggle"):
            api = "tzaim_ui::components::chrome_controls::theme_toggle(ui, &mut dark, accessible_name)"
            bind = ["authoritative applied dark state", "localized accessible_name", "same-interaction theme update"]
        elif key == ("UI039", "Tzaim progress::capsule / progress::paint and shared slider"):
            constructors = set(re.findall(r"\b(ProgressBar|Slider)\s*::\s*new\s*\(", f["source"]))
            if constructors == {"ProgressBar"}:
                api = "tzaim_ui::components::progress::bar"
                bind = ["actual progress state", "semantic track/fill", "accessible label"]
            elif constructors == {"Slider"}:
                api = "tzaim_ui::components::value_slider::show"
                bind = ["actual value/range/step", "theme", "accessible label"]
            else:
                api = "T12: resolve progress / slider / rail paint owner"
                bind = ["actual semantic role and paint ownership"]
        else:
            continue
        result.append({"file": f["file"], "line": f["line"], "id": f["id"],
                       "contract": "T12" if f["id"] == "UI039" else "T05a", "source": f["source"],
                       "fingerprint": f["fingerprint"], "api": api,
                       "bind": bind, "kind": "REVIEW_REQUIRED",
                       "verify": ["rescan", "compile", "T12 rail geometry and runtime" if f["id"] == "UI039" else "T05a runtime fixed-role batch"]})
    return result


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, required=True)
    parser.add_argument("--targets", nargs="+", required=True)
    parser.add_argument("--rules", type=Path, default=RULES)
    parser.add_argument("--report", type=Path)
    parser.add_argument("--suggest", action="store_true", help="Return scoped shared-API migration hints; never edit source")
    parser.add_argument("--owners", type=Path, help="Reviewed exact source owner sites (not wildcard exclusions)")
    group = parser.add_mutually_exclusive_group()
    group.add_argument("--zero-debt", action="store_true", help="Require no unclassified migration sites; review findings remain visible")
    group.add_argument("--baseline", type=Path)
    group.add_argument("--baseline-root", type=Path, help="Compare against prior source using the same current policy; does not write or bless a baseline")
    group.add_argument("--write-initial-baseline", type=Path)
    args = parser.parse_args(argv)
    try:
        report = scan(args.root, args.targets, args.rules)
        if args.owners:
            classify_owner_sites(report, args.owners)
        report["status"] = "INVENTORY_ONLY"
        if args.write_initial_baseline:
            with args.write_initial_baseline.open("x", encoding="utf-8") as out:
                json.dump(snapshot(report), out, indent=2)
                out.write("\n")
        if args.zero_debt:
            extra = debt(report)
            report["current_debt"] = sum(extra.values())
            report["status"] = "NEW_BYPASS" if extra else "ZERO_STATIC_MIGRATION_DEBT"
        if args.baseline or args.baseline_root:
            if args.baseline_root:
                previous = scan(args.baseline_root, args.targets, args.rules)
                if args.owners:
                    classify_owner_sites(previous, args.owners, strict=False)
                baseline = snapshot(previous)
            else:
                baseline = read_json(args.baseline)
            extra = compare(report, baseline)
            report["baseline_debt"] = sum(item["count"] for item in baseline["debt"])
            report["current_debt"] = sum(debt(report).values())
            report["new_findings"] = [
                {"file": f, "id": i, "fingerprint": h, "count": n}
                for (f, i, h), n in sorted(extra.items())
            ]
            report["new_debt"] = sum(extra.values())
            report["status"] = "NEW_BYPASS" if extra else "NO_NEW_STATIC_BYPASS"
        hard = finding_counts(report)[1]
        report["hard_violations"] = sum(hard.values())
        if hard:
            report["status"] = "HARD_CONTRACT_VIOLATION"
        if args.suggest:
            report["suggestions"] = suggest(report)
        if args.report:
            args.report.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        if args.suggest:
            print(report["status"])
            hinted = set()
            for hint in report["suggestions"]:
                line = f'{hint["file"]}:{hint["line"]} → {hint["api"]}'
                if line not in hinted:
                    print(line)
                    hinted.add(line)
            covered = {(h["file"], h["line"], h["id"]) for h in report["suggestions"]}
            for finding in report["findings"]:
                if "owner_reason" not in finding and (finding["file"], finding["line"], finding["id"]) not in covered:
                    print(f'{finding["file"]}:{finding["line"]} → REVIEW {finding["id"]}: {finding["owner"]}')
        else:
            print(json.dumps({k:v for k,v in report.items() if k != "findings"} |
                             {"finding_count": len(report["findings"]),
                              "by_rule": dict(Counter(f["id"] for f in report["findings"]))}, ensure_ascii=False))
        return 2 if report["status"] in {"NEW_BYPASS", "HARD_CONTRACT_VIOLATION"} else 0
    except (OSError, ValueError, KeyError, TypeError, AttributeError, re.error) as exc:
        print(f"RUSTIFY_UI_ROLE_GATE_ERROR: {exc}", file=sys.stderr)
        return 3

if __name__ == "__main__":
    sys.exit(main())
