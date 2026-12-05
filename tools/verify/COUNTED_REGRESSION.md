# verify.counted-regression

Compare additional counted static migration findings, without running a source scanner or changing source/baseline files.

**Origin:** Tzaim ui_role_gate.py, specifically the debt/snapshot/compare mechanism. Newly written extraction compatible with the existing JSON schema, not a copied rulepack. Keep within the owner's private workspace; no external redistribution/license assumption. Within ADF, this module owns counted classification, snapshot and comparison; Tzaim owns UI scanning, exemptions and domain reporting. External pinned consumers remain unchanged.

**Inputs:** trusted Tzaim baseline and full report JSON, identical policy and owner-manifest hashes, independently established matching target scope. Both JSON files use the existing [shared evidence reader](EVIDENCE_JSON.md), including its input bounds; ambiguous JSON is UNKNOWN. Python 3.9+ for the test suite; no external packages. The caller must establish scope, provenance and completeness; the flag is an assertion, not a proof.

```sh
python3 tools/verify/counted_regression.py baseline.json report.json --same-scope
```

**Output:** JSON verdict and additional counted findings; exit 0 PASS, 2 FAIL, 3 UNKNOWN on handled input/compatibility errors. CLI usage errors are not a condition verdict. Counts compare file/rule/fingerprint identity; review and authorized owner sites are excluded as in Tzaim. No claim about actual UI, correctness of the scanner, trustworthiness of the input, or absence of existing debt.

**Evidence:** executed the 10 subprocess CLI tests locally in an isolated temporary directory using Python 3.13.5; all passed. Verified GitHub blob SHA matches the tested files: tool `059a910a715256ea49b2cea414eb4edfa24bb11f`, tests `a5f7b903551153f9f50b402f38077c06ba6d0493`. Reproduce:
```sh
python3 -m unittest discover -s tools/verify -p test_counted_regression.py -v
```
Post-intake audit: six malformed/ambiguous input pairs returned false PASS in the original CLI and UNKNOWN after reuse of the shared reader. The ten unchanged tests and one new test method (six subcases) passed together. See [audit](../../experiments/038-post-intake-audit.md). The compare function's already-decoded input contract is unchanged.

Synthetic report fixtures only, no downstream app run, no original comparator parity experiment, no measured speed advantage. Candidate until trusted real Tzaim reports and existing comparator parity are checked.

**Intake feedback:** Separate the generic comparison mechanism from source heuristics and design policy. Reuse a full existing Tzaim gate instead of this extraction when it already supplies the needed verdict. Admit this independently only if reusable comparison of already collected observations demonstrably avoids unnecessary rescans or duplication. Do not add generic schemas or wrappers before that need is shown.

Distillation 057 extends the existing comparator with `hard` report findings. Such findings fail even when the identity is present in baseline debt or has an owner reason; migration subtraction is unchanged. New rules require matching policy digest and explicit scope. New regression fixtures are staged; no new execution or consumer parity claimed in this source-collection step.

## Shared implementation

The relocated Tzaim gate imports `debt`, `snapshot`, `compare_migration` and `finding_counts` directly. `compare_parts` is the sole baseline subtraction; the migration-only projection preserves Tzaim's debt fields while hard violations remain unconditional. The general `compare` includes both. Both local package gates use the shared bounded JSON reader; domain policy and schemas remain distinct. Repository-local Python imports do not add a shipped Rust dependency. Downstream pin migration and standalone upstream parity are not implied.

## Optional live-debt ratchet

```sh
python3 tools/verify/counted_regression.py baseline.json report.json --same-scope --require-live-debt
```

`--require-live-debt` additionally reports `stale_debt` (approved migration counts minus currently reproduced migration counts) and fails if any allowance is stale. This is useful when the owner wants a strictly shrinking allowance that cannot silently grandfather a reintroduced defect. It requires the same complete, independently established target scope and identical policies as the existing comparison. A missing or partial observation is not evidence of retirement. Existing report/manifest validation applies; hard findings always fail and cannot count as live migration debt. The default command and existing in-process projections are unchanged. The comparator never edits the baseline; after review, the owner can regenerate the snapshot and rerun.

Origin: Gstack [skill-bin-drift allowlist comparison](https://github.com/garrytan/gstack/blob/44df37961bdad86e9e4cacf5c99b3c391f69266e/scripts/skill-bin-drift.ts) and its [regression tests](https://github.com/garrytan/gstack/blob/44df37961bdad86e9e4cacf5c99b3c391f69266e/test/skill-bin-drift.test.ts). Adapted to the existing counted Tzaim schema and multiset semantics, not a port of its shell scanner or set-based source identity. No new global gate or automatic baseline change. Source scanner extraction remains separate and unresolved.
