# Rustify — specialist accelerator candidate

Pinned main source: 019975e3d60c9d5bd7ce4ffb9fbed7bf7456581b. The initial four-crate subset has been extended with the preserved C# adapter, typed JS/TS R3 branch delta, native contracts, direct oracle evidence-chain tests, and a dependency-free shallow inventory module inside the existing engine. Shared core IR stays single-owner; no additional CLI, foreign runtime or vendor tree. The original provider and consumer pins remain authoritative until scoped migration is verified.

**Verified checkpoints:** 5a8d51c, self-hosted run 46045517471: Rust 1.99.1, 12 jobs, fmt, preserved lock, strict Clippy, 229 native tests, build and 12 Q7 Python tests PASS as recorded in the [closeout receipt](../../experiments/rustify-intake-menu.md#checkpoint-2--selective-closeout-and-integration). The subsequent main integration revision 64f26e8 also has a completed successful run 46046022882: common ADF regressions, Q7, fmt, lock, Clippy, tests and build succeeded. Its exact test count is not asserted here. These are scoped historical revision receipts, not whole-language parity, independently attested original execution, consumer admission, or a new run on this documentation revision. No new mandatory ADF runtime dependency.

```sh
cargo fmt --manifest-path packages/rustify/Cargo.toml --all -- --check
cargo clippy --manifest-path packages/rustify/Cargo.toml --locked --workspace --all-targets -- -D warnings
cargo test --manifest-path packages/rustify/Cargo.toml --locked --workspace
cargo build --manifest-path packages/rustify/Cargo.toml --locked --workspace
```

## Finite observation and gate

The local candidate reuses `rustify_oracle::read_cases`, `rustify_oracle::diff` and `rustify_gate::assess` as a direct library handoff. The actual [composition test](crates/rustify-gate/tests/adf_composition.rs) exercises matching, missing, extra, mismatching and duplicate case IDs, empty corpus, and unported/fallback gates. Direct `diff` requires validated unique case IDs. The upstream reader checks those IDs; bounded strict external JSONL/provenance validation and source execution remain separate obligations. A digest is not authentication. No new comparator, runner or generic ADF IR. The compiler IR and its emitters remain domain code.

Use the pinned original provider for existing CLI operations; the relocated CLI is not yet available. The library connection has been tested, not independently selected by an agent or integrated into a live parent mission. Existing ADF Rust, skill-parity and project gates still apply.

## Direct domain paths

- `rustify_engine::structured::{lower_typed_ts, emit_native}`: typed native JS/TS subset, with unsupported constructs blocked; R3 draft #14 reconciled against the main switch fix. [Native contracts](crates/rustify-engine/tests/adf_r3_native.rs).
- `rustify_csharp`: C6 source preservation and bounded C# native output/batch tests. No CLR or Unity parity certificate. [Contracts](crates/rustify-csharp/tests/adf_native_contract.rs).
- `rustify_oracle::execution`, `native_run`, `binary_seal`, `evidence_packet`, `numeric_batch`: explicit native observation and offline consistency checks via existing APIs, not another runner. [Evidence chain](crates/rustify-oracle/tests/adf_evidence_chain.rs) uses a trusted authored Rust executable and synthetic original expectation, never foreign source. Limits are not OS security isolation, and unsigned digests are not attestations.
- `rustify_engine::inventory::analyze` → `rustify_engine::plan`: source-only inventory of a trusted stable tree; extension and lexical risk hints, bounded reads and explicit unscanned sources. No semantic AST proof or dependency binding. Deep vendor analysis remains external and opt-in.

## Authorized artifact reconstruction

| Key | Value |
| --- | --- |
| Entry | Owner-authorized shipped artifact and selected behavior; complete source with an ordinary architecture question → direct source observation. |
| Provider | [REA 6.10.1](https://github.com/morluto/rea/tree/8bb01b514ac766c0c3ecc8f362bd38186eaec9c2), optional external CLI; exact tool help and applicable host capability. |
| Inputs | Artifact digest, authorized execution/isolation, scenario, finite acceptance cases, required evidence dimensions. |
| Output | Source-linked observations, bounded reconstruction contract, separate candidate, actual paired evidence, unresolved conditions. |
| Status | Usable for demonstrated Linux finite CLI terminal/exit comparison and the scoped x86-64 ELF static reconstruction and packaged application investigation below; other formats, full UI behavior and full application equivalence remain separate scopes. |

| Effect | Direct owner |
| --- | --- |
| Inspect | REA static inventory for a selected artifact (e.g. `inspect-elf-dependencies PATH --json`); retain Evidence ID, identity, coverage and limitations. |
| Observe | [REA process capture](https://github.com/morluto/rea/blob/8bb01b514ac766c0c3ecc8f362bd38186eaec9c2/docs/guides/runtime/process-capture.md) for authorized runtime evidence: `rea capture-process scenario.json --json`; preserve raw records, observed exit and cleanup. |
| Reconstruct | Derive the selected contract from evidence, separate inference and unknowns, use ordinary Rust project tools for the independent candidate. |
| Compare | Replay matching inputs through `rustify_oracle::execution::run_cases`, `rustify_oracle::diff`, and `rustify_gate::assess`; use `rea compare-process-captures original.json candidate.json --json` when its selected dimensions are required. |
| Return | Scope PASS to supported dimensions/cases; unobserved dimensions and required unresolved obligations stay UNKNOWN. Apply inherited Rust/project gates. |

Reproduce the group-runner proof via [Source intake lookup proof](../../.github/workflows/source-intake-proof.yml) (manual run on main; Podman/Docker). [Actual paired and native proof](../../experiments/rea-intake.md#group-runner-checkpoint-7). Provider and generic evidence/authority policies remain at their owners; no new mandatory dependency, comparator, preset, or claim of independent agent routing.

### Native ELF route

| Effect | Existing provider / owner |
| --- | --- |
| Inventory | `rea inspect-binary-layout PATH --json` (pinned pwntools environment) and `rea inspect-native-exports PATH --json`; identify file-backed sections and exact symbol/address coordinates. Runtime base stays unknown. |
| Select | Choose a named export or observed address. `rea function PATH SELECTOR --provider ghidra --detail complete --json`; follow selected callees by address. |
| Inspect | Ghidra 12.2 with compatible JDK 25: dossier includes pseudocode, instructions, references and callers/callees. Bind to artifact digest and common analysis profile/coordinate context; static call edges and recovered pseudocode are observations, not original source or runtime proof. |
| Reconstruct | Derive a bounded contract from selected observations; ordinary Rust tools construct the candidate. Unsupported expressions or missing evidence retain UNKNOWN. |
| Verify | Reuse the finite oracle/gate above with frozen inputs; retain discrepancies and unobserved dimensions. |

[Actual native proof](../../experiments/rea-intake.md#native-checkpoint-2): a stripped authored x86-64 ELF, exported entry plus unnamed helper, reconstructed arithmetic from two Ghidra dossiers and matched 256/256 canonical byte-domain inputs. Fixture-specific translator is a test only; arbitrary C conversion, complete function discovery, runtime call tracing, PE/Mach-O and GUI equivalence remain separate. See [pinned native investigation guide](https://github.com/morluto/rea/blob/8bb01b514ac766c0c3ecc8f362bd38186eaec9c2/docs/guides/native/native-investigation.md) for provider operations and limitations. Manual group-runner dispatch uses pinned isolated engines; no mandatory ADF dependency.

### Packaged application investigation (scoped proof)

Use the same authorized artifact entry and evidence return; the provider owns its graph and decompiler. These static observations can inform a reconstruction contract, but do not establish executable equivalence.

| Target | Direct provider route |
| --- | --- |
| Electron ASAR or extracted app | `rea analyze-javascript-application PATH --json`; identify selected files, window, preload, bridge and IPC pairs. Bind ASAR digest, graph identity and coverage; directory agreement does not prove runtime behavior. |
| Electron feature | `rea trace-application-feature REQUEST.json --json` with the application Evidence envelope and exact channel seed; retain parent Evidence ID and graph ID. Partial source selection, ambiguous handlers and missing/tampered evidence retain their distinct results. |
| Electron active main boundary | `rea capture-electron-scenario SCENARIO.json --json` on an authorized isolated app. Use observed window/action/channel/sender and zero relevant drops; retain `partial_attach`, missing renderer/preload and pre-capture coverage, and owned cleanup. |
| Static/runtime target reconciliation | `rea reconcile-javascript-runtime REQUEST.json --json` with matching complete static and active Evidence envelopes. Bind graph/root/target and parent IDs; target-only partial coverage is neither loaded-script proof nor UI parity. |
| Android APK | `rea inspect-android-package PATH --json`; `rea search-android-classes PATH QUERY --json`; `rea inspect-android-class PATH CLASS --json`. Bind APK digest and the released JADX provider identity. Manifest and component inventory do not establish signature authenticity. |
| Android selected method | `rea inspect-android-method PATH CLASS METHOD --json`; use the observed descriptor to identify the selected method. `rea trace-android-references PATH CLASS --method-name METHOD --json` yields static references; missing or ambiguous selection must be resolved before claiming a feature. Decompiled Java is not the original source. |

Scoped provider proof: candidate ef7947c, group-runner 46188739845, actual static ASAR/trace, isolated Electron 44.7.0 click and IPC, timeout and owned cleanup, four scope controls, deterministic partial target reconciliation, APK manifest/class/method/references and missing-method rejection (JADX 0.7.1). See [checkpoint 6](../../experiments/rea-intake.md#application-checkpoint-6--scoped-proof-and-admission). [Integrated closeout](../../experiments/rea-intake.md#phase-3-integrated-closeout) passed and merged in 4ada986. Full UI parity, renderer/preload coverage, Android runtime, JNI and arbitrary application reconstruction stay unresolved. No separate graph, runner or comparator; reuse existing Rustify reconstruction and paired gates when required behavioral evidence exists.

### Portable evidence and static version comparison (scoped proof)

| Effect | Direct provider route |
| --- | --- |
| Keep original | `rea analyze-javascript-application PATH --detail summary --evidence_output BUNDLE.json --json` returns a CLI delivery envelope with `summary` and `evidence_bundle`. Retain the complete bundle, its digest, and `summary.normalized_result.parent_evidence_id`; the view's ID is distinct. |
| Inspect retained facts | `rea inspect-analysis-view REQUEST.json --json` with source `{kind:"evidence-file",path:BUNDLE,evidence_id:PARENT}` or complete inline Evidence. Page exact module identities, then select a node ID. View exhaustion does not establish complete producer coverage. |
| Compare versions | `rea compare-application-versions REQUEST.json --json` with distinct complete left/right application Evidence, or exact retained references plus `--evidence-bundle BUNDLE.json`. Read pairing basis, both parent IDs and coverage. One-sided absence under incomplete opposite coverage stays unknown. |
| Compare selected export | `rea compare-javascript-export-shapes REQUEST.json --json` with the same evidence inputs and exact module paths/export names. Compare JSON Pointer changes with presence and availability; static output is not runtime semantics. |
| Refusal | Missing bundle-file view ID is invalid_request; missing retained workflow reference is evidence_integrity_mismatch with reason missing, exact ID and actual null in the demonstrated release. Tampered bundles rejected. Resolve exact source rather than substituting a record. |

[Actual phase 4A proof](../../experiments/rea-intake.md#4a-checkpoint-4--verified-portable-evidence-and-comparison), REA 6.10.1, run 46191335772. Source trees removed after capture; portable/inline comparison agreement, four stable module pages, two view refusals and one retained-reference refusal, six partial absence unknowns and three exact return-shape changes. Existing evidence and reconstruction owners retained; no new cache, graph comparator or mandatory preset. Only scoped authored static fixtures proven; actual application replay and MCP session lifecycle separate. [Integrated closeout](../../experiments/rea-intake.md#4a-integrated-closeout): 8/8 PASS, merged in 7e9e5c9.

### Offline web environment reconstruction (scoped runtime proof)

| Effect | Direct provider route |
| --- | --- |
| Capture | Owner-authorized, sanitized HAR with exact digest; `rea inspect-web-network-capture PATH har --json`. No live origin contact required for offline analysis. |
| Derive | `rea inspect-analysis-view REQUEST.json --json` with capture Evidence and environment-manifest, environment-state or environment-coverage view; retain parent identities, initial state and coverage. Serve only state-supported effects; withhold unsupported writes with reasons. |
| Export | `rea environment-build HAR DIRECTORY --name NAME --dry-run --json` plans without output; actual build or `rea environment-export MANIFEST --evidence CAPTURE DIRECTORY --name NAME --json` publishes to an empty owned destination. Preserve exact Evidence bytes and verify file digests. |
| Observe | `rea environment-serve MANIFEST --evidence CAPTURE --host 127.0.0.1 --port 0 --json` in an authorized isolated environment; verify actual MCP catalog, read/write/read-back, withheld-tool refusal, data/get and data/reset, listener shutdown and owned cleanup. |
| Return | Bind the capture, manifest and state IDs; distinguish proven synthetic state transitions from real upstream behavior. Reuse existing authority and evidence gates. |

[Actual runtime proof](../../experiments/rea-intake.md#4b-checkpoint-4--running-environment-proven), REA 6.10.1, run 46192404993: two state-backed reads, three supported write tools, one withheld write, seven matching exported files, actual MCP create/update/delete/reset and refusal, unchanged inputs and clean shutdown. Test-only MCP client 2.3.1 is isolated from the provider. No mandatory dependency, parallel simulator, real target calls, external AgentEnv deployment or arbitrary web parity. [Integrated closeout](../../experiments/rea-intake.md#4b-integrated-closeout): 7/7 PASS, merged in 3b60104.

### Rust embedded dependency metadata (scoped proof)

| Effect | Direct provider route |
| --- | --- |
| Observe | `rea inspect-rust-binary PATH --json` on an authorized artifact. Bind SHA-256, exact .dep-v0 byte range, package order, root and dependency edges; omitted features remain null, not empty. Missing section gives null and a limitation; malformed dependency index is refused. |
| Project | `rea inspect-rust-binary PATH --view SELECTION --evidence_output BUNDLE.json --json` returns summary and bundle receipt; retain exact parent ID. Use `rea inspect-analysis-view REQUEST.json --json` with the retained Evidence or inline record for package/edge filters, pagination, summary and CycloneDX. |
| Bound | Embedded records are file content, not authenticated build provenance or complete runtime dependencies. Compiler commit strings are inferred; CycloneDX aggregate remains unknown. No execution or reconstructed behavior follows from metadata. |

[Scoped actual proof](../../experiments/rea-intake.md#4c-checkpoint-2--metadata-and-portable-views-proven), REA 6.10.1, run 46229598856: authored metadata section in compiled ELF and synthetic WASM, three packages/three edges, two refusal/absence controls, direct/retained/inline agreement after owned input deletion, exact SBOM component references and unknown aggregate, unchanged bundle and owned cleanup. Cargo-auditable build integration, arbitrary formats, native matching, CLR and runtime behavior remain separate. [Integrated closeout](../../experiments/rea-intake.md#4c-metadata-integrated-closeout): B0–B5 PASS; merged in b29c7af.

### Native function matching (scoped proof)

| Effect | Direct provider route |
| --- | --- |
| Collect | In the authorized Ghidra MCP session, open each artifact and collect complete `list_procedures` Evidence. For selected bodies collect `procedure_info` and `read_bytes` for every observed inclusive range. Bind digest, provider/profile, inventory and exact byte evidence; preserve each bundle before reset. |
| Compare | `match_native_functions` with exact inventory references and optional same-context observations, or `rea match-native-functions REQUEST.json --source_bundle LEFT.json --source_bundle RIGHT.json --json` (request detail complete; summary needs output destination). Unique observed symbols establish name correspondence; unique complete bytes establish byte correspondence, not behavioral equivalence. |
| Bound | Wrong-side observations refused. One-sided rows are unpaired within inputs, not proof of source addition/deletion. Both inventory completeness fields remain unknown. Preserve selected byte provenance and source bundle digests. |

[Actual native matching proof](../../experiments/rea-intake.md#4c-parallel-checkpoint-2--native-matching-proven-clr-consumer-repair), REA 6.10.1 / Ghidra 12.2, run 46231224533: two real compiled ELF fixtures, 17 pairs, five unpaired per side, wrong-context refusal, portable CLI/MCP agreement and named cleanup. [M0–M5 PASS](../../experiments/rea-intake.md#4c-parallel-checkpoint-3--clr-portable-proof-and-native-admission); scoped owner integration verified. Broader native parity remains open. No new comparator.

[4D scoped proof](../../experiments/rea-intake.md#4d-checkpoint-3--actual-ambiguous-and-stripped-correspondence), run 46234130676: repeated identical bodies retain both occurrences per side in one unresolved group. Real CFG/call/string dossiers with stable observed callee identity can supply an unresolved structural candidate, never a definitive pair; absent dossiers and unstable generated callees do not supply that signature. An actually inventoried stripped function can pair by complete unique observed body bytes, not generated name. The three authored ELF artifacts and source bundles retain their digests. Reuse the same provider and evidence route; no complete inventory, behavioral parity or original-source recovery claim.

### Managed CLR artifact and member comparison (scoped proof)

| Effect | Direct provider route |
| --- | --- |
| Identify | `rea inspect-managed-artifact PATH --json`; bind artifact SHA-256, assembly and MVID. PE/CLI metadata is static observation; no assembly loading or execution. |
| Select | `rea inspect-managed-members PATH --type TYPE --json`; bind selected type, method tokens, CIL, declared constants and call edges to the source artifact and module. Tokens remain build-local. |
| Compare | `rea compare-managed-members LEFT RIGHT --type TYPE --json`; read match basis, both identities, member dimensions and coverage. An unchanged member across shifted tokens is not runtime equivalence. |
| Preserve | `rea inspect-managed-members PATH --type TYPE --detail summary --evidence_output BUNDLE.json --json`; use the exact parent in a managed-members view via `rea inspect-analysis-view REQUEST.json --json` with inline or evidence-file source. Source deletion does not invalidate authenticated historical evidence. |
| Refuse | In the demonstrated release a non-PE target returns target_unavailable; malformed PE with zero sections returns invalid_request with invalid-format path diagnostic. Preserve the exact error and do not infer absent members from a failed read. |

[Actual managed proof](../../experiments/rea-intake.md#4c-parallel-checkpoint-3--clr-portable-proof-and-native-admission), REA 6.10.1, run 46232059888: two compiled assemblies; two unchanged, two changed, one added, one removed, zero unknown in the selected comparison; stable member token shifted, field constant and call edge observed, portable/inline agreement and two refusal controls, unchanged digests and named cleanup. [Integrated closeout](../../experiments/rea-intake.md#4c-parallel-integrated-closeout): C0–C4 PASS; merged in 997bcab. CLR execution, native bridges, reconstruction imports, NativeAOT and full parity remain separate. No new parser or comparator.


### Additional static metadata investigation (Phase 5 candidate; proof pending)

Use the existing authorized artifact route and optional pinned REA provider. The following direct commands are candidates, not admitted behavior: `inspect-sqlite-database`, `inspect-python-pyc`, `inspect-maven-gradle-metadata`, `inspect-nuget-nupkg`, `inspect-erlang-beam`, `inspect-v8-code-cache`, `inspect-kernel-build-config`, `inspect-devicetree`, `inspect-elf-notes`, `inspect-go-binary`, `inspect-pe-imports`, `inspect-byte-entropy`. Select the exact authorized local input, bind its digest, retain the observed Evidence and typed refusal, and use existing reconstruction gates for any behavioral claim. Static metadata does not establish original source or executable equivalence. The [candidate receipt](../../experiments/rea-intake.md) freezes the narrow authored inputs and oracles; the [offline fixture](../../experiments/fixtures/rea-phase5-static-proof.mjs) has no observed PASS yet. Historical provider-only candidate; further expansion remains deferred under the accounting correction. Keep these routes unadmitted.

### Source-free native body correspondence (candidate)

Use `rustify_engine::native_correspondence::match_bodies` for finite unmatched per-side unique occurrence IDs, exact known architecture, ordered authoritative range lengths and complete observed bytes. Caller establishes artifact/side identity, range ordering and provenance. Rust standard library compares exact borrowed bytes and ordered ranges (rather than a digest-only match); unique complete groups pair, repeated cross-side groups remain unresolved, absent/partial/incompatible facts stay one-sided. One-sided does not prove source addition/removal. No REA, Node, Python runtime, hash crate or new package. Historical Python candidate and 3/3 source comparison remain recorded at 94e3d99; native replacement proof pending. This is body correspondence, not name/structural pairing or behavioral equivalence.

### Direct native ELF symbol observation (candidate)

`rustify_engine::native_elf::inspect` reads a caller-owned immutable byte slice of bounded ELF64 little-endian x86-64 relocatable/executable/shared files and a single ordinary symbol table. Exact STT_FUNC identity by symbol index, raw name bytes, declared size, original file offset and bytes where supported. Missing ordinary symbol table is explicit; never infer whole-binary function coverage. Zero-size, undefined, reserved-section or unsupported body storage is not a complete body; malformed ranges, unsupported extended indexes/layouts and resource limits refuse. No loading, relocation, execution, disassembler, dynamic-symbol or stripped-function discovery. Same-body pairing from these raw file bytes is a direct Rust library connection; scope by supplied symbol selection, not inferred global completeness. For Ghidra initialized memory, stripped discovery, CFG/calls or runtime evidence, retain existing observation paths pending verified replacement.

The existing native comparison fixture uses the original REA runner only for source-arm reference evidence. A separate Rust test binary receives either normalized observed bytes or, for the unstripped authored pair, only selected names and exact owned ELF files. Compare actual relation rows, preserve input digests, verify inherited Rust gates. No new production CLI or preset yet. Source: [pinned guide](https://github.com/morluto/rea/blob/8bb01b514ac766c0c3ecc8f362bd38186eaec9c2/docs/native-function-matching.md); native port and direct file-arm verification pending.

## Q7 feedback

The original static checker, rulepack and static tests are from main `019975e3d60c9d5bd7ce4ffb9fbed7bf7456581b`. The two promotion/test files are pinned to unmerged draft #34 at `d8d3d598093d442972f096b8bba77bdc7cd8f7a4`, explicitly a candidate. Its 12 tests cover good/bad discrimination, duplicate rules, immutable source/tool identity and manual-vs-generated origin; the promoted-case replay test only covers present case files, not a populated production rulepack. Keep domain-specific Q7 policy with its owner. The imported lexical checker can miss language syntax; regex cost, source input bounds and atomic policy+fixture update are not yet hardened. The relocated rulepack and feedback proposal use the [shared bounded JSON reader](../../tools/verify/EVIDENCE_JSON.md). Never run arbitrary proposals or auto-promote/sync rulepacks; a static pass is not compilation, provenance attestation or behavioral parity. Generalize only the concrete fixture/origin contract through existing Eureka and verifier-sensitivity.

No original TS/JS/CLR, vendor installer, automatic redistribution or consumer migration was executed. [Closed intake receipt](../../experiments/rustify-intake-menu.md).

The relocated Q7 scanner and feedback reproduction use the [shared Rust source view](../../tools/verify/rust_source_view.py), masking both comments and literals while retaining line/character offsets. Nested comments and raw strings are recognized; known unterminated lexical regions fail closed. Promotion and scanning use the same multiline regex flags. Existing rulepack digests, CLI and report schema remain unchanged; arbitrary custom regexes that depended on collapsed whitespace may behave differently. No external consumer parity is implied.
