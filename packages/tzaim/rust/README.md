# Tzaim Rust adapter — source-preserved candidate

Three existing crates, not rewritten components: `tzaim-ui`, `tzaim-window` and optional std-only `tzaim-platform`. Use their typed Rust APIs directly. Design meaning belongs to [portable contracts](../design/CONTRACT.md), actual implementation constants and behavior to this source snapshot. The JSON token snapshot is derived design data; it does not override Rust or generate code. Other language implementations are deferred until a real consumer needs them; the portable UI contract and mandatory batch still apply immediately to every UI change. See [portable fixed-affordance batch](../README.md#mandatory-portable-fixed-affordance-batch). No Rust-only exemption or local fallback.

## Local use

From an app Cargo.toml, use path dependencies pointing to this directory and `crates/tzaim-window` respectively. The paths are relative to that app. Preserve existing package names and feature selection; do not automatically change deployed apps or their immutable Git pins. Examples:

```toml
# Example when the application is at the ADF repository root:
tzaim-ui = { path = "packages/tzaim/rust" }
tzaim-window = { path = "packages/tzaim/rust/crates/tzaim-window" }
```

Known component: go directly to its source/API under `src/components/`, `src/materials/`, `src/motion.rs`, or window crate. For unfamiliar roles only, use [component map](../design/COMPONENTS.md). No wrapper generator or mandatory full feature map. The two existing small optional Cargo examples are retained as verification fixtures, not an reference gallery application or production dependency.


### Native large collections and dock workspaces (GPUI intake candidate)

Use the existing `tzaim.rust-components` owner; no GPUI dependency or alternate skin.

| Requirement | API / state owner |
| --- | --- |
| Large collection with measured variable row extents | `scroll::VariableExtents` cached by the caller + `scroll::show_variable_rows` with a native ScrollArea and stable row IdSalt. Each extent includes its owned gap. Keep selection, focus navigation, offset policy and invalidation with the host. Fixed rows use egui's existing show_rows. |
| Flush multi-panel resize | `layout::resize_partition` takes actual measured slots, limits, visibility and fixed flags. Total extent is conserved; only the nearest eligible donors yield space. |
| Dynamic workspace topology | `layout::dock::DockTree` / DockNode / Slot with persistent host IDs, normalized same-axis splits, atomic move/insert/remove, active identity and measured resize. Validate restored data with from_root. |
| Native workspace projection | `layout::workspace::show_workspace` composes existing TabList, gestures and structural layout. Provide options (stable workspace Id, size, functional divider, minimum group size), panel title and content closures. Handle WorkspaceFrame.drop by applying its typed intent with fresh caller IDs for a split; no document lifetime or persistence codec is imposed. If layout cannot fit the declared minimum, use the host's alternate presentation. |

These are staged APIs, not whole GPUI parity or release admission. Native headless tests exercise actual egui viewport culling (10,000 variable rows), stable row/panel identity, workspace geometry, tab drag and splitter input. See the [current intake receipt](../design/INTAKE.md#gpui-kit--gpui--native-rust-tzaim). Actual desktop visual/OS accessibility, table/tree integration, external consumers, horizontal variable virtualization, deferred scroll strategies and persistence encoding remain separate obligations.

Additional scoped GPUI residual candidates: `scroll::show_variable_columns` and `VariableExtents::offset_for_item` share the vertical culling implementation; `gestures::drag_scroll_frame` returns a clamped offset for the caller's native scroll area; `motion::ScalarTrack` samples validated scalar keys; `components::selection::rating` uses existing quiet icon targets with caller-owned icons; `components::forms::CodeInput` and `code_input` provide bounded numeric editing using one native text buffer. These are existing-owner additions, not new framework dependencies. Rating hover preview, segmented code visuals, complete timing, mapped slider and drag auto-scroll adoption at existing consumer call sites remain residual. See the intake receipt for exact CI and scope.

## Verification ownership and applicability

Use the existing typed components and semantic tokens as the construction path, not raw widgets plus a growing list of prohibitions. For example, use the shared selection capsule, quiet action resolver, layout presets and native chrome API to inherit their implemented invariants. A component's internal tests protect those invariants; the host still owns integration and input/visual acceptance.

Choose evidence by the changed responsibility and actual implementation, not the programming language alone:

| Changed responsibility | Existing proof path |
| --- | --- |
| Shared geometry or layout | Portable geometry predicates for measured observations; exact adapter profile for variant-specific values |
| Consumer Rust/egui call sites | `tools/ui_role_gate.py` with explicit UI targets, owner manifest, and ratchet or zero-debt policy; migration findings are static findings, review findings need judgment |
| Shared Rust component | Existing component unit tests, fmt/Clippy and affected native build; do not scan its implementation as if it were a consumer bypass |
| egui/Glow root silhouette | `crates/tzaim-window/src/glow/corner.rs` tests and canonical shader; final framebuffer alpha, fractional DPI and maximized/fullscreen behavior require actual renderer/OS evidence |
| Other renderer or OS | Its own implementation and relevant evidence, not Glow-specific assumptions |
| Aesthetic acceptance | Actual rendered output and interaction review under relevant states |

Known components inherit their existing verification path; select affected checks when composing the mission. No additional kernel stage, automatic router, per-rule node, language-wide scanner or new runtime dependency. If a recurring avoidable violation has a proven structural fix, implement it in the owning API/component and test it before retiring an overlapping heuristic; preserve host-specific exceptions and compatibility baselines until parity is established. The initial intake preserved the existing Python gate and rule IDs; later source collection reconciled the rule inventory. The Python gate remains the compatibility path pending scoped native parity. Its inventory-only exit 0 is not a conformance verdict. A successful ratchet proves only no additional counted static bypasses, not rendered behavior.

## Provenance and evidence

Private, owner-authorized migration from Tzaim d6dd9d9. The complete 35-file build/input/test/audit set and seven relevant provenance/contract documents were compared by Git blob SHA; all 42 matched exactly. Original source histories remain in the original repository. No distribution license selected; do not publish. Preserve upstream attribution and verify rights before any external redistribution.

Exact upstream CI passed fmt, strict Clippy, 46 Rust library tests, 10 Python static audit tests, native gallery and window builds, window no-default-features check. This is inherited evidence for identical source bytes, not a fresh ADF build. At that initial checkpoint, ADF runner availability could not be established and the execution container had no Cargo/Rust compiler. Relocation/native verification, consumer adoption, Windows and actual desktop acceptance remain pending. Keep the upstream repository active until the verified cutover; no parallel active development of these copied files.

## Wave 2 refresh

The candidate now preserves the exact upstream 4e0b315 snapshot. All 65 preserved original blobs (55 source/build/test inputs and 10 reference documents) match. Native CI passed fmt, strict Clippy, 88 Rust tests, 13 Python tests, native example builds and window no-default-features check. The earlier wave-1 numbers above are historical. Existing APIs now share the canonical progress capsule renderer; desktop appearance remains unverified. New independent components include flip clock, progress action/rail, ring chart, disc visuals, navigation, overlay, dense list, value slider, viewport, bus diagram, caption, resize probe/work and folder opener. Runtime evidence validator is a scoped measurement contract, not proof of actual capture provenance. ADF relocation build and consumer cutover still pending.

## Reproduce the upstream gates in the relocated workspace

```sh
cd packages/tzaim/rust
cargo +1.99.1 fmt --all -- --check
python3 -m unittest discover -s tools/tests -p 'test_ui_*.py' -v
cargo +1.99.1 clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo +1.99.1 test --locked --workspace --all-features --lib
cargo +1.99.1 build --locked -p tzaim-ui --features gallery --example gallery
cargo +1.99.1 check --locked -p tzaim-window --no-default-features
cargo +1.99.1 build --locked -p tzaim-window --features glow --example window
```

Use the owner's trusted existing self-hosted runner with 12 jobs and persistent caches when available. The listed Tzaim gates still require execution on the relocated workspace; ADF's Rustify workflow is not evidence for them. The Python static source gate retains its existing baseline mode. The relocated gate directly imports ADF's [counted-regression](../../../tools/verify/COUNTED_REGRESSION.md) and bounded JSON reader. Its migration-only debt fields and separate hard-violation status remain distinct; downstream parity remains pending. Use the existing full gate when scanning sources, and [geometry check](../README.md) only for supplied measured geometry. No second active rulepack or claim of automatic visual proof.

Not included: reference gallery application and its editor/core, unreconciled branch portions, external assets, binaries, original repository CI/agent instructions. Recovered shared components and optional native lint are described below; do not restart their original extraction.

## Candidate verifier correction

At this historical verifier correction, the existing runtime measurement verifier and its tests changed in place; no Rust files changed in that slice. See [distillation 046](../../../experiments/048-tzaim-runtime-evidence-boundary.md); six isolated Python methods passed, not native acceptance or a relocated Rust build.

The midpoint hold/release observation check now retains every comparable sample instead of overwriting prior contradictory measurements. A capture must describe one comparable slider series at the nominal midpoint, with settled samples for the three states; mixed widgets/layouts and transitional frames are not established by this contract. See [distillation 047](../../../experiments/049-tzaim-slider-evidence-coverage.md) (9/9 isolated methods after both corrections).

## Owner-directed main source collection

The native workspace and all staged corrections may be collected on ADF main before a new native build, by explicit owner direction. This is not promotion as a verified/released dependency. The 26 recovered component files and native lint were initially preserved without registration; subsequent module linkage is recorded below. Compatibility and native verification remain pending. See [source receipt](../../../experiments/053-tzaim-branch-component-recovery.md). No consumer pins or original authority changed.

### Recovered optional modules

All 26 branch-only component files now have module declarations (Markdown/rich composition behind `markdown`). `native-lint` exposes the optional lexical catalogue/source audit CLI; the original Python gate remains the established compatibility path. Source collected on main as directed, not compiled. See [native lint receipt](../../../experiments/057-tzaim-native-lint-linkage.md).

The relocated Python scanner uses the [shared Rust source view](../../../tools/verify/rust_source_view.py), preserving literal content and character/line offsets while masking comments. Rule semantics and fingerprint ownership remain local. This is not a parser or native acceptance test.
