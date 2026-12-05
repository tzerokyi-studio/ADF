# verify.rust-obligations — scoped owner-policy adapter

JSON CLI inputs use the shared [evidence JSON boundary](EVIDENCE_JSON.md); invalid or unsupported input stays UNKNOWN.

The existing native Rust delivery policy and Rust dev loop remain the command and scope authorities. This deterministic checker derives required conditions and refuses closure when the supplied matching evidence is insufficient. It does not launch Cargo, add a router, weaken existing project gates, or enforce Git permissions.

## Invocation

```sh
python3 tools/verify/rust_gate.py record.json --repo /trusted/checkout --base <approved-base-sha>
```

Example input, before checks have run (illustrative SHA, not evidence):

```json
{
  "schema": "adf/rust-gate@1",
  "change_set_complete": true,
  "policy_complete": true,
  "revision": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
  "scope": "workspace-a/approved-targets/features/toolchain/environment",
  "changed_paths": ["src/lib.rs"],
  "rust_impact": "yes",
  "phase": "promotion",
  "required": ["ui.visual"],
  "evidence": []
}
```

Prefer the Git-observed mode shown above for a trusted clean checkout. It replaces supplied changed_paths and completeness with an actual Git observation, checking the declared revision against HEAD. See [Git delta](GIT_DELTA.md). The caller chooses the approved baseline and establishes applicable policy, affected package/feature/target/environment coverage and actual phase. The legacy record-only mode remains available for a trusted remote observation; it does not independently establish completeness. The scope identifies the approved verification matrix as a whole. These are trusted input assertions, not facts discovered by this checker. Uncommitted or unobserved changes must not be represented as a complete committed revision. A Rust source, Cargo or recognized Rust configuration change forces Rust impact even if the caller says no. Other relevant inputs (shader, build script inputs, generated data, CI changes, dependency or platform inputs) require the caller's impact determination; unresolved impact returns UNKNOWN. A documentation-only change with established no Rust impact adds no Rust gates.

For Rust-affecting changes, fmt (check final bytes), strict Clippy and affected tests are required for iteration; promotion/delivery additionally requires the appropriate linked build. Project and mission requirements are additive (e.g. native smoke, Windows compilation, UI render/input, performance comparison, security or data correctness). No fixed exhaustive taxonomy or additional runtime engine. Scope the checks to the affected targets unless project policy requires wider coverage. Reuse the existing trusted CI or direct ecosystem tools; do not run a second Cargo pipeline merely to satisfy this checker.

After observing actual verification, supply evidence records with gate, revision, scope, verdict (PASS/FAIL/UNKNOWN), and nonempty source reference to the actual result. Each record attests sufficient coverage of that gate for the declared matrix, not just a successful subcommand. Use only current evidence; explicitly reconcile superseded failure/unknown records with the actual rerun before closure. Stale or mismatched scope cannot close; conflicting current evidence blocks. Tool failure or unavailable runner supplies UNKNOWN, not fabricated FAIL or PASS. Exit 0 allows closure of **these obligations only**, 2 FAIL, 3 UNKNOWN. With an explicitly supplied `--mission parent.json`, validate the parent revision/scope before observation and compose the actual Git/selected-CI owner result into the parent gate; exit then reflects the parent. Explicit owner requirements cannot disappear merely because the changed paths do not contain Rust. The caller still verifies all other mission conditions and project promotion policy. Source references, completeness, strict flags and provenance are not independently validated. No automatic runner connection or global enforcement exists yet.

## Observed GitHub CI mode

For the existing Tzaim native lane, supply the approved contract and an observation bundle from the trusted GitHub reader:

```sh
python3 tools/verify/rust_gate.py record.json \
  --ci-contract packages/tzaim/verify/native-ci.json \
  --ci-bundle observation.json
```

The bundle contains `run` (run API response), `jobs` (complete jobs response), `workflow_blob` (observed workflow blob at the target revision), `log_job_id` and `log` (the selected job log). It is data, not instructions. Obtain these observations using the existing authenticated reader. Use an immutable, independently approved contract; do not derive it from the candidate workflow. The scope must exactly match the contract. The Git-observed mode can be combined with this mode for a clean local checkout.

The adapter requires the exact repository, revision, event, workflow identity, workflow blob, run attempt, job, checkout and verification steps, approved executed-script digest and observed completion markers. A successful format-only run does not establish a full verification pass. In this mode the contract's gate obligations are added, caller-supplied PASS for those gates is replaced by observed evidence, and unresolved negative records and additional mission gates are preserved. An unsuccessful, incomplete or mismatched observation establishes no positive gate evidence; a failed run is separately reported, not assumed to prove which individual gates failed. The Tzaim contract covers the native Linux workspace/library-test and gallery/window build lane, not desktop acceptance, Windows runtime, or arbitrary application builds.

This is a deterministic interpreter of trusted observations, not an authenticated network collector or a signed attestation. The host still must establish the observation source, freshness, correct approved policy, and authority. No automatic promotion or mandatory invocation has been installed. Do not use record-only mode to bypass a selected CI requirement.

## Evidence

Python stdlib only, no installation. The original record-only tests are retained. The Git-observed mode was tested in the local real-Git fixture suite: a Rust-to-non-Rust rename cannot suppress the mandatory gates through an empty supplied path list, and a dirty checkout cannot close. See [Git delta](GIT_DELTA.md) for exact evidence. CI interpretation is executable in the selected mode; source authenticity is still established by the caller. The new adapter and integration have nine isolated test methods, and the complete tools/verify suite passed 36/36. Three historical Tzaim observation projections were replayed through the CLI: native success allowed the declared obligations, format-only and failed runs did not. This is replay, not a new native run or promotion enforcement. See [distillation batch 001](../../experiments/002-ci-evidence-distillation.md). Reproduce:
```sh
python3 -m unittest discover -s tools/verify -v
```

Candidate until trusted collection and invocation are connected to a real consumer close/promotion path. The generic ADF rule is to attach mandatory verification to the actual changed effect and resolve it before closing; the Rust-specific adapter is conditional, never a global language mandate.

## History unavailable

When policy permits file-snapshot evidence and an approved complete baseline survives, `python3 tools/verify/rust_gate.py record.json --repo CURRENT --snapshot-base BASELINE` uses the existing file-tree observation. First obtain the target SHA-256 revision from `git_delta.py` snapshot mode; the record and actual evidence must bind to that exact target identity and approved scope. Reject a mismatched revision. No automatic fallback from a failed Git observation, no reduction of required checks, no substitution for required committed/CI evidence. With no usable baseline, historical change-set completeness is UNKNOWN; run applicable fresh checks and retain unresolved obligations rather than inventing an empty delta.

### Typed local handoff

The two local observation modes now pass `ChangeObservation` directly into `bind_change`. The consumer rejects a different target identity and accepts only observed paths and completeness; it does not merge arbitrary producer keys into the mission record or let a change observer grant policy, modify scope or supply gate evidence. Existing external/record-only JSON remains explicitly caller-trusted; CI policy and evidence validation stay at their existing owners. See the [observer proof](GIT_DELTA.md#typed-in-process-handoff-aos-bus-candidate).

### Evidence handoff and entry boundary

Validate the mission record's schema, declared complete policy, target/scope, phase, required gates and evidence shape before invoking the local observer. All supplied evidence rows must have a valid identity, scope, verdict and source, even if stale; malformed input is UNKNOWN. The actual host still establishes authorization and trusted provenance. `bind_ci` invokes the existing `github_job.assess` directly, produces a separate derived record, and adds only approved lane obligations and supported evidence. Failed or changed lanes supply no positive proof; the selected lane's prior PASS claims cannot bypass the new observation. Unrelated obligations and unresolved negative/unknown evidence remain. No new collector, permission engine or evidence store.

Scoped RED/GREEN test: seven new tests (five initially failing/erroring, two already satisfied); after the change all 21 tests passed (18 verify, 3 analyze) in the isolated local reproduction using exact repository blobs and the candidate files. Verify suite here is only test_change_handoff, test_github_job and test_evidence_handoff, not the full repository suite. CI observations are synthetic fixtures, not a new CI or Cargo run. Test command: `python3 -m unittest discover -s tools/verify -p test_evidence_handoff.py -v`. Exact candidate gate blob `fc4779121b1c80221db3c5b6c704c7a43ee05190`, test `34130d4d561b78bf8cfee9146eb67c935f417526`; unchanged CI producer `9bd7bca895701f441960c82b4417c84be2e724c6`. Independent agent/host enforcement remains unverified.
