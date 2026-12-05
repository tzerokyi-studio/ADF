# verify.scanner-report — scoped report interpreter

JSON CLI inputs use the shared [evidence JSON boundary](EVIDENCE_JSON.md); invalid or unsupported input stays UNKNOWN.

```sh
python3 tools/verify/report_gate.py semgrep report.json --targets approved-targets.json --scanner-exit 0
```

Use an actual successful scanner run and an independently approved nonempty JSON array of exact path strings (Semgrep `paths.scanned`) or HTTP(S) URL strings (axe page `url`). The caller must bind these observations to the approved scanner version, configuration, revision, environment and run. Do not invent a target set from the report to make it pass. No scanner is installed or launched by this interpreter.

- Normalize the tool-specific report into observed targets and severity levels.
- Apply the upstream threshold: Semgrep ERROR/HIGH/CRITICAL; axe serious/critical.
- Require successful scanner exit, complete supported report shape, known severity values and an exact approved target set. Return UNKNOWN for unsupported/incomplete observations. Repeated page reports count their findings; expected target strings must be unique.
- Return only counts and PASS/FAIL/UNKNOWN (exit 0/2/3). No finding text or private paths/URLs are echoed.

This is distinct from [counted regression](COUNTED_REGRESSION.md): a severity threshold tests an absolute ceiling, while counted regression detects increases in identified findings against a compatible baseline. Neither replaces the other. Existing Rust and Tzaim checks stay unchanged. No new mandatory workflow stage, language requirement, or generic router.

Provenance: [Addy quality gate](https://github.com/addyosmani/agent-skills/blob/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/skills/constraint-driven-development/scripts/quality-gate.mjs) and [CLI tests](https://github.com/addyosmani/agent-skills/blob/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/scripts/quality-gate-test.js), MIT ([notice](licenses/addy-agent-skills-MIT.txt)). Python standard library adaptation; stricter target and URL validation and ADF exit codes are intentional differences. See [batch 002](../../experiments/003-scanner-report-distillation.md) for evidence and deferred atoms.

Reproduce the local tests:
```sh
python3 -m unittest discover -s tools/verify -p test_report_gate.py -v
```

## Single-page pa11y report (candidate extension)

```sh
python3 tools/verify/report_gate.py pa11y report.json --targets approved-targets.json --scanner-exit 2 --observed-target https://example.test/
```

The pa11y 9.1.1 JSON reporter emits an array of issues without page identity. Supply a separately observed URL tied to the actual successful single-page scan, not a copied approved URL or inferred identity. The approved target list must match that one URL. A trusted collector must bind the final page, scanner settings, version, report and exit status; the interpreter does not establish that provenance. File mode and multi-page aggregation are outside this extension. Do not pass an externally asserted target to the existing axe or Semgrep modes.

- Exit 0 or 2 from pa11y is eligible for interpretation; exit 2 means violations, not necessarily tool failure. Other scanner exit statuses remain unsupported. For this error-blocking policy, exit 2 without an error finding is inconsistent and UNKNOWN.
- Exact integer typeCode 1/2/3 maps to serious/moderate/minor respectively. An optional type must agree. Unsupported codes or malformed rows block instead of silently becoming minor. Serious findings fail regardless of whether the upstream process returned 0 or 2.
- The result uses the existing redacted count and PASS/FAIL/UNKNOWN interface, not a second gate.

For a two-engine URL audit, assess each authentic report separately against the same approved target; both required automatic checks must pass. Keep a failed or unknown engine visible, even when the other is clean. Do not sum two reports as unique defects: engines can report overlapping findings. Automated thresholds are not proof of WCAG conformance, keyboard use, screen-reader behavior or visual usability. Those require their own appropriate evidence and policy; untested manual checks remain unknown. No new scanner runner, automatic package install, or full-accessibility verdict.

Source: [Addy accessibility audit script](https://github.com/addyosmani/agent-skills/blob/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/skills/accessibility-engineering/scripts/audit-a11y.sh), MIT (notice above). Test with `python3 -m unittest discover -s tools/verify -p 'test_pa11y_report.py' -v`. See [distillation 022](../../experiments/024-accessibility-report-distillation.md) for observed comparison and remaining effects.
