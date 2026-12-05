# Rust Change Evidence (木) — preset.rust-change-evidence

**Trigger:** resolve verification obligations for a Rust-affecting change at an exact revision, especially an existing approved CI lane. **Inputs:** approved base and target, phase, applicable policy and scope, actual verification observations. **Return:** scoped obligation verdicts, outstanding gates, evidence pointers. Not a build runner, merge authority, or global Rust policy.

| Condition / role | Connection |
| --- | --- |
| Change set not established (水) | Use [observe.git-delta](../tools/verify/GIT_DELTA.md), integrated in the local mode of the next node via a typed `ChangeObservation` handoff; no LLM copying or second observation required. The Git and approved file-snapshot modes share this connection; their evidence boundaries remain distinct. For remote mode supply an independently established complete change set. |
| Obligations need resolving (金/土) | [verify.rust-obligations](../tools/verify/RUST_GATE.md) derives required gates from actual change and phase plus additive owner/mission requirements. |
| Evidence missing (水/土) | Recover the execution route using [provider selection](../VERIFICATION.md#verification-provider-selection-and-recovery), then use the owner's actual Cargo checks or approved CI, only as required. For the pinned Tzaim native lane, feed its independently approved CI contract and trusted observation bundle directly to the existing gate adapter. The adapter validates mission inputs before local observation and binds only assessed lane evidence and additive obligations without mutating the input record. No self-report substitution or duplicate native pipeline. |
| Closure (土) | The existing gate CLI accepts `--mission` to compose its actual scoped owner verdict into parent closure. Other required conditions and unresolved negatives remain independent. Without that argument PASS closes Rust-owner obligations only. |

Invoke from ADF root, with a populated record as specified by the node:

```sh
python3 tools/verify/rust_gate.py record.json --repo "$repo" --base "$base" --mission parent.json
# Approved Tzaim remote lane only; can also combine with local mode:
python3 tools/verify/rust_gate.py record.json --ci-contract packages/tzaim/verify/native-ci.json --ci-bundle observation.json
```

For a real remote rustfmt failure with an approved runner that emits exact Base64 source exports, reuse `format_exports(log, prefix, allowed_paths)` in the existing [CI observation adapter](../tools/verify/github_job.py). Supply trusted job/step/revision identity and explicitly approved relative Rust file paths. The function reconstructs bounded exact UTF-8 text, rejects malformed/duplicate/out-of-scope exports and writes nothing. Review the diff and commit under the existing expected-head lease, then run actual fmt and remaining gates at the repaired revision. An export is not a PASS; no automatic rewrite or new runner. Connector-only hosts must still transfer the actual log to the adapter.

On a connector-only host, inspect actual project workflows, current labels/group restrictions, recent successful runs and triggers before reporting Cargo unavailable. The existing native Rust delivery and Rust Dev Loop own the command/cache policy: prefer the authorized warm local/self-hosted lane, preserve compatible target/registry/toolchain caches and reuse affected scope. The owner's 12-job preference is a known capacity on the intended machine, not a universal minimum or permission to saturate a busy host. Respect the observed/authorized CPU headroom, memory, linker and disk constraints; do not force one job or clean caches by default. Do not start quota-consuming hosted Actions without applicable approval, including automatic triggers. Keep mandatory gates intact.

## Rust Frontend Chain (direct execution connection, candidate)

For repeated native frontend preview on an approved trusted checkout, use [rust_frontend.py](../tools/verify/rust_frontend.py) rather than rewriting the four Cargo stages in each consumer. This is the existing Rust Change Evidence execution connection, not a separate policy, router, global activation or CI authentication contract. Known approved lane → direct. User-approved group runner, stable target/registry, exact pinned toolchain and lock, same feature graph, capped observed CPU capacity, incremental dev profile. Local editing hosts with Cargo should run cargo fmt before committing; connector-only hosts consume the exact runner fmt diagnostic and batch repairs under the expected-head lease. No auto-commit or falsely passing unformatted revision.

```sh
python3 tools/verify/rust_frontend.py --repo "$PWD" \\
  --base APPROVED_BASE --revision EXACT_HEAD \\
  --manifest packages/tzaim/rust/Cargo.toml --toolchain 1.99.1 \\
  --package tzaim-ui --feature gallery --example tactile \\
  --test-filter materials::skeuomorphic
```

Supply explicit owner-approved scope, trusted source and affected library test filter. The script invokes actual fmt, strict Clippy (including test targets), affected tests (nonzero coverage), and linked preview, preserving the configured target directory. After fmt passes, collect independent Clippy/test diagnostics in one run; build only after both pass. It invokes the existing Rust Gate with the exact local Git-observed revision and actual step outcomes, including an additive preview build obligation. Return executable path/hash only on scoped PASS. No proof of desktop/UI acceptance, complete application delivery, Windows or the separately approved Tzaim full native CI lane. Do not reuse this narrower record to bypass any required CI. For GUI-only changes, retain existing headless/API and applicable UI checks separately; never auto-launch on the owner's desktop. For another repository, bind an approved immutable ADF checkout/script and the project's actual policy, not an unverified remote curl or copied wrapper. Missing cross-repository access remains UNKNOWN. The Tzaim tactile lane has a scoped PASS; the media application consumer has also used the pinned chain for its initial linked preview. Subsequent UI changes require their own evidence; broader adoption and comparative acceleration remain pending.

### Native consumer UI — inherited design evidence, not a Cargo result

For a frontend change, resolve the actual consumer's required UI roles before editing. Use the existing [Tzaim contract](../packages/tzaim/design/CONTRACT.md) (especially T05/T05a/T06/T12/T16/T17/T18 where applicable), [component map](../packages/tzaim/design/COMPONENTS.md), and [native owner route](../packages/tzaim/rust/README.md). Bind each changed role to the shared component and consumer callsite; for a desktop host app-style native shell use the actual pinned desktop host app reference and shared tzaim-window geometry/caption/final framebuffer coverage owner. Product CRT/material choices do not waive inherited geometry, sharp ink, input or fixed-role requirements. Missing owner/compatibility remains unresolved; do not substitute an ad hoc implementation merely because Cargo can compile it.

Run the existing Tzaim Rust consumer role gate on the real app source, inspect findings, resolve actual generic bypasses, and use its exact-site owner manifest only for reviewed legitimate product-specific sites. No blanket exclusions, no silent baseline blessing, no hard-rule exemption. Use the same pin's gate/rules:

```sh
python3 packages/tzaim/rust/tools/ui_role_gate.py --root "$CONSUMER" --targets app/src --suggest
# After applicable repairs and exact-site review (adjust source targets for the real app):
python3 packages/tzaim/rust/tools/ui_role_gate.py --root "$CONSUMER" --targets app/src --zero-debt --owners "$REVIEWED_OWNERS"
```

Use the project's established ratchet where approved instead of inventing a zero-debt policy. Keep source audit, linked binary and actual native render/input observations as separate outcomes; additive UI gates remain open until their own evidence. Do not claim antialiasing, crisp text, capsule geometry or compositor acceptance from Cargo PASS or the presence of a shared dependency. The media application field trial exposed a missing consumer binding: the initial build chain ran Rust checks but omitted native shell ownership and T17 source/pixel checks; owner feedback triggered the consumer repair. This is a correction to the existing composition, not a new scheduler. Static and desktop acceptance of that repair are still pending at this record.

Inspect test targets and actual executed cases against the changed behavior; a workspace-wide test PASS with zero tests in the changed library is insufficient for that library's behavioral claim. Return the gap as an additive mission obligation through the existing gate; use focused owner tests and, where needed, the existing verification-provider-proof and verifier-sensitivity branches. Do not reinterpret an unrelated successful test or a test count as coverage.

A dirty checkout, stale/mismatched evidence or an incomplete lane cannot establish closure. Floor review, visual/runtime checks and other project gates are additional only when applicable, never substitutes. This is a candidate procedural preset, not an installed CI collector.

**Proof / reproduction:** [CI distillation](../experiments/002-ci-evidence-distillation.md); [preset restoration](../experiments/012-preset-restoration.md). Existing test_github_job.py and test_rust_gate.py exercise the gate and selected adapter. Historical Tzaim projections are not a fresh native run.
