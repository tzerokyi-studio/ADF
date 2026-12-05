# REA — Skill Taster intake candidate

| Key | Value |
| --- | --- |
| Source | [morluto/rea @ 21cfc809bc9465b4c39d0f14874bdbbd58159f44](https://github.com/morluto/rea/tree/21cfc809bc9465b4c39d0f14874bdbbd58159f44) |
| Entry | [reverse-engineer-anything / SKILL.md v63](https://github.com/morluto/rea/blob/21cfc809bc9465b4c39d0f14874bdbbd58159f44/.agents/skills/reverse-engineer-anything/SKILL.md) |
| License | [MIT, 2026 morluto](https://github.com/morluto/rea/blob/21cfc809bc9465b4c39d0f14874bdbbd58159f44/LICENSE); dependency licenses require separate review |
| ADF baseline | 5033f324b67631fe878c014fb787fe3865041fd9 |
| Intent | Investigate authorized shipped artifacts and reconstruct selected behavior, especially owner-built applications |
| State | PARTIAL; root skill reviewed and group-runner preflight PASS; original-provider proof pending |
| Boundary | Owner-authorized targets and effects; existing tools and evidence interfaces; runtime launch, attach, disclosure and changes require applicable authority |

## Source preflight and scope

Manual observation of the pinned [source disposition](source-intake.json) before source identification found no REA entry; 20 existing sources at baseline. Canonical upstream identity and commit were resolved through GitHub; the root skill and license were read. Local Git access failed at DNS resolution; the trusted-checkout `source_intake.py` invocation remains UNKNOWN. This registration queues intake; coverage stays empty until the required review route is resolved. No source code, tool implementation, or skill text imported.

Resume with the existing [Skill Taster](../presets/skill-taster.md) preflight and explicit slice:

```sh
python3 tools/analyze/source_intake.py https://github.com/morluto/rea --slice .agents/skills/reverse-engineer-anything/SKILL.md --revision 21cfc809bc9465b4c39d0f14874bdbbd58159f44
```

## Frozen initial effects and candidate ownership

Baseline: upstream SKILL.md sections “Connect only when needed”, “Route the target first”, “Work summary-first”, “Plan broader investigations”, “Finish the task”. This is an initial bounded menu, not a complete upstream capability inventory.

| ID | Source-linked effect / acceptance | Proposed existing owner or residual |
| --- | --- | --- |
| R1 | Select source-only versus shipped-artifact investigation from actual requested evidence; complete source with ordinary architecture question uses repository tools. | ADF [mission](../MISSION.md) and [composition](../COMPOSITION.md); REA-specific routing residual |
| R2 | Identify immutable target and supported artifact/provider; distinguish availability from target support. Inventory a selected owned artifact and return exact identities, bounded findings and unsupported fields. | [Rustify inventory](../packages/rustify/README.md#direct-domain-paths) covers source trees; compiled/package inspection remains a candidate external effect |
| R3 | Trace a selected feature through relevant code, resources and state transitions; bind each conclusion to evidence and mark inference/unknown separately. | [Verification](../VERIFICATION.md), [subject observation](../atoms/subject-observation.md); binary/packaged feature trace is residual |
| R4 | Preserve source identity, scope and gaps through summary, focused views and retained/exported evidence. Reuse compatible observations without repeating producers. | Existing [evidence identity](../VERIFICATION.md#4-evidence-identity-and-reuse), REA retained-reference interface remains residual |
| R5 | Observe authorized runtime only for questions requiring execution evidence; preserve target identity, effects, errors and cleanup. | [Browser runtime proof](../presets/browser-runtime-proof.md), [mission authority](../MISSION.md); native observation provider residual |
| R6 | Turn verified findings into a bounded reconstruction spec; implement through ordinary project tools; compare the original and rebuilt behavior on the same inputs. | [Rustify finite oracle](../packages/rustify/README.md#finite-observation-and-gate), [Tzaim](../packages/tzaim/README.md); direct REA-to-oracle compatibility UNKNOWN |
| R7 | Resolve missing engine/host capability narrowly; preserve actual result and pending evidence, checkpoint/close only owned sessions. | [Integration](../INTEGRATION.md), [Feedback](../FEEDBACK.md); provider-specific lifecycle interface residual |

## First proof slice (proposed)

| Step | Required observation |
| --- | --- |
| Fixture | Authored small Rust CLI with deterministic features, built release artifact, withheld source for investigation; retain source as independent reference |
| Positive | Artifact identity + focused evidence supports selected feature contract |
| Negative | Source-only question selects direct source tools; missing engine returns scoped UNKNOWN; static evidence alone leaves runtime claims unresolved |
| Rebuild | Ordinary project implementation against the extracted contract; record comparable original/rebuilt CLI observations using the existing Rustify oracle |
| Boundary | Include mismatched behavior, missing cases and unsupported evidence; keep unknowns and cleanup explicit |
| Admission | Compare direct upstream and composed route on frozen criteria; provider pin, tool schemas, dependencies, actual run and evidence before capability admission |

Future separately scoped slices: Electron/ASAR, native provider engines, browser behavior, Android/managed artifacts, environment export and other formats. Read only relevant pinned guides/implementation and fixtures; inspect installation as data. Existing ADF authority governs every effect.

## Result and resume

| Condition | Verdict |
| --- | --- |
| Source identity and root entry/license retrieved | PASS (manual source observation) |
| Prior source record absent at baseline | PASS (manual index inspection) |
| Trusted-checkout preflight CLI executed | PASS on group runner, see roadmap proof |
| Complete source review / exact-slice coverage | Root skill reviewed; other references and implementation slices pending |
| Original invocation, composed invocation and paired parity | UNKNOWN |
| Admission or new reusable preset | Scoped direct provider composition; broad preset and skill parity pending |

The initial composition is a proposal. Existing owners are unchanged; no new node, preset, mandatory dependency, install, execution, or claimed reconstruction parity. Record actual source review and reproduction in this receipt before adding covered/distilled slices. Resume the first proof slice after preflight; preserve original owner and interfaces.

## Roadmap — scoped first reconstruction (2026-11-29 KST)

Progress counts verified exit conditions, not tool or whole-repository coverage. The pinned initial baseline has eight conditions; broader formats remain separate follow-up slices.

| Phase | Exit condition | Current |
| --- | --- | --- |
| P0 | Pinned upstream source, root skill and license observed; intake registered | PASS (manual) |
| P1 | Group runner executes exact source preflight and intake regression | PASS (run 46178084594) |
| P2 | Source-linked core workflow and owner mapping reviewed, including evidence and reconstruction closure | PASS (manual initial scope; implementation parity pending) |
| P3 | Actual REA provider invocation on owned artifact, with evidence identity and invalid-target control | PASS (run 46179919053; released provider) |
| P4 | Actual original and separately authored candidate run through existing Rustify oracle; mismatch/missing controls reject | PASS (run 46178084594) |
| P5 | Derive a candidate from observed REA evidence; distinguish static, runtime and unsupported claims | PASS (bounded affine CLI, run 46180092286) |
| P6 | Reconcile original/candidate evidence and required closure obligations, including negative and missing evidence | PASS (finite Rustify gate, run 46180092286) |
| P7 | Reusable composition admitted only after scoped direct/composed proof and affected gates | PASS (released Linux finite CLI route; runs 46180348256 and 46180348223) |

Roadmap: 8/8 PASS (100% of the first bounded fixture); 0/7 whole initial-effect preservation claims verified. Upstream source disposition stays PARTIAL. Root skill review and [evidence guide](https://github.com/morluto/rea/blob/21cfc809bc9465b4c39d0f14874bdbbd58159f44/.agents/skills/reverse-engineer-anything/references/evidence-workflows.md) plus [obligation ledger](https://github.com/morluto/rea/blob/21cfc809bc9465b4c39d0f14874bdbbd58159f44/docs/reference/reconstruction-obligation-ledgers.md) and [readiness scope](https://github.com/morluto/rea/blob/21cfc809bc9465b4c39d0f14874bdbbd58159f44/docs/development/reconstruction-readiness.md) were read. REA's readiness synthetic evaluator and static journeys are separate; neither proves reconstructed runtime equivalence. The obligation ledger adds exact implementation/obligation revision and original authority binding; existing mission closure and evidence identity own the generic predicate, and REA-specific bindings remain at its provider. Keep this a candidate until actual composition proves the residual.

Group-runner observation at the intake commit: run 46177334656 ran 180 analysis tests successfully. The unrelated transform suite stopped on missing `docx` (37 tests, one error), before Rust checks. Preserve the inherited gate and report this failure; use the existing narrow source-intake workflow for the REA trial.

Provider test lane: use the released `rea-agents@6.10.1` ([release source](https://github.com/morluto/rea/tree/8bb01b514ac766c0c3ecc8f362bd38186eaec9c2)) on an ephemeral GitHub-hosted runner, separate from the organization runner and without credentials or production artifacts. The release source differs from the pinned skill HEAD; results are release-scoped. No installation or execution of upstream npm code on the persistent group runner. Group runner owns source preflight and authored Rust fixture comparison. The hosted provider smoke tests only a tiny JavaScript artifact and invalid path, not native decompilation or independent reconstruction.

### Group runner checkpoint 1

Run 46178084594, tested revision 65069a1:

- Lookup job: 11 intake tests PASS; exact REA preflight returned DELTA at the previous empty-coverage snapshot. Root skill source review now recorded; this does not establish its implementation or preservation.
- Fixture job: fmt PASS, targeted Rust test PASS (3/3 actual executable case matches; missing case and deliberately changed observation rejected). Original SHA-256 `f409ca1eac0de0199077cf02e9a6714bedba62418075da5ccfb55dd4ef8e1fb9`; candidate SHA-256 `0a471a24ca40714e243c667426a59cb8dd4ab9375c4c33bbf98bb6f424353312`. Both authored; the candidate did not come from REA evidence.
- Hosted provider job: failed before assignment or any steps; reason unobserved. P3 stays UNKNOWN. Replace that lane with the group runner's disposable container, with no host mounts or credentials and network disabled during analysis. Package acquisition is confined to image build; exact release version and image identity logged. If no available container engine, report explicit blocker instead of installing on the persistent host.

### Group runner checkpoint 2

Run 46178215982, revision b5f6b85: root skill lookup returned SKIP after source review, 11 regression tests and fixture comparison PASS again. Provider job 141081641268 reported no usable Docker/Podman engine. Next recovery is an already installed REA CLI or temporary npm acquisition plus an existing bubblewrap isolation route, with explicit capability reporting; no persistent host package installation. P3 remains UNKNOWN until actual provider invocation. Roadmap 4/8 PASS (50%).

### Group runner checkpoint 3

Run 46179244995: Podman, exact Node runtime, REA 6.10.1 package installation, image build and CLI launch succeeded. The JavaScript analysis returned a nonzero exit; the previous harness omitted stdout, so the typed failure was not observed. Lookup and Rust fixture passed. Recovery keeps the isolated container and makes temporary home/cache paths writable, raises its bounded memory ceiling to 2 GiB, and records structured command failures and per-command evidence IDs. Remove unsuccessful non-container fallback paths from this trial; P3 still UNKNOWN. Previous bubblewrap run failed on npm duplicate config, not on namespace setup. No host install is needed.

### Group runner checkpoint 4

Run 46179853878 captured the typed REA failure `capability_unavailable / unsupported_provider`: Linux process ownership inspection requires procps-compatible `ps` (ENOENT); REA retained partial evidence, with zero parsed JS files. Install procps in the disposable image only. Strengthen JS success to require one parsed file and zero parse failures. P3 remains open pending the new run.

### Group runner checkpoint 5

Run 46179919053, revision 3d066e6: all three jobs PASS. Released REA 6.10.1 parsed the JS fixture (one parsed file, zero parse failures), inspected the Rust ELF dependency inventory, rejected an invalid path. JS Evidence `ev_829048c7a0e1f4e9f9ca7dce31ca3151a4d08124e76c3afc5e7af1bea938972d`; ELF Evidence `ev_4f10586a26f950689047e1652fbf076374d8bf995d8bb3cf287c641c9b181580`; ELF SHA-256 `42ee53d06781f0da49d464b7fa077b14721a298becb151e5a88e3251261cd0a8`; npm lock SHA-256 `2bd234b270bec3198d8c0762f3cd90b66ceeba4bb7942bf466d8984692f54223`. P3 PASS, not decompilation or runtime behavior proof.

Next bounded P5/P6 trial: original authored static Rust executable; REA container receives only executable bytes. Two actual process captures (inputs 2, 5) must be observed controlled-replay, match the binary digest and complete the selected terminal/exit/cleanup scope. Existing Rustify library generates a candidate from the captured affine offset, runs both binaries on those two cases plus three holdouts (8, -3, invalid) and rejects missing/mismatching/unknown/fallback conditions. The affine family and invalid-input policy are predeclared fixture constraints; this is not independent discovery of arbitrary behavior or full REA reconstruction parity. Preserve the raw capture records in CI output, no additional comparator or registry. P5/P6 remain UNKNOWN until successful execution.

### Group runner checkpoint 6

Run 46180092286, revision a1c59f5: REA native controlled-replay capture evidence observed 2→25 and 5→28. Exact source binary SHA-256 `aca5c5a2c7310d728022fa131411310cfdf9b73b713b5f25427913650292a64d`; capture IDs `ev_5f1a3b68c4ec6e9f275ad4018bda6c89b61f2359dd53b102f70f45efbfe487c0`, `ev_01eb63f8e93c111439ff545052fa7dcb2d19581aa64112a6b5a0cc8cd52e8544`. Rustify inferred offset 23, built a distinct executable `5390270fb95bfde866cfecadf6ff1fc6a643cfc5ff27ce8c5ae4b44eabbfd6f3`, verified all 5 actual inputs (3 held out) and rejected missing, changed, unresolved and fallback controls. P5/P6 pass only for the bounded affine, stdout/stderr/exit fixture; parser family and invalid-input behavior are supplied, not reverse-engineered. No arbitrary binary decompilation, full-skill preservation, or general admission.

P7 candidate criteria: actual direct REA compare-process-captures of authority vs candidate on held-out input (terminal and exit unchanged), divergent input negative, tampered evidence rejected, composed Rustify comparison agrees at those selected dimensions. Other process dimensions remain separate and may be UNKNOWN/changed. Require affected Rust fmt, strict Clippy, tests and build before scoped admission; enable existing Rustify CI on the intake branch and supply its pre-existing docx test dependency in a temporary virtual environment rather than dropping that test.

### Group runner checkpoint 7

Tested ADF revision 6b04020, source intake run 46180348256, native gate 46180348223. All jobs passed. The actual paired job 141088265373 rebuilt the candidate from two captures, matched 5/5 cases (3 holdouts), and obtained direct REA comparison terminal and exit `unchanged` on held-out input 8. Divergent input changed terminal; altered Evidence ID rejected. Direct same `ev_2e634ad5c2551903125f87aa77d95e0daed7d97b7f5c7e2a754474e944170eb6`, negative `ev_8cf948802e2362c22509fac21bcb3d67f4e55066b37207b7201611e1a5cd47f7`. Overall direct status remains `unknown` (filesystem/process scope). Raw captures and comparisons retained in job logs. Authority SHA-256 `b89729cfb58efa9c2f57aea852b44e2812754cfafe3ac5798a4ac5a55c93252c`, candidate `f981b89d7bd378d3c5ed8abf2573429487ac6bd4ec68d909bfc3b6ee512e4c50`.

Existing Rustify gate: 180 analysis, 37 transform, 341 verify tests (1 pre-existing upstream JS skip), 23 Tzaim, 16 Q7; fmt, locked metadata, strict workspace Clippy, workspace tests and build PASS. Ordinary cargo test ignores the external-capture fixture by design; explicit source-intake job executed it successfully. The previous failed gate identified missing python-docx, NetworkX and OpenTelemetry SDK; temporary pinned venv dependencies restored these actual tests. A rustfmt diagnostic on the static compilation arguments was fixed without weakening gates.

### Scoped closeout

| Decision | Evidence / residual |
| --- | --- |
| Direct / reuse | REA release as existing external producer → existing Rustify capture/comparison/gate; unique direct route at [Rustify](../packages/rustify/README.md#authorized-artifact-reconstruction). New capability lookup row references that owner; existing entries/owners unchanged. |
| Scope | Deterministic released-provider Linux finite CLI terminal and exit comparison; positive, negative, missing, tamper and unresolved/fallback controls exercised. |
| Source revision | Released source 8bb01b514ac766c0c3ecc8f362bd38186eaec9c2 differs from skill HEAD 21cfc809bc9465b4c39d0f14874bdbbd58159f44 (root, runtime guide and comparison implementation differ); evidence stays release-scoped. |
| Preservation | Scoped capture/comparison composition proven; independent general skill routing, full guide coverage, arbitrary behavior discovery, native decompilation, UI, other artifact formats and full process equivalence remain residual. Root skill source reviewed (1/9 user-skill files); remaining references/implementation slices pending. |
| Preset | Direct domain route sufficient for demonstrated effect. General preset value and independent trials remain open. |
| Impact | Added optional lookup and owner documentation; existing Rustify interfaces and ADF kernel unchanged. Existing test gate retained; new fixture uses the same oracle and gate, no duplicate comparator. |

The eight-stage first fixture is closed; it is not a percentage of the complete REA project. Source disposition remains PARTIAL, release-scoped history names the proven slice only. Manual workflow dispatch on main retains repeatable provider proof; no background schedule, no host provider installation.

## Native intake — phase 2 (bounded x86-64 ELF)

Baseline ADF 1872989. Source skill HEAD `21cfc809bc9465b4c39d0f14874bdbbd58159f44`; runtime release `8bb01b514ac766c0c3ecc8f362bd38186eaec9c2` / REA 6.10.1. Scoped review: native-and-artifacts sections Offline ELF layout, Native targets, Selected native facts and call graphs, Static memory and original file bytes, Offline PE and ELF export tables; release native investigation, Ghidra provider, installation, binary diagnostics and related result schemas. The full 86 KiB reference and other artifact formats remain unreviewed. The preliminary source read precedes runner-backed exact lookup; count P0 only after lookup returns.

| Phase | Frozen exit | State |
| --- | --- | --- |
| N0 | Exact source preflight + scoped source-linked effect and owner review | PASS |
| N1 | Actual ELF layout, named export, section and symbol evidence bound to stripped fixture; invalid artifact refused | PASS |
| N2 | Actual Ghidra function selection and internal call edge to unnamed helper; source digest and missing selector checked | PASS |
| N3 | Actual pseudocode and instruction evidence for both functions via Ghidra | PASS |
| N4 | Independent Rust candidate derived from those two recovered function bodies; no original source supplied to analysis or candidate generator | PASS |
| N5 | Existing Rustify oracle compares actual original and candidate on frozen inputs 0, 1, 17, 54, 55, 127, 255; missing and mismatch controls reject | PASS (256/256 canonical byte inputs) |
| N6 | Extend existing direct Rustify route only for proven scope; inherited gates, lookup and readback | PASS (scoped owner registration; evidence revision below) |

8/8 first fixture and 7/7 second bounded ELF route verified; these are not whole-REA preservation percentages. Target is a small authored stripped C x86-64 ELF CLI with one exported function and one local helper, then a Rust candidate. The known original source is the fixture authority only; the analyzer receives just ELF bytes. CLI argument domain 0..255 and numeric line output are declared fixture contract, not recovered source. N4/N5 passed as recorded below; arbitrary C pseudocode conversion remains outside the proven scope.

Owner mapping: existing `observe.subject-inventory` handles inventory intent; REA contributes artifact-byte and deep provider observations, preserving artifact/profile/coverage and exact address identity. Existing `observe.execution-path` owns path intent; REA static edge is not runtime execution. Rustify existing oracle/gate owns paired behavior. Ghidra session lifecycle and retained evidence views stay external provider responsibilities. No new node or preset is required for this first native residual. PE/Mach-O, runtime debugger, type/annotation, function version matching, full callgraph, coverage paging and other sections remain separate.

Engine acquisition: official Ghidra 12.2 zip and Temurin JDK 25.0.5.1+2 archive pinned by published SHA-256; pwntools 4.15.0, pyelftools 0.33, Unicorn 2.1.2 in temporary container image. No host package install; analysis offline, no host mounts, credentials or real user artifacts. Ghidra 12.2 known switch/architecture limitations retained per provider source. Reproduction uses existing [source-intake workflow](../.github/workflows/source-intake-proof.yml) and [native proof fixture](fixtures/rea-native-proof.sh).

### Native checkpoint 1

Run 46181258674, native job 141091098677 at 1e8c7d2 PASS. Artifact SHA-256 `d7472d363727359aed8f7f68bd66a1cf10fc5ecf456deaf1669f0b7f13772940`. Layout 29 sections, 17 symbols, 9 exports, invalid non-ELF rejected as unsupported_target. Layout `ev_f7bd9b26f562bf4015bdbc9780d3645a8b2423073a88824e44d7d645495e3427`, exports `ev_f56d6cb935c0c23e0b0a1b0d8b20fb34c3369c50e3754a6723abcd9a0aaec9d7`. Ghidra 12.2 recovered public `adf_quote` at 0x401168 and unnamed `FUN_00401156` at 0x401156; outgoing/incoming call checked, matching analysis profile and coordinate context observed, missing selector invalid_request. Root `ev_79427dc770209696ae5401abe5e67016b98ac33abf43db29911600347679bfd6`, helper `ev_22d3a5a17fcd33d1202d4383f319d60f75c1645645c7a6231399d52a325d1201`. Actual pseudocode has helper expression `(param_1 ^ 0x37) + 0xb`, caller assigns that call and returns its result XOR 0x55. Inferred signatures are not source, and static call edge does not prove runtime execution.

Next N4/N5: bounded fixture translator consumes only retained same-run layout/export/dossier records, checks artifact and coordinate identity, both directions of the call, and exact grammar, emits numeric Rust constants only. Original source deleted before analysis. Negative controls reject missing record, changed identity, unsupported expression and disconnected call. In addition to the seven frozen cases, exhaust all 256 canonical decimal inputs in the declared byte domain through existing Rustify oracle; no input/output training. Not a general translator or external Evidence authentication. Full Rustify native gate is enabled on this branch.

### Native checkpoint 2

Source intake run 46181546714, actual native job 141092002907, inherited native gate 46181546506, revision b4f750f. All applicable jobs PASS on self-hosted-runner. Phase-one provider lane intentionally skipped on the phase-two branch; phase-one evidence unchanged.

The actual static records recovered constants 55, 11, 85. Candidate generation accepted only the selected grammar, matching identity, profile and two-way call relationship; four controls rejected missing, unsupported expression, wrong artifact, disconnected call. The candidate compiled; all 256 canonical decimal byte-domain inputs matched through the existing oracle, including all seven frozen cases; missing/mismatch and unresolved/fallback rejected. No execution samples trained the candidate. CLI syntax, domain and output format were declared, not reconstructed. Authority SHA-256 `d7472d363727359aed8f7f68bd66a1cf10fc5ecf456deaf1669f0b7f13772940`, candidate `960914e29642ce62033d227dbf5713f6379c2ec53104f55647300b582949f26a`. Root `ev_79427dc770209696ae5401abe5e67016b98ac33abf43db29911600347679bfd6`, helper `ev_22d3a5a17fcd33d1202d4383f319d60f75c1645645c7a6231399d52a325d1201`. Layout/export and complete dossiers retained in job log. Ghidra's analysis profile `8f13ffcb71522f802c03749eaf0cab47276df4f310ca153a01fc418ffe6c1991`. The generator checks trusted same-run consistency, not external Evidence authentication.

Inherited CI: analysis 180, transform 37, verify 341 (one existing upstream skip), Tzaim 23, Q7 16, fmt, strict Clippy, locked native workspace tests/build passed. Two externally driven fixtures remain ignored in ordinary cargo tests; phase-two fixture ran explicitly here, phase-one fixture has its previous evidence.

| Closeout | Decision |
| --- | --- |
| Owner | Extend [existing Rustify artifact reconstruction](../packages/rustify/README.md#native-elf-route); no new ADF node, comparator, mandatory provider or general translator. |
| Evidence | Actual released REA 6.10.1 + Ghidra 12.2 and pwntools, same artifact/profile, direct native observations followed by the existing Rustify oracle; bounded positive and negative controls. |
| Admission | Selected x86-64 ELF static inventory, named-to-unnamed direct function path and finite byte-domain reconstruction; canonical route and registry updated. |
| Residual | Whole native guide, native reference file, release-vs-HEAD parity, arbitrary program recovery, type/annotation and runtime tracing, PE/Mach-O, GUI, managed/mobile and independent agent routing stay open. Whole-source disposition PARTIAL; do not add partially reviewed native-and-artifacts to covered. |

N0–N6 complete for the frozen phase-two fixture; final registry/owner revision has its own CI rerun before main integration.

## Application intake — phase 3

Baseline d957fd6. Scope: authorized packaged application investigation, separated into static Electron/JS packaging and feature connections, observed GUI interaction, and Android APK/managed artifacts. Preserve platform and provider boundaries; no untrusted production execution, accounts or device effects. Exact preflight against pinned source HEAD 21cfc809bc9465b4c39d0f14874bdbbd58159f44 before further source review. Release 6.10.1 remains the candidate runtime. Freeze concrete positive/negative acceptance after inspecting each selected source; separate static artifact evidence from actual GUI behavior. Progress is per bounded proof, not total upstream coverage.

### Phase 3A — Electron static and active route

Exact preflight run 46182452298 / job 141094835807 PASS. Reviewed pinned skill JavaScript application and Android reference files, selected desktop-build outline, released JS artifact reconstruction, feature workflows, Electron observation and relevant schemas. Source review of full desktop/runtime/native files and full release parity remains open.

| ID | Frozen acceptance | State |
| --- | --- | --- |
| A0 | Exact preflight and scoped source/owner mapping | PASS |
| A1 | Real authored ASAR and extracted tree agree on one window, preload, bridge and literal IPC pair; archive digest bound | UNKNOWN |
| A2 | Trace selected IPC channel to static handler with linked parent; partial selection, dynamic competing handler, missing source and tampered evidence distinguished | UNKNOWN |
| A3 | Actual isolated Electron window click reaches IPC handler; no dropped IPC, verified owned cleanup | UNKNOWN |
| A4 | Static/runtime reconciliation or direct scoped counterpart proof; existing owners and inherited gates, no duplicated graph/runner | UNKNOWN |

Scope is a single authored Electron package with one local window, one preload bridge and a literal invoke/handle channel; not complete JS/GUI reconstruction. Real ASAR builder 4.3.4 and released REA 6.10.1; active test uses published Electron 44.7.0 digest in a disposable non-root container, loopback only, no host mounts or credentials. Xvfb is a virtual X11 display, not a mock DOM. Chromium sandbox disabled only inside the isolated authored fixture container; provider cleanup remains required and partial capture is not a success. No external display or account. Static edges remain inference, active IPC observations retain channel/value-shape only, not user-visible result values. Android requires separately pinned JADX provider and fixture; tracked separately, no APK or mobile runtime claim yet.

Owners: inventory/feature path at existing observation contracts; REA external artifact and graph observation; Tzaim remains UI design/command contract, browser-runtime-proof remains browser verification, Rustify remains reconstruction/oracle. No new generalized runtime or preset at intake. Test artifacts only in existing fixtures.

### Phase 3B — Android static route

Frozen release-scoped acceptance: APK identity and manifest component inventory (B1), class search/member/decompiled method and incoming static reference (B2), missing method rejection and unchanged APK bytes (B3), then existing owner registration and inherited gates (B4). All UNKNOWN before execution. Reuse upstream's Apache-2.0 Appium ApiDemos fixture [6.0.18](https://github.com/appium/android-apidemos/tree/3e716ee04ef3390284bfab761e28da8c15c08143), downloaded unmodified with published fixture digest; no APK redistributed or executed. REA release's [pinned JADX metadata](https://github.com/morluto/rea/blob/8bb01b514ac766c0c3ecc8f362bd38186eaec9c2/src/android/JadxRelease.ts) selects 0.7.1, although pinned source HEAD skill describes 0.8.0. Preserve release scope; JDK 17 and exact JAR in disposable container with network disabled during analysis. No device, emulator, JNI mapping, runtime permission or authenticity claim. Separate Android job to avoid blocking the static/active Electron trial on a different engine. Existing artifact inventory and selected path owner reused.

### Application checkpoint 1

Run 46182710948 built real ASAR (SHA-256 `633c778ab004651751eb78581131bad3ab730e8aabbed391d5f8718dd6ebd9df`), passed the packed/extracted static summary and selected channel trace assertions, then returned the expected typed integrity refusal `evidence_integrity_mismatch`. Harness incorrectly expected generic `invalid_request`; repair that exact assertion without loosening the negative check. Later partial/ambiguity and live tests were not reached. A1 observed PASS; A2/A3/A4 remain open.

### Application checkpoint 2 — static evidence and active residual

Observed on 89c8da5, Electron job: A0–A2 PASS (scoped preflight, packed/extracted inventory and linked feature trace; missing source, tampered evidence and dynamic competitor controls). `REA_APPLICATION_STATIC_PASS` reports archive digest `633c778ab004651751eb78581131bad3ab730e8aabbed391d5f8718dd6ebd9df`, static Evidence `ev_a4ded30194c50c0d4e7926e1346b932acb1f838364ee574ed804267ff88c3e30`, trace `ev_2ad9f60394dea4933f482ccc586baa9e2c6898d625541f5a255f70928bbf0a3f`. A3 UNKNOWN: image build stalled after its final ENTRYPOINT step and the job was canceled; no runtime evidence. Same-revision rerun attempt 2 pending.

B1–B3 PASS in Android job: `REA_ANDROID_STATIC_PASS`, APK digest `a9eecf37b26cd084855c530db81c2bb1b91f4c1b095a04f47aa7c20e2791f686`, 2876 classes, 869 resources, method Evidence `ev_336295d31e7ccce0bd1796e8e2bac6bbd63c8bff52a16d91d24acf8f14e436fd`. Missing method rejected; bytes unchanged. Attempt 2 Android job also succeeded. The Rustify owner route is staged at 1664bbf; inherited gate pending at this checkpoint. A4/B4 still UNKNOWN; 6/9 frozen conditions PASS.

A4 candidate: reuse released [static/runtime reconciliation](https://github.com/morluto/rea/blob/8bb01b514ac766c0c3ecc8f362bd38186eaec9c2/docs/guides/javascript/javascript-runtime-reconciliation.md) with same extracted application graph and actual active Electron Evidence. Reviewed released input/result schemas, active capture parsing and upstream active-target reconciliation tests. Assert exact parent Evidence/graph/digest identity, owned capture, complete action/IPC scope, target correspondence, deterministic repeated reconciliation and explicit partial script coverage (zero loaded or negatively asserted absent scripts; unknown remains). This is target-level reconciliation, not loaded-code coverage or UI behavioral equivalence. A3/A4 remain pending actual group-runner execution; no new graph or comparator.

### Application checkpoint 3 — owned runtime recovery

Owner reports direct same-image reproduction: `xvfb-run` as container PID 1 waits before Node/Electron starts; `podman run --init` reaches DISPLAY_READY. Two containers from canceled runs remain according to the owner; their exact identities and cleanup are not observed from this connector. Earlier image-finalization diagnosis was an inference and is withdrawn. Reuse the existing verification provider contract: explicit init, exact readiness probe, separate stage limits, unique run-owned names, cancellation and verified absence. Remove speculative layer optimization. The new wrapper regression uses a modeled engine for success, timeout, name collision and cancellation; actual runner proof remains required. No host-wide prune, unrelated cleanup or restart authorized by this patch.

### Application checkpoint 4 — design selection and scoped repair

Frozen pre-lifecycle baseline ec8f633; reviewed 3823772 against the existing [verification-provider-proof](../presets/verification-provider-proof.md), [design-alternatives](../presets/design-alternatives.md), [verifier-sensitivity](../presets/verifier-sensitivity.md), [change-impact](../atoms/subject-observation.md#analyzechange-impact-金), and [blast-radius-proof](../presets/blast-radius-proof.md). Manual application of existing contracts with canonical remote Git tree/compare observations per [Git delta](../tools/verify/GIT_DELTA.md); no independent agent evaluation or local full checkout.

| Alternative | Evidence and decision |
| --- | --- |
| Existing launch | Owner's same-image reproduction: PID 1 Xvfb readiness blocked without init; actual application did not start. Existing outer job timeout did not prevent residue. Reject as insufficient. |
| Fixture-local repair | Preserve exact app/static/active/reconciliation acceptance and isolation. Init, same-image/entrypoint readiness, finite invocation and owned name/cleanup verification local to the Electron fixture. Adopt as candidate pending actual runner proof. |
| Shared helper and kernel change | New generalized owner and mandatory contract would affect unrelated provider selection, common verification suite and future consumers. No demonstrated second consumer or comparison proving added value. Withdraw from this PR, not a finding that all lifecycle helpers are intrinsically unnecessary. |

Canonical remote delta from ec8f633 to 3823772 contained seven paths: verification contract, source-intake workflow, two Electron fixtures, receipt, and two shared helper/test files. Restore the verification contract and workflow to their exact ec8f633 blob identities; remove the two added shared helper/test files; keep only Electron-specific readiness and lifecycle changes plus this receipt. Existing Rustify and other REA fixture paths retain their earlier bytes. Android static result and previous exact-revision native gate remain separate evidence. Do not claim the unexecuted modeled helper tests passed.

Frozen local acceptance: owner-observed failing-before Xvfb case; same image and entrypoint with init reaches DISPLAY readiness within 30s; actual engine timeout-control returns 124 after bounded sleep and exact owned-container absence; actual active IPC and reconciliation assertions unchanged; every launched container's absence observed; failure/cancellation cleanup path stays scoped. Cancellation and host hard-kill behavior need independent observations before making broader guarantees. No new mandatory atom, provider, preset or kernel rule. Old residual containers and old queued run cancellation require actual owner/host reconciliation; the connector has no cancellation/host cleanup action. No global prune. Do not widen scope while the shared runner is occupied.

### Application checkpoint 5 — actual readiness and active scope

Run 46187690609 attempt 2 / job 141113137245, a6ae52c: real static PASS, live image build completed in 27s, same-entrypoint DISPLAY_READY, two-second timeout-control PASS, verified absence of each of the four named containers. Actual active capture `ev_88e35fc79a0f4e4a1dfe515bfdca9850d6172f0901898fdc6e270db83b93dd25`: Electron 44.7.0, quote click completed at window:1, wait completed, visible ADF fixture, one main handler invocation on fixture:quote from that window's webContents:1, numeric argument/result shapes, zero dropped IPC/runtime records, provider-owned termination. A3's frozen bounded condition is observed PASS (7/9 frozen conditions including A0–A3 and B1–B3); the job nevertheless failed and A4 reconciliation was not reached.

Verifier drift: the extra `coverage.status === 'complete'` assertion added after the frozen acceptance contradicts the released [provider projection](https://github.com/morluto/rea/blob/8bb01b514ac766c0c3ecc8f362bd38186eaec9c2/src/browser/PlaywrightElectronActiveProjection.ts), which reports `hook_conflict` on hook error and `partial_attach` otherwise. [Provider test](https://github.com/morluto/rea/blob/8bb01b514ac766c0c3ecc8f362bd38186eaec9c2/src/browser/PlaywrightElectronActiveProjection.test.ts) explicitly preserves unavailable renderer coverage for main-only observations. The actual record has IPC observed, renderer IPC/preload unavailable and pre-capture activity unavailable. Reuse [verifier-sensitivity](../presets/verifier-sensitivity.md) and existing provider contract; restore the original required main-boundary IPC observation, preserve explicit partial coverage, reject hook conflict, missing IPC, dropped IPC and unrelated sender with modeled record mutations. No assertion removed from frozen A3; added click/window/sender/channel/shape bindings and zero dropped timeline scope. Actual rerun and A4/B4 remain pending; no new kernel rule or shared tool. Cancellation cleanup beyond the observed normal/timeout cases stays unproven.

### Application checkpoint 6 — scoped proof and admission

Exact candidate ef7947c, run 46188739845, completed success on group runner: lookup, fixture, Android and Electron jobs all PASS. Electron log: static Evidence `ev_a4ded30194c50c0d4e7926e1346b932acb1f838364ee574ed804267ff88c3e30`; live `ev_a6dbddeb2616d786165aabae705e856d33ee3e8fb506924c1474abb17296ec0c`; reconciliation `ev_0d60963175b99ff71314e8dc3c18c37f6ba70e3a863adcad9ea6f7a53e88210f`. Two completed actions, main-only partial_attach, four verifier controls, real timeout control, each owned container's absence, deterministic partial reconciliation with 12 unknown static facts. Android log: package `ev_408ae11899ff3591a59b3fb3fc1ac07d4be3a54bb15e261f05df83d129554d50`, method `ev_2f4d8e9e4148ac896e04b9d431ad1bb49dc5de45ddd35e6f8cc9bde024f08b43`, references `ev_5b05922b077bf613858512eb299cf2dba0a462761c7af1f5d3b09839b8c1e661`; unchanged digest and typed missing rejection.

A0–A3 and B1–B3 PASS; A4 reconciliation subcondition PASS. Existing native gate 46185358627 PASS for owner-staged 1664bbf; canonical remote comparison 1664bbf..ef7947c shows only the two Electron fixture files and this receipt changed. Keep the existing Rustify owner and register the four bounded, released-provider proof slices in the single intake record. Final candidate registry/owner changes trigger existing inherited gates; A4/B4 closure and main promotion pending those exact results. No independent full skill parity, Android runtime, loaded JS coverage, or GUI reconstruction claim.

## Phase 4 — full source inventory and consecutive intake

Pinned upstream tree [21cfc809bc9465b4c39d0f14874bdbbd58159f44](https://github.com/morluto/rea/tree/21cfc809bc9465b4c39d0f14874bdbbd58159f44); canonical recursive tree observation, nontruncated. 9880 blobs (including fixtures/generated/test data; not a meaningful capability denominator). 9 official user-skill files, 64 specialist guide files in 14 families, 7 reference contracts, 66 top-level docs, 275 recorded advertised-tool schema JSON snapshots (not an observed live catalog or release availability). These sets may overlap semantically; do not sum them as independent effects. Existing source lookup run 46188739845 passed; root covered only, other exact slices retain residual review. This is an inventory, not proof of complete reading or preservation. Keep this receipt as the sole progress map; use source-intake lookup and scoped owner comparison before each new selected slice.

### Exact guide inventory

Paths below relative to `docs/guides/<family>/`. Every path is observed in the pinned tree. The initial proven subset is in source-intake.json; all other effects pending source review and/or proof. Read actual referenced implementation, tests and current advertised contracts as needed; no blind installs or execution of unknown targets.

| Family / file count | Exact files | Initial investigation scope (hypothesis, not admission) |
| --- | --- | --- |
| android (4) | `adb-device-analysis.md`, `android-analysis.md`, `apktool-resource-analysis.md`, `flutter-analysis.md` | APK residuals: resources, signing, mapping, JNI, Flutter and device observation; device authority separately. |
| apple (2) | `apple-application-analysis.md`, `image4-containers.md` | Bundle metadata, assets, package and Image4; host-specific observation separately. |
| artifacts (1) | `oci-image-layout.md` | OCI inventory and provenance; never start container as a default. |
| data (3) | `packet-captures.md`, `pcap-analysis.md`, `sqlite-databases.md` | SQLite snapshots and packet captures; offline typed evidence, no replay assumption. |
| evm (1) | `evm-bytecode.md` | Offline EVM bytecode analysis; no chain transactions. |
| firmware (13) | `android-ota-payload.md`, `android-sparse-image.md`, `android-vbmeta.md`, `esp-nvs.md`, `firmware-analysis.md`, `firmware-vector-tables.md`, `iso9660-images.md`, `mega-drive-roms.md`, `n64-roms.md`, `nds-roms.md`, `qualcomm-mbn-images.md`, `switch-executables.md`, `ubi-images.md` | Headers, filesystem and ROM inventory, address/segment mapping; authorized offline fixtures first. |
| harmony (1) | `harmony-analysis.md` | Package and graph observation; runtime separate. |
| javascript (8) | `electron-observation.md`, `javascript-application-graph.md`, `javascript-application-workflows.md`, `javascript-artifact-reconstruction.md`, `javascript-recovery.md`, `javascript-runtime-observation.md`, `javascript-runtime-reconciliation.md`, `v8-code-cache.md` | Recovery, semantic graph/views, version and export-shape comparisons, script coverage and V8 cache; reuse phase 3. |
| managed (3) | `managed-code-analysis.md`, `nuget-nupkg.md`, `vsix-package.md` | CLR members, reconstruction/native binding, NuGet/VSIX; build/host requirements. |
| native (17) | `binary-diagnostics.md`, `cyclonedx-view.md`, `dwarf-units.md`, `elf-debug-link.md`, `elf-unwind-ranges.md`, `go-binaries.md`, `kernel-build-config.md`, `labview-analysis.md`, `macho-function-starts.md`, `native-initializers.md`, `native-investigation.md`, `ntfs-metadata.md`, `pe-overlay.md`, `pe-unwind-ranges.md`, `recorded-crashes.md`, `windows-shortcut.md`, `yara-matches.md` | PE/Mach-O/ELF metadata, function matching, unwind/debug data, Go/Rust provenance, diagnostics; reuse phase 2. |
| runtime (2) | `frida-instrumentation.md`, `process-capture.md` | Process capture residuals and authorized Frida observation; ownership, cleanup and limits. |
| signals (1) | `signal-recordings.md` | Offline sampled signal metadata and timing; instrument scope separately. |
| wasm (1) | `wasm-artifacts.md` | Module imports/exports and typed interface comparison. |
| web (7) | `browser-observation.md`, `browser-scenario-contract.md`, `web-network-captures.md`, `web-runtime.md`, `web-source-location.md`, `website-module-trace.md`, `website-script-export.md` | HAR/API surface, browser scenarios, source mapping, module trace and script export; live writes require authorization. |

### Skill reference and cross-cutting inventory

- `.agents/skills/reverse-engineer-anything/SKILL.md`
- `.agents/skills/reverse-engineer-anything/references/android-applications.md`
- `.agents/skills/reverse-engineer-anything/references/connection-and-recovery.md`
- `.agents/skills/reverse-engineer-anything/references/desktop-build.md`
- `.agents/skills/reverse-engineer-anything/references/environments.md`
- `.agents/skills/reverse-engineer-anything/references/evidence-workflows.md`
- `.agents/skills/reverse-engineer-anything/references/javascript-applications.md`
- `.agents/skills/reverse-engineer-anything/references/native-and-artifacts.md`
- `.agents/skills/reverse-engineer-anything/references/runtime-observation.md`

Reference contracts: `docs/reference/directory-identity.md`, `docs/reference/limits-and-recovery.md`, `docs/reference/mcp-contracts.md`, `docs/reference/rea-limit-inventory.md`, `docs/reference/reconstruction-obligation-ledgers.md`, `docs/reference/supported-targets.md`, `docs/reference/target-failures.md`.

Top-level docs (exact paths): `docs/README.md`, `docs/agent-environments-quickstart.md`, `docs/agent-environments.md`, `docs/android-boot-image.md`, `docs/android-dtbo.md`, `docs/api-contracts.md`, `docs/apk-signature.md`, `docs/apple-ips.md`, `docs/bflt-executables.md`, `docs/binary-hardening.md`, `docs/bun-standalone.md`, `docs/ci-analysis.md`, `docs/deb-package.md`, `docs/deno-standalone.md`, `docs/desktop-application-capture.md`, `docs/desktop-application-export.md`, `docs/desktop-application-state.md`, `docs/desktop-application-tasks.md`, `docs/desktop-applications.md`, `docs/desktop-build-computer.md`, `docs/desktop-build-witness.md`, `docs/devicetree.md`, `docs/dotnet-bundles.md`, `docs/electron-fuses.md`, `docs/elf-dependencies.md`, `docs/elf-notes.md`, `docs/erlang-beam.md`, `docs/esp-flash-image.md`, `docs/esp-image.md`, `docs/fit-images.md`, `docs/ghidra-dol.md`, `docs/ghidra-ppc.md`, `docs/godot-pck.md`, `docs/gpu-asset-headers.md`, `docs/gpu-code-objects.md`, `docs/hex-records.md`, `docs/http3-capture-lab.md`, `docs/il2cpp-metadata.md`, `docs/index.md`, `docs/ines-containers.md`, `docs/javascript-route-inventory.md`, `docs/kernel-modules.md`, `docs/kuna-provider.md`, `docs/macos-pkg.md`, `docs/maven-gradle-metadata.md`, `docs/mcp-catalog-evaluation.md`, `docs/media-asset-headers.md`, `docs/model-artifacts.md`, `docs/native-function-matching.md`, `docs/node-sea.md`, `docs/pe-certificates.md`, `docs/pe-imports.md`, `docs/pe-load-config.md`, `docs/playwright-traces.md`, `docs/python-packaged-applications.md`, `docs/python-pyc.md`, `docs/reconstruction-coverage.md`, `docs/release-exposure.md`, `docs/reverse-engineering-tools.md`, `docs/rust-binaries.md`, `docs/tar-archives.md`, `docs/testing-lanes.md`, `docs/uf2-dfuse.md`, `docs/uimage.md`, `docs/unityfs.md`, `docs/wxapkg.md`.

The other documentation subtrees, scripts, actual command registrations, source modules and fixture manifests are dependency inventories, not presumed covered by the above. Pinned source files `src/recordedMcpCatalog.ts` and `src/recordedCliCommandRegistrations.ts` declare build-recorded metadata, not a source-time populated catalog. Compare actual release CLI help/schema and MCP catalog before claiming a supported operation. Pinned HEAD skill and release 6.10.1 differ (e.g. JADX 0.8.0 versus 0.7.1); treat each source/release independently. Source inventory 9/9 skill paths and 64/64 guide paths enumerated; review coverage recorded separately (registry root 1/9 complete source slices, four new release-scoped proofs, no full upstream parity).

### Priority and ownership review (first pass)

| Unit | Meaningful effects found in reference text / headings | Existing owner and next proof |
| --- | --- | --- |
| E1 evidence workflows | Inline vs retained evidence, parent ID vs projected view, filtered pagination and source coverage, import/export with dependency closure, optimistic unknown revisions, compatibility-aware comparisons, typed finite reconstruction | Existing evidence identity, mission/feedback, Rustify oracle. Residual provider-specific portable view and bundle integrity; next fixture should compare direct parent vs view, continuation, missing/tampered/foreign ID and partial coverage without rerunning producer. |
| E2 connection and recovery | Client vs provider deadlines, registration vs actual connection, discovered schema, partial records, safe retry and cleanup, authorized fallback | Existing integration, verification-provider-proof and feedback; do not add global rules from this source. Compare actual typed failures and provider outputs against those contracts. |
| J1 JavaScript | Selected source vs display summary, exact module IDs, source maps, literal vs ambiguous pair, recovery provenance, graph frontier, version and returned-shape comparison, resource-budget partial results | Existing subject observation and REA graph; phase 3 subset proven. Version and recovery are separate effects, not new ADF graph. |
| A1 Android | JNI candidate binding with ambiguity/coverage, obfuscation mapping with provenance, class overload identity, resources and platform prerequisites | Existing static artifact route; released provider capability review and separate fixture. No authenticity or execution conclusion. |
| N1 native and artifacts | Function matching and release deltas; original bytes vs static memory; file formats, diagnostics, symbols/debug/unwind/initializers; managed, package, game and device formats | Existing Rustify finite comparison + REA inventory/provider. Each format and proof denominator separate. |
| R1 runtime | Native static value dependency vs actual trace, process/browser/Electron scenario and observation scopes, action ownership | Existing browser-runtime-proof, verification-provider-proof, feedback. Device/live instrumentation needs separate authority and fixture. |
| W1 agent environments | Captured HTTP read/write evidence, inferred API schema, state and write validation from confirming reads, coverage-guided rerecord, export and replay/stateful serving | Existing data/verification and browser owners; REA environment provider residual is a distinct composition worth testing on synthetic local service. Withheld/unconfirmed writes must stay unavailable. |
| D1 desktop build | Install provenance, screenshot/action coordinates/focus, checkpoint seed/probe, actual user-path edits, file checks, fresh environment export/witness, secret/consent boundaries, task grading | Existing verification-provider-proof, context/authority and Tzaim UI contracts; environment export/fresh witness is a separate domain. No real accounts, licenses, or measured paid solves authorized here. |

This first pass reads the full evidence-workflows and Android reference and selected sections/headings in other references. It does not establish original-skill preservation; keep source coverage conservative. Next bounded experiment E1: use existing source lookup exact released evidence guide and schemas, freeze direct vs composed fixture, reuse existing REA 6.10.1 rather than add ADF cache. Then J1 version comparisons and W1 offline HAR/state coverage, then native/managed/Android residuals, desktop witness, additional artifact families and format-specific gates. Order chosen for own-app reconstruction value and shared evidence dependencies; adjust only from observed constraints. No new kernel, preset, provider implementation, global scheduler or duplicate ledger. Unexecuted effects remain candidates; completed source review, proven scope, gate closure and full parity tracked separately.

### Phase 3 integrated closeout

PR #68 candidate e69b762baa30804c1be7077d50ec20d1e870d6b4: source gate 46189465183 and inherited native gate 46189465175 both completed success. A4 and B4 now PASS; 9/9 frozen phase-three conditions. Merged to main at 4ada986; post-merge results separate. Whole REA remains PARTIAL.

### Phase 4A — portable evidence and version/shape comparison

Freeze parent 4ada986421ed69ca6e2c2f294599729e303c9a55 and release 8bb01b514ac766c0c3ecc8f362bd38186eaec9c2. Use existing lookup, verification-provider-proof, evidence identity, subject observation and Rustify owner; provider owns actual evidence storage/authentication and comparison semantics. Source review: released [CLI import/export](https://github.com/morluto/rea/blob/8bb01b514ac766c0c3ecc8f362bd38186eaec9c2/docs/getting-started/cli.md#import-export-and-compare-evidence), [application workflows](https://github.com/morluto/rea/blob/8bb01b514ac766c0c3ecc8f362bd38186eaec9c2/docs/guides/javascript/javascript-application-workflows.md), exact `javascriptApplicationView.ts`, `analysisViewCoverage.ts`, `evidenceFileSource.test.ts`, `javascriptApplicationVersionComparisonSchemas.ts`, `javascriptExportShapeComparisonSchemas.ts`, and boundary export-shape tests. Reuse the proven phase-three isolated static image and bounded owned run, with an explicit evidence mode; no Electron startup for this slice. No new production cache, graph, runner or preset.

| ID | Frozen bounded acceptance | State |
| --- | --- | --- |
| E0 | Existing exact-slice lookup and actual release route | UNKNOWN |
| E1 | Summary has distinct parent; portable and inline views agree even after owned source directories removed | UNKNOWN |
| E2 | Stable page/item/empty coverage, separate partial producer coverage | UNKNOWN |
| E3 | Missing parent and tampered bundle reject; unchanged original bundle digest | UNKNOWN |
| J1 | Complete version comparison binds both parents, observes change/removal; retained and inline input agree | UNKNOWN |
| J2 | Partial opposite graph leaves one-sided absence UNKNOWN | UNKNOWN |
| J3 | Exact export shape added/removed/changed fields, retained and inline agree; missing reference rejected | UNKNOWN |
| E4 | Actual proof and scoped owner/registry admission, inherited gates | UNKNOWN |

Fixture: two authored static module trees and one selected-source analysis; no target JS execution. Only disposable owned synthetic input removed after capture to prove historical evidence reuse, with no credentials, network or host mounts during analysis. Negative controls are actual CLI refusals, not simulated JSON validator passes. Same release, fixed observable outcomes; if assumptions about return schemas/error codes are wrong, inspect actual released implementation/results before repair, preserve frozen effect acceptance. MCP cross-session transfer, exact real performance benefit, dynamic return shape recovery, full web environment and general skill parity remain open. W1 next after reviewing evidence from this slice. Candidate execution unobserved at this commit.

#### 4A checkpoint 1 — preflight revision separation

Run 46190225952 / job 141119092128 failed before executing the provider: new CLI guide slice queried at the runtime release instead of the registered source-review HEAD. Existing source_intake.py correctly returns UNKNOWN/exit 3 for an unreviewed slice at a different revision; prior distilled entries are scope-specific, not a global alternate baseline. Keep lookup unchanged. Resolve source review at 21cfc809bc9465b4c39d0f14874bdbbd58159f44 and retain the independently pinned runtime release 8bb01b514ac766c0c3ecc8f362bd38186eaec9c2. E0–E4 and J1–J3 still unobserved. No provider retry was performed before this targeted correction.

#### 4A checkpoint 2 — CLI delivery envelope

Run 46190762304 / job 141120775574: both exact lookup slices DELTA and source gate PASS (E0), image built and owned container absence verified. First actual summary command exited successfully, but the fixture treated the delivery object as a raw Evidence record. Released [analysisEvidenceDelivery.ts](https://github.com/morluto/rea/blob/8bb01b514ac766c0c3ecc8f362bd38186eaec9c2/src/cli/analysisEvidenceDelivery.ts) explicitly returns `{summary: delivered, evidence_bundle: receipt}` for summary with file publication; complete delivery is direct Evidence. Correct the consumer boundary only, assert the receipt path/size and summary operation, log envelope keys before assertions. E1–E4 and J1–J3 still pending. No changes to REA, lookup, production graph or shared evidence policies.

#### 4A checkpoint 3 — portable proof and typed reference refusal

Run 46191030263 / job 141121616783 emits REA_PORTABLE_EVIDENCE_PASS: parent ev_1927c2720292230fe889a9c41c27c65ac8c4b27fb8bba9fc739c17a9b6a49996, view ev_a37941a2bd5cd2c0b24603ca22cc754786c6935ffb28c4216fe55513e86e1fd4, four pages, bundle sha256 b4fd0ba220b5c554f90cc128c897cc518eb7370e1f3d414cc1a396365dacf7d9. E0–E3 PASS. Sequential assertions reached line 120, establishing J1/J2 and J3 positive comparisons and actual missing-reference refusal; final J3 typed assertion failed, so J3 remains incomplete until exact refusal is rechecked. The connector truncates large log records, so no independent full result or final version marker was retrieved. [EvidenceInputResolver.ts](https://github.com/morluto/rea/blob/8bb01b514ac766c0c3ecc8f362bd38186eaec9c2/src/application/EvidenceInputResolver.ts) returns EvidenceReferenceError with reason missing, requested ID and actual null; [analysisErrorProjection.ts](https://github.com/morluto/rea/blob/8bb01b514ac766c0c3ecc8f362bd38186eaec9c2/src/domain/analysisErrorProjection.ts) retains these fields. Actual CLI error code evidence_integrity_mismatch, not the evidence-file view's invalid_request. Assert the exact missing reference identity/reason, not any generic failure. Bound oversized diagnostic output to avoid hiding later markers; no producer semantics or acceptance changes. E4 pending. Recheck all assertions and final cleanup on the new revision.

#### 4A checkpoint 4 — verified portable evidence and comparison

Exact candidate 14dee8c, run 46191335772 / job 141122555121: lookup and evidence jobs success. E0–E3 and J1–J3 PASS (7/8 frozen conditions); portable parent ev_1927c2720292230fe889a9c41c27c65ac8c4b27fb8bba9fc739c17a9b6a49996, view ev_a37941a2bd5cd2c0b24603ca22cc754786c6935ffb28c4216fe55513e86e1fd4, four module pages, bundle SHA-256 b4fd0ba220b5c554f90cc128c897cc518eb7370e1f3d414cc1a396365dacf7d9. REA_VERSION_COMPARISON_PASS: version ev_088d83b7d12744a8d11a6af03d015b74dc4609d96515f883cc674b0738091175, shape ev_c7abcdce597922d4c380e80d87ca82b59df933fac960ca8ab81c8137143a7ba5; six left-only unknowns under partial right graph, shape added=1 removed=1 changed=1 unknown=0. Exact missing retained-reference identity/reason asserted, original bundle unchanged, owned container absence verified.

Reuse existing Rustify entry and source disposition registry for the three exact released proof scopes; source HEAD review stays PARTIAL. No new production code, universal rule or duplicated cache. E4 pending exact integration revision. Enable the existing inherited Rustify gate and recheck original Electron application mode on this branch because the fixture launch script was extended for evidence mode; do not treat old pre-change runner evidence as proof of the shared fixture regression. Android scripts unchanged. No independent agent routing or generalized performance claim. W1 remains next independent candidate.

### Phase 4B — offline web environment reconstruction candidate

Independent next experiment stacked on the unmerged 4A integration revision 72f40afb02e8b5be4515a3d916aab55b4c9efc88; no change to its running checks. Source pin: REA 6.10.1 release 8bb01b514ac766c0c3ecc8f362bd38186eaec9c2; read `docs/agent-environments.md`, `docs/agent-environments-quickstart.md`, `docs/guides/web/web-network-captures.md`, `tests/boundary/cli/environmentBuildCli.test.ts`, `src/domain/analysisView/environmentCoverageView.test.ts`, `tests/fixtures/historicalHar.ts`, `tests/fixtures/environmentStateWrites.ts` and selected MCP write tests. Existing browser proof/verification and evidence owners cover actual authority, observations, identity and replay boundaries; REA's distinct recorded-state derivation and environment export remain provider-owned. No new production simulator or generic preset. The new authored HAR is entirely synthetic; offline inspection in the proven static container with no external network, no authentic accounts or target mutations. Frozen conditions:

| ID | Required effect | State |
| --- | --- | --- |
| W0 | Exact source preflight and isolated provider | UNKNOWN |
| W1 | Capture -> manifest/state/coverage parent identity, initial reads seed only, later writes not seed | UNKNOWN |
| W2 | Confirmed create/update/delete served; unrelated unconfirmed export withheld with reason/hint | UNKNOWN |
| W3 | Dry-run writes nothing, actual one-step build and composed inspect/project/export match seven files byte for byte | UNKNOWN |
| W4 | Occupied destination refusal preserves output; original HAR digest unchanged; owned cleanup | UNKNOWN |
| W5 | Separate actual running environment read/write/reset witness, direct observations vs served state, withheld tool not callable | UNKNOWN |
| W6 | Existing owner registration and affected inherited gates | UNKNOWN |

W0–W4 are the first candidate experiment; W5 is a subsequent bounded local-only process/MCP witness, not established by export or a generated smoke verifier. No external AgentEnv deployment, browser recording, arbitrary web parity, unobserved operations or paid agent grading claimed. 4A remains separately gated; do not merge this stacked branch until its base and own required checks close.

#### 4A integrated closeout

Exact candidate 72f40afb02e8b5be4515a3d916aab55b4c9efc88: source and Electron regression 46191596360 and native integration 46191596319 both completed success. E4 PASS, 8/8 bounded 4A acceptance. PR #69 merged at 7e9e5c9587e7ba182ae83b298ae77b9dbcc16567. Whole REA remains PARTIAL.

#### 4B checkpoint 1 — state derivation observed; export byte mismatch

Run 46191787506 / job 141124013896: exact preflight and isolated provider PASS. Capture ev_9ca418f2280e74b0752ddd746dfc823786ac48372f9e19c4df4ff90a1a2ae39c, manifest ev_07598266542eefb3d53ff933fe8217128de7c319b61d3eef700850bf82536bab, state ev_8b002d77a17baf4d0ebbfd51e4308e7e5ab48c2e9a9261005f8a6a6337af42a2, coverage ev_5f44c382b1b7e9b58f79785d05d14893d0e63bbb72e7b67ee192ef3eb6871371. W0–W2 PASS: two state-backed read tools, confirmed create/update/delete plans, withheld post_exports with no-state-target and hint; seed only initial entities. Dry run and actual build/export succeeded; W3 FAIL at evidence.json SHA-256 comparison; W4 not reached except verified container absence. W5/W6 unobserved. Released environmentExport.ts authenticates and copies exact input bytes, while the authored fixture reserialized the provider's stdout through JSON.stringify. Upstream environmentBuildCli.test.ts preserves inspected/projected stdout bytes. Correct only that boundary: store the actual stdout for both Evidence files, assert byte-exact copied inputs and unchanged originals, keep all seven byte equality checks. This is a source-grounded cause hypothesis until rerun confirms it. No weaker gate, no production change.

#### 4B checkpoint 2 — export proven; running witness staged

Run 46191995468 / job 141124667667 success on 6cb6b6d: W0–W4 PASS (5/7). All seven file SHA-256 comparisons matched after preserving exact provider stdout; five tools, two state-backed reads, confirmed create/update/delete and withheld export, dry run without output, occupied destination refusal, original HAR digest e694e9a5b0811f49e8513ac1820e03bfdcd078d99e5f3e0926b61fe34bf02053 unchanged, owned container absent. Prior state/capture identities reproduced.

W5 candidate extends the same authored fixture using the actual exported manifest and Evidence bytes and the release's installed MCP client. Exact localhost ephemeral listener, bounded readiness and calls, five-tool catalog with withheld export absent, newly chosen names (not recorded responses), read-back after create/update/delete, refused withheld invocation with no state change, data/reset equality and original read-back, SIGTERM stopped receipt and refused connection after exit. Source-grounded by released environmentServeWritesMcp.test.ts, streamableHttpProcess.ts and environmentServeShutdown.test.ts. Outer owned container deadline and cleanup remain unchanged; no external requests, AgentEnv installation, host ports or real targets. The candidate witness is not yet executed; W5/W6 UNKNOWN. 4A post-merge gates 46191911000 and 46191911002 also passed.

#### 4B checkpoint 3 — explicit witness client dependency

Run 46192248238 / job 141125477445: W0–W4 reproduced, final export marker and owned container cleanup PASS. W5 failed before launching the listener: fixture's CommonJS resolution of @modelcontextprotocol/client from /opt/provider/package.json returned MODULE_NOT_FOUND. The release source package.json declares client 2.3.1, but that does not prove the installed dependency's layout or CommonJS export availability. Do not change provider or global resolver. Install that exact client as a separate test-only dependency under /opt/witness, only for environment mode during image build; run the witness there with normal ESM import. Existing REA provider install remains separate and unchanged. The bounded runtime remains network-none. Recheck the complete witness; W5 and W6 pending. Shared static fixture build path changed, so original application and evidence modes require regression checks before promotion.

#### 4B checkpoint 4 — running environment proven

Exact candidate 68bf439, run 46192404993 / job 141125963108: W0–W5 PASS (6/7). Seven SHA-256 file comparisons and unchanged HAR reproduced, state ev_8b002d77a17baf4d0ebbfd51e4308e7e5ab48c2e9a9261005f8a6a6337af42a2. REA_ENVIRONMENT_RUNTIME_PASS: five tools, actual create/update/delete/reset, withheld post_exports refused (Tool post_exports not found), read-back and state equality asserted. SIGTERM stopped receipt, listener refusal after exit and owned container cleanup verified. Provider and witness dependency separated; no common kernel change.

Register only the demonstrated released scopes in the existing Rustify owner and source disposition record. Keep source HEAD PARTIAL. Enable existing application/evidence regressions on the environment branch because they share the changed fixture build path, and enable existing Rustify inherited gates; W6 remains UNKNOWN until the exact integration candidate passes. No Android fixture change, new runtime or whole-source parity claim.

#### 4B integrated closeout

Exact candidate 21337c6e5ccbd43546ba09b377642abcf7094ec9: source, application, evidence and environment regressions 46192605749 and Rustify inherited gates 46192605596 all PASS. PR #70 merged at 3b60104adbcde835474dcfab6b5808b19c1e48a2 with identical tree dfc3bc8019d146428baf7ef87c83b5d2ed7484ff. Post-merge lookup and reconstruction 46193031530 and Rustify 46193031495 PASS. W6 PASS, W0–W6 7/7 bounded acceptance. Whole REA remains PARTIAL.

### Phase 4C — native and managed artifact residual selection

Select native Rust binary provenance and native function matching first, with managed CLR investigation as an independently scoped follow-up. Own-app reconstruction value and existing Rustify/native route motivate the order. Preflight exact unreviewed slices at registered source HEAD 21cfc809bc9465b4c39d0f14874bdbbd58159f44 before reading upstream; separate release pin 8bb01b514ac766c0c3ecc8f362bd38186eaec9c2. Do not count preflight as proof. Determine concrete effects and actual release contracts before freezing executable acceptance; use only authored offline artifacts and existing authorized group runner. No new provider, kernel, preset or full-format claim.

#### 4C checkpoint 1 — Rust embedded dependency metadata candidate

Preflight 46193189977 / 141128425326: lookup and all three selected slices PASS. Read released rust-binaries.md, native-function-matching.md, managed-code-analysis.md, rustBinaryCli.test.ts, rustDependencyViews.test.ts and rustBinary.ts. Native matching requires two independent procedure inventories, observed name origins or complete unique body bytes; it is a separate candidate. CLR identity/member/token comparison is separate. First freeze the following narrow metadata contract from the released guide and tests:

| ID | Required effect | State |
| --- | --- | --- |
| B0 | Exact source preflight and pinned isolated release invocation | UNKNOWN |
| B1 | Authored Rust ELF plus synthetic WASM: exact artifact identity, metadata byte range, package order, dependencies and root; WASM word size null | UNKNOWN |
| B2 | Null absent metadata with limitation; malformed out-of-range dependency refused; unknown feature list distinct from empty | UNKNOWN |
| B3 | Exact package/edge filters, pagination, empty selection; direct compact and retained/inline view agreement after removing owned input copy | UNKNOWN |
| B4 | Embedded records distinct from unknown runtime dependencies; CycloneDX unknown aggregate, unchanged bundle, owned cleanup | UNKNOWN |
| B5 | Scoped owner/registry admission and affected inherited regression gates | UNKNOWN |

Fixture embeds an explicitly authored cargo-auditable-shaped section via objcopy in a real locally compiled Rust ELF; this establishes the reader against known bytes, not authenticity or cargo-auditable's own build integration. Synthetic core WASM uses the same authored payload. No artifact execution; no real third-party binary or dependency fetch during runtime. Existing Rustify artifact inventory/evidence owner and existing static fixture container route reused; no new parser, SBOM implementation or generic preset. Source and release remain distinct. B0–B4 candidate execution pending. Because the shared fixture launcher changes, application/evidence/environment modes must be rechecked before B5 admission.

#### 4C checkpoint 2 — metadata and portable views proven

Initial run 46193354328 / job 141128939308 reached the CycloneDX assertion after B0–B3 passed. Actual composition contained aggregate unknown plus assembly and dependency references, whereas the test expected only the aggregate. Owned cleanup passed. Corrected the fixture to assert the full composition including independently computed artifact digest and exact three package references, plus unknown source coverage, rather than weakening the assertion.

Exact candidate 4c57593, run 46229598856 / job 141242225997: lookup and metadata jobs completed success. REA_RUST_METADATA_GRAPH_PASS: ELF ev_ab2cc10ce32657b96f13d3b224d3b915b77b9199d3153d2b34501e043793aa5b, three packages/three edges, two controls, WASM bits null. REA_RUST_METADATA_PORTABLE_PASS: same parent, bundle SHA-256 346825fc434fca01b3e9bba968235aeffbdb6f9eec9ad43bc54df8d21e5dd98d, source removed, runtime dependencies unknown, CycloneDX 1.6; owned container cleanup PASS. B0–B4 PASS (5/6). Across the frozen bounded phases 44/45 conditions observed PASS (97.8%); whole REA coverage is not established. Register only this released proof scope in the existing Rustify owner and source record, enable the shared launcher regression modes and inherited Rustify gate on this branch. B5 pending exact integration result; source HEAD stays PARTIAL. Native function matching and managed CLR remain separate candidates.

#### 4C metadata integrated closeout

Exact integration candidate 4f10a76, Rustify 46229753439 and lookup/application/evidence/environment/metadata 46229753454: all applicable jobs passed. B5 PASS; B0–B5 6/6. PR #71 merged at b29c7afc1909758db3cb60c0d70103c071e9739d; comparison to candidate has no changed files. Post-merge Rustify 46230756544 and source intake 46230756571 success. Previously frozen bounded phases 45/45; entire REA remains PARTIAL.

### 4C native function matching — next bounded candidate

Baseline b29c7afc1909758db3cb60c0d70103c071e9739d; released [guide](https://github.com/morluto/rea/blob/8bb01b514ac766c0c3ecc8f362bd38186eaec9c2/docs/native-function-matching.md), actual session and official tool contracts, matching report schema, CLI delivery and acceptance fixture inspected after prior exact source preflight 46193189977. Existing Ghidra 12.2 and Rustify artifact/evidence owner retained. Authored two Linux ELF builds, never executed; use actual provider inventories and independently observed ranges/bytes. Freeze this narrow proof, not entire guide:

| ID | Required effect | State |
| --- | --- | --- |
| M0 | Exact source preflight, pinned provider and two distinct artifact identities | UNKNOWN |
| M1 | Unique observed symbols pair; changed same-name function remains symbol correspondence rather than byte or behavioral equivalence | UNKNOWN |
| M2 | Unique renamed complete body pairs by equal bytes, selected read evidence and exact body length; absent observations leave rename unpaired | UNKNOWN |
| M3 | One-sided functions remain unpaired and inventory completeness unknown; wrong-side observation rejected | UNKNOWN |
| M4 | Export both source bundles before reset, import exact records, MCP and CLI retained matching agree; unchanged artifacts/bundles and owned cleanup | UNKNOWN |
| M5 | Existing owner/registry admission and affected inherited regression gates | UNKNOWN |

Do not infer full inventory coverage, behavioral equivalence or source deletion. Repeated-body/structural candidate groups, stripped-build discovery and CLR are subsequent separate proof obligations, not covered by this narrow fixture. Release session contract retains evidence on close, unlike guide wording; explicit reset after export proves portable replay without relying on retention. No common kernel change. Frozen condition total 45/51 before candidate execution; full source denominator remains unknown.

#### Native matching checkpoint 1 — parallel artifact batch

Run 46230968707 / 141246442270: lookup and exact source preflight PASS; base image built, but the host expanded ADF_NATIVE_MODE inside an unquoted Containerfile heredoc before Ghidra image creation, causing an unset variable error. M0–M5 remain UNKNOWN (provider not invoked). Escape only the deferred Docker build-arg expansion. Separate image tags by mode because independent jobs may share a container store; require successful container listing before cleanup claims. User requested larger waves: add independent CLR proof and affected native, application, evidence, environment, Rust metadata and Rustify regressions to the same revision, retaining separate job verdicts. No serial dependency on an unrelated lane, no weaker acceptance. Actual timing benefit remains unmeasured.

### 4C managed CLR — parallel bounded candidate

Prior exact source preflight 46193189977; released managed guide, managed CLI contracts, comparison schema and boundary tests inspected. Use two authored Mono-compiled CLR assemblies with same assembly name, different MVID and reordered tokens; compile inside disposable image only, inspect offline without executing assembly code. Freeze:

| ID | Required effect | State |
| --- | --- | --- |
| C0 | Exact preflight, pinned release and distinct compiled PE identity | UNKNOWN |
| C1 | Assembly/MVID, selected methods and CIL, field constant and call edge | UNKNOWN |
| C2 | Stable member mapped across shifted token; changed/added/removed member and exact source identities | UNKNOWN |
| C3 | Retained/inline view after owned source deletion, malformed PE refusal, unchanged input digests and cleanup | UNKNOWN |
| C4 | Existing Rustify owner/registry and affected inherited regression gates | UNKNOWN |

Scope excludes CLR execution, native bridge verification, decompiler import, NativeAOT and arbitrary managed parity. Frozen total now 45/56. Group jobs launched together; admission requires actual outcomes. Common kernel unchanged.

#### 4C parallel checkpoint 2 — native matching proven, CLR consumer repair

Exact batch e8a1227, source run 46231224533, Rustify run 46231224509: eight of nine applicable jobs succeeded (lookup, inherited Rustify, native reconstruction, Rust metadata, application, evidence, environment, native matching). Native reconstruction repeated all 256 inputs. Native matching job 141247235254: actual Ghidra inventories, relation Evidence ev_ff9016debb57b627f6777d14c11415f44cd658f65bba042126eb13591a3b1a20, 17 matched / 5 left only / 5 right only / 0 unresolved; renamed pair match_377723d4d557da9a25da073a36aaa90153058d558902c63a7e2dfd6aaf4f25b4, changed pair match_d5a175bbffd16a0129c3bbccd18e2120bea29215fdeb118aef077074e416db23. Wrong-side rejection names left_observations[0]. Portable CLI result and MCP ID/result equal; unchanged bundles 51acf5cc95573414c984b2c37d85f0b8ddba529a85710e16c1b2ce3e6ef0ba91 and 2302b7272e5ce90051a5e3969b86fb89595b8dcecb3583a74d25a1a1622174c2; named container absence verified. M0–M4 PASS; M5 owner/registry integration pending.

Managed job 141247235226: C0–C2 PASS. Both compiled fixtures identified; member Evidence ev_4b19f54a9a55cde137cf1484798d2146b2a447a0cd6aba858f668a0f5e8c4c57 and ev_e28d81346bd475d70c0261989cb3555976754384d0757ca4f00ec34b1c90aa98; comparison mmc_eb0f5f712a918224208d24590330d02cecd6968e0dce658d6eff602925745073, unchanged 2, changed 2, added 1, removed 1, unknown 0; Stable token 0x06000001 -> 0x06000002, Changed dimensions cil/opcode-shape. Inline and bundle views after deleting owned source both returned ev_9fb6923102be003d29864498eb99214356644d2bda2aedb0f61a088b73b88806. The non-PE text file was actually refused as target_unavailable rather than assumed invalid_request. Named cleanup PASS. C3 remains incomplete until exact negative and final digest checks succeed. Preserve the observed non-PE refusal; add a separate PE copy with section count zero, following the pinned managedMemberComparisonCli.test.ts, requiring invalid_request and exact invalid-format path diagnostic. C4 pending. Frozen total 53/56 (94.6%).

Register only proven native matching in existing Rustify owner and source registry. Retry the changed managed fixture, lookup and affected Rustify policy gates; reuse the successful native matching and other runtime evidence from e8a1227 (their fixture bytes, launcher, provider version and runtime inputs unchanged). On this closeout branch, push schedules the targeted managed lane; manual dispatch of the same branch or main retains the full runtime regression route. This is a scoped reuse decision, not a global gate exemption. Any further shared runtime change invalidates affected receipts and requires full manual regression. No common kernel change. Queue scheduling observed effectively serial; no measured speedup claim.

#### 4C parallel checkpoint 3 — CLR portable proof and native admission

Exact candidate 769cff1: source lookup and managed 46232059888 and Rustify 46232059913 completed success. Native owner/registry admission and inherited gates passed (M5 PASS); reuse M0–M4 and unaffected runtime regression evidence from e8a1227. Native matching 6/6.

Managed job 141249828042: repeated identical member Evidence IDs and comparison mmc_eb0f5f712a918224208d24590330d02cecd6968e0dce658d6eff602925745073; unchanged 2, changed 2, added 1, removed 1, unknown 0. REA_MANAGED_PORTABLE_PASS: parent ev_2755a5cdb79b4ea3d04808592cd989341358e98f756b5dd78be35db4a5d3bb33, bundle SHA-256 61b37a1ecd293bfcc4d5bd2170ab521b962bb2a3b0dd05cc4c78eaa0afd70d06, identical inline/file views after owned source removal, non-PE target_unavailable and malformed PE invalid_request with exact section-count diagnostic, unchanged input digests, named container cleanup PASS. C0–C3 PASS; C4 pending final owner/registry gate. Frozen cumulative conditions 55/56. Register only this narrow compiled CLR scope; existing Rustify/evidence owners, no new parser or common kernel. This documentation/registry-only candidate leaves runtime fixtures, launchers and provider version unchanged; reuse prior exact evidence for unaffected lanes and observe the configured targeted push gates. Full REA remains PARTIAL; repeated-body/structural native candidates, Android JNI/mapping, desktop witness and other artifact families remain unproven.

#### 4C parallel integrated closeout

Exact integration candidate e9137fd, source/managed 46232244367 and Rustify 46232244369: all applicable jobs success; C4 PASS. Native M0–M5 6/6, managed C0–C4 5/5; cumulative frozen scopes 56/56. PR #72 merged at 997bcab28c82ea8bbd9b832a3b2547be59184bbd; compare candidate to main reports zero changed files. Post-merge source 46232630191 and Rustify 46232630141 success. No common kernel change. Entire source remains PARTIAL.

### Phase 4D — native ambiguous and stripped-build correspondence

Freeze 997bcab28c82ea8bbd9b832a3b2547be59184bbd; release 8bb01b514ac766c0c3ecc8f362bd38186eaec9c2. Re-read native-function-matching.md, nativeFunctionMatching.c, native matching service tests and report schema, MCP analyze-function detail contract. New authored ELF pair and stripped copy: no execution of target code; no provider evidence manufactured from the compiler oracle. Reuse existing Ghidra and matching lane, original fixture unchanged, both scripts run in one isolated image/container with separate MCP processes and separate verdicts. Native reconstruction regression also runs because shared launcher changed. Freeze:

| ID | Required effect | State |
| --- | --- | --- |
| D0 | Pinned release, three distinct artifact digests and actual stripped inventory at independently observed pre-strip address | UNKNOWN |
| D1 | Two renamed identical-code functions per side retained as one unresolved group, each occurrence once, no forced pairing | UNKNOWN |
| D2 | Changed renamed functions with informative actual CFG/call/string dossiers become structural unresolved candidates only; missing dossiers leave unpaired | UNKNOWN |
| D3 | Stripped unique body observed via exact range/bytes, no name-only correspondence, identical-bytes match with exact identity; input/bundle digests unchanged and cleanup | UNKNOWN |
| D4 | Scoped existing owner and registry admission, original matching and inherited reconstruction/lookup/Rustify gates | UNKNOWN |

Cumulative frozen conditions 56/61; not whole-source percentage. Stripped address is a build-time test oracle to check actual provider discovery, not a substitute for it. Structural positive proof depends on actual provider profile/facet/call coverage; if incomplete, record exact limitation rather than manufacturing a dossier or promoting ambiguity. No new kernel, generic matcher, original source identity or behavioral equivalence claim. Android JNI/mapping, other formats, managed bridges and desktop witness remain outside this slice.

#### 4D checkpoint 1 — address-space fixture repair

Run 46232909887 / matching job 141252488392 on f576e5a: original matching and portable proof reproduced, left/right actual dossiers returned CFG, call and string facets; stripped inventory selection crashed converting `EXTERNAL:0x1` to BigInt before any D0–D3 final verdict. Container absence, lookup, native reconstruction and Rustify 46232909879 passed. Cumulative 56/61; D0–D4 remain UNKNOWN. Repair only fixture address-space selection (retain strict image address checks; test external rejection) and isolate duplicate, structural and stripped assertions so one assertion failure does not suppress independent results. Keep all prior acceptance conditions, exact artifact/bundle checks, batch launcher and provider unchanged. Re-run existing matching batch and configured gates on this candidate; no admission or new runtime claim before actual results.

#### 4D checkpoint 2 — duplicate and stripped PASS; structural admission boundary

Run 46233563845 / job 141254516549, exact 0cd9b69: D0/D1/D3 PASS, 59/61 (96.7%). Duplicate group match_5c4badbbd1259db98f1dbca9f9cc02fb97d3370e6c1886edaa5ed0a62167873c contains two occurrences per side, complete observed hash a9a0a18fa300be98e4cc52b97c0831f41d41f44ed9df8d86afa0f169f43be671; stripped FUN_004011c0 discovered at pre-strip oracle address and paired via identical-bytes, match_cc88b8e3fcdbe1027bafda33772c088c87a83e17e337f36bfd29c0ef95c2fe22. Original matching, native reconstruction, lookup and container absence passed. D2 FAIL: both actual dossiers had CFG, strings and complete observed call coverage, but Ghidra returned <EXTERNAL>::puts with source default, dynamic false. Released [functionStructuralCandidate.ts](https://github.com/morluto/rea/blob/8bb01b514ac766c0c3ecc8f362bd38186eaec9c2/src/domain/native/functionStructuralCandidate.ts) rejects any unstable callee; [nativeSymbol.ts](https://github.com/morluto/rea/blob/8bb01b514ac766c0c3ecc8f362bd38186eaec9c2/src/domain/native/nativeSymbol.ts) classifies source default as generated. Preserve this exact refusal as a negative control in the next authored pair; use a real non-inlined named internal helper and a retained string for positive structural comparison. No mutation of provider output or weakening of gates. Changed fixture artifacts invalidate D0–D3 evidence for the new candidate until rechecked; historical 59/61 is not a current-candidate PASS count. D4 pending. Re-run existing batched matching and affected native/lookup/Rustify gates; no common kernel change.

#### 4D checkpoint 3 — actual ambiguous and stripped correspondence

Exact candidate 559aa44, run 46234130676 / job 141256254214: all four applicable jobs success. D0–D3 PASS. Duplicate group match_2043184ca82865c1c47b243606367a3118eaf789f5c8ff43b83b7ef7a8313cad (two occurrences per side; hash a9a0a18fa300be98e4cc52b97c0831f41d41f44ed9df8d86afa0f169f43be671). Structural group match_72a8e5280c8b9a22d3efbd70a5d37bf1615a86a142e266bb78f4af5313cfb5f7, shared structural fingerprint c714fa00f76469fa0a026d2180308cb617f5d4516ab33ac50a776fcea0f59133, distinct complete body hashes, one unresolved member per side, actual imported adf_marker and literal observed. Missing dossiers and both generated external callees correctly leave one-sided results, no forced pair. Stripped FUN_004011e0 at independently observed entry paired by identical-bytes, match_2f33267bc6af512680a6911fe40449eabf25210b1cb06df331dc2a332dd05b6a; three distinct artifact digests, unchanged inputs/bundles and named container absence verified. Original matching and native reconstruction regression PASS. Cumulative 60/61 (98.4%). Register these exact scopes at the existing owner and source record; D4 awaits final integration gates. No new provider, runtime, matcher or common kernel change. Entire REA source stays PARTIAL; remaining independent artifact families are outside the frozen 61 conditions.


#### 4D integrated closeout

Exact integration candidate 1b035e4: source intake 46234948466 four applicable jobs success and Rustify 46234948451 success. D4 PASS. PR #73 squash merged into 8585a9f; both commits share exact tree c1a299fc3ff201d96e0b776b4ce11405c62241ce. Post-merge applicable source jobs 46237122192 and Rustify 46237122071 success. Frozen historical scope 61/61 PASS, 15 registered released-provider slices, upstream disposition PARTIAL.

## Phase 5 — full REA intake handoff (owner-directed)

| Mission field | Value |
| --- | --- |
| Entry | ADF.md → AGENTS.md, MISSION.md, applicable integration/verification contracts, Skill Taster; resume this receipt and exact source registry. |
| Subject | All meaningful REA domain effects, including all remaining source/reference/guide/implementation and released catalog surfaces. |
| Current | Main 8585a9f; historical 61/61 PASS, 15 registered scoped proofs. New full-source effect denominator UNKNOWN pending deduplicated inventory; implementation and validation for new effects not started. |
| Intent | Exhaustive selective distillation, including specialized domains; retain value via existing ADF owners and optional pinned provider composition. |
| Boundary | Reuse owners and shared kernel; preserve license/provenance and provider limitations. Authorized authored/offline fixtures by default; separate host/device/account permissions. Keep source and release revisions distinct. No unsupported whole-parity or original-source-recovery claims. |
| Acceptance | Every inventoried distinct effect dispositioned as proven reused, proven integrated, or explicitly blocked/unsupported with evidence; report missing or unreviewed scope. Full verified absorption requires every applicable effect proven, not merely inventoried or implemented. Final exact candidate integration and inherited gates PASS; merge and verify applicable main regressions. |

### Full residual inventory and bulk wave

Start from the exact inventory above (9 skill files, 64 specialist guides in 14 families, 7 reference contracts, 66 top-level docs, 275 recorded advertised-tool schemas; overlapping inventories, not independent capability counts). Recheck pinned upstream 21cfc809bc9465b4c39d0f14874bdbbd58159f44 and actual released REA 6.10.1 / 8bb01b514ac766c0c3ecc8f362bd38186eaec9c2; record any newer upstream delta separately. Enumerate command registrations, actual CLI/MCP schemas, implementation and tests, including documentation outside these counts. Map exact source and effect to existing owner, distinct residual, proof and status; fold duplicated effects into one owner. Use the existing receipt and registry rather than a parallel generic ledger.

Cover Android resources/signing/mapping/JNI/Flutter/device and Harmony; Apple applications/Image4; CLR bridges/NativeAOT/Unity IL2CPP, NuGet/VSIX, Godot; ELF/PE/Mach-O and other native format metadata/diagnostics, Go/Rust/WASM, debug/unwind/initializers; JS recovery/source maps/V8/packaged JS, Python/other packaged runtimes; authorized Frida/process/browser/Electron observations; desktop capture/export/state/task/build/witness; web source/runtime/script/module/network coverage and environments; SQLite/PCAP/signals/EVM/OCI; firmware/ROM/filesystems and remaining package, model, GPU/media and artifact domains. This is a starting checklist, not a substitute for full source audit. Prioritize own-app reconstruction without omitting lower-priority distinct effects.

| Batch step | Effect |
| --- | --- |
| A | Inventory all source slices and actual release capabilities; deduplicate and freeze distinct effect IDs and required proof conditions; assign existing owners and track host requirements. |
| B | Implement all viable residual integrations and authored positive/negative fixtures before expensive runner work; group by dependency and host, preserve source identity and exact acceptance conditions. |
| C | Use one coordinated validation wave: shared pinned setup/cache per compatible environment, reused images where safe, self-hosted Linux 12-core bounded parallelism, separate per-effect verdicts and cleanup. Isolate incompatible hosts and authority scopes. Ensure explicit workflow routing for the new branch at the batch boundary; review actual job triggers. No heavy runner per micro-commit. Cheap static/preflight checks and dependency-critical gates remain in place. |
| D | Collect all independent results even when one check fails; repair in batches, rerun failed/invalidated/dependent checks, reuse unchanged exact evidence when allowed. |
| E | Register proven scopes with owners and source-intake, run combined inherited gates, integrate exact verified candidate, verify main. Report unresolved host/provider constraints explicitly. |

Progress at every material transition: historical 61/61 unchanged unless invalidated; source review reviewed/total; full-source unique effects dispositioned/total; integration implemented/applicable total; verified PASS/required proof conditions, plus FAIL, UNKNOWN, BLOCKED, reused evidence and merged state. Before the freeze display UNKNOWN denominators, never reuse 61 as a whole-source percentage. Owner requests maximum batching, no redundant heavy runner setups, no weakened proof criteria.

Resume branch: feat/rea-full-intake. Handoff only; no new feature implementation or verification wave started. Existing branch filters intentionally leave this documentation-only handoff outside automatic heavy runner work until the next session configures the consolidated batch.


### Phase 5 checkpoint 1 — exact surface inventory, first static batch candidate

Starting ADF revision 261c0df; unchanged inherited kernel and source disposition. The GitHub recursive trees for both pinned source and release are non-truncated. Trusted local Git checkout remains unavailable here (github.com DNS failure); prior exact root preflight remains historical and this checkpoint does not claim a new preflight execution. The following is a **surface census**, not semantic source review or proof. The schema files record digest projections, not the full runtime tool schemas.

| Surface | Pinned source 21cfc809 | Released source 8bb01b5 |
| --- | ---: | ---: |
| Git blobs | 9880 | 9431 |
| src/ files | 5145 | 4602 |
| tests/ files | 3238 | 3074 |
| docs/ files | 205 | 529 |
| Root skill files | 9 | 9 |
| Recorded MCP schema names | 275 | 264 |
| CLI registrar modules | 63 | 55 |
| Shared MCP names | 264 | 264 |
| Shared names with changed schema-record blob | 236 | 236 |
| Source-only MCP names | 11 | 0 |

Sources: [source tree](https://github.com/morluto/rea/tree/21cfc809bc9465b4c39d0f14874bdbbd58159f44), [release tree](https://github.com/morluto/rea/tree/8bb01b514ac766c0c3ecc8f362bd38186eaec9c2), [source CLI registrars](https://github.com/morluto/rea/blob/21cfc809bc9465b4c39d0f14874bdbbd58159f44/src/cli/cliCommandRegistrations.ts), [release CLI registrars](https://github.com/morluto/rea/blob/8bb01b514ac766c0c3ecc8f362bd38186eaec9c2/src/cli/cliCommandRegistrations.ts). The 19 MCP families are declared in the released [tool family IDs](https://github.com/morluto/rea/blob/8bb01b514ac766c0c3ecc8f362bd38186eaec9c2/src/contracts/toolFamilyIds.ts). Recorded build catalog and CLI command table are generated at build time; their source placeholders are not evidence of an actual release advertisement.

#### Exact recorded surface IDs (initial queue)

Shared MCP names (264; each occurs once in this census):
- `act_on_build_computer`, `address_name`, `address_to_file_offset`, `analyze_function`, `analyze_javascript_application`, `analyze_swift_types`, `analyze_web_bundle`, `annotate_native_function`, `audit_release_exposure`, `batch_decompile`, `binary_overview`, `binary_session`
- `build_call_path`, `build_reconstruction_obligation_ledger`, `capture_adb_screen`, `capture_browser_scenario`, `capture_electron_scenario`, `capture_native_ui_scenario`, `capture_process_scenario`, `capture_web_screenshot`, `check_build_task`, `close_binary`, `close_build_computer`, `close_frida_session`
- `close_gdb_session`, `close_rizin_debug_session`, `collect_adb_bugreport`, `comment`, `compare_application_versions`, `compare_artifacts`, `compare_bundles`, `compare_functions`, `compare_javascript_export_shapes`, `compare_managed_members`, `compare_process_captures`, `compare_source_to_bundle`
- `compare_static_and_observed_endpoints`, `compare_wasm_interfaces`, `compare_web_captures`, `compare_web_screenshots`, `correlate_static_and_runtime`, `current_address`, `current_document`, `current_procedure`, `cutter_command`, `decode_android_resources`, `decode_interface_builder`, `decode_signal_recording`
- `decompile_all`, `decompile_jeb_item`, `demangle_swift`, `discover_tools`, `discover_webmcp_tools`, `evaluate_reconstruction_coverage`, `execute_rizin_command`, `export_build_environment`, `export_environment_bundle`, `export_evidence_bundle`, `export_web_scripts`, `extract_artifact`
- `extract_firmware`, `extract_uefi_firmware`, `find_changed_behavior`, `find_xrefs_to_name`, `frida_session_status`, `gdb_console`, `gdb_session_status`, `get_call_graph`, `get_evidence_bundle`, `get_navigation_context`, `get_objc_classes`, `get_objc_protocols`
- `goto_address`, `guided_workflows`, `identify_flutter_build`, `import_evidence_bundle`, `import_managed_reconstruction`, `inline_comment`, `inspect_adb_client`, `inspect_adb_device`, `inspect_adb_display`, `inspect_adb_package`, `inspect_adb_window`, `inspect_address_context`
- `inspect_analysis_settings`, `inspect_analysis_view`, `inspect_android_class`, `inspect_android_jni_bindings`, `inspect_android_method`, `inspect_android_package`, `inspect_api_contract`, `inspect_apk_signature`, `inspect_apktool_client`, `inspect_apple_ips`, `inspect_artifact`, `inspect_asset_catalog`
- `inspect_binary_hardening`, `inspect_binary_layout`, `inspect_byte_entropy`, `inspect_dart_aot`, `inspect_desktop_application`, `inspect_devicetree`, `inspect_dwarf_units`, `inspect_electron_fuses`, `inspect_electron_page`, `inspect_elf_debug_link`, `inspect_elf_dependencies`, `inspect_elf_notes`
- `inspect_elf_unwind_ranges`, `inspect_erlang_beam`, `inspect_evm_interface`, `inspect_firmware_regions`, `inspect_go_binary`, `inspect_gpu_code_objects`, `inspect_il2cpp_metadata`, `inspect_jeb_client`, `inspect_kernel_build_config`, `inspect_kernel_module`, `inspect_keyed_archive`, `inspect_macho`
- `inspect_managed_artifact`, `inspect_managed_members`, `inspect_managed_native_boundaries`, `inspect_maven_gradle_metadata`, `inspect_model_artifact`, `inspect_native_api`, `inspect_native_data_type`, `inspect_native_dispatch_metadata`, `inspect_native_exports`, `inspect_native_initializers`, `inspect_native_instruction`, `inspect_native_load_image`
- `inspect_ntfs_journal`, `inspect_nuget_nupkg`, `inspect_packet_capture`, `inspect_packet_fields`, `inspect_pcap_capture`, `inspect_pcap_client`, `inspect_pe_certificates`, `inspect_pe_imports`, `inspect_pe_load_config`, `inspect_pe_resources`, `inspect_playwright_trace`, `inspect_plist`
- `inspect_python_pyc`, `inspect_recorded_crash`, `inspect_rust_binary`, `inspect_signal_decoders`, `inspect_signature`, `inspect_sqlite_database`, `inspect_uefi_firmware`, `inspect_uefi_nvram`, `inspect_v8_code_cache`, `inspect_wasm_artifact`, `inspect_web_event_listeners`, `inspect_web_network_capture`
- `inspect_web_page`, `inspect_windows_shortcut`, `inspect_with_objdump`, `install_adb_package`, `instrument_with_frida`, `list_adb_devices`, `list_adb_directory`, `list_adb_features`, `list_adb_packages`, `list_adb_processes`, `list_adb_services`, `list_architectures`
- `list_bookmarks`, `list_browser_targets`, `list_cutter_sessions`, `list_documents`, `list_electron_targets`, `list_frida_devices`, `list_frida_processes`, `list_javascript_runtime_targets`, `list_jeb_units`, `list_names`, `list_procedures`, `list_segments`
- `list_strings`, `list_unknowns`, `load_frida_script`, `mark_build_checkpoint`, `match_native_functions`, `measure_build_task`, `next_address`, `observe_javascript_runtime`, `observe_native_calls`, `observe_native_ui`, `observe_web_execution`, `observe_web_session`
- `open_binary`, `open_bundle_resources`, `open_jeb_project`, `prev_address`, `procedure_address`, `procedure_assembly`, `procedure_callees`, `procedure_callers`, `procedure_info`, `procedure_pseudo_code`, `procedure_references`, `project_android_application_graph`
- `project_apple_application_graph`, `project_harmony_application_graph`, `project_managed_application_graph`, `pull_adb_file`, `pull_adb_package`, `push_adb_file`, `read_adb_logcat`, `read_adb_setting`, `read_bytes`, `read_function_instructions`, `read_guidance_section`, `reconcile_javascript_runtime`
- `record_build_consent`, `record_unknown`, `recover_javascript_sources`, `reset_investigation`, `resolve_adb_packages`, `resolve_containing_procedure`, `resolve_native_call_targets`, `resume_frida_session`, `rizin_debug_command`, `rizin_debug_session_status`, `search_android_classes`, `search_bytes`
- `search_guidance`, `search_procedures`, `search_strings`, `set_address_name`, `set_addresses_names`, `set_bookmark`, `set_comment`, `set_inline_comment`, `start_adb_activity`, `start_adb_app`, `start_build_capture`, `start_build_computer`
- `start_frida_session`, `start_gdb_session`, `start_rizin_debug_session`, `stop_adb_app`, `stop_build_capture`, `trace_android_references`, `trace_application_feature`, `trace_call_path`, `trace_dylib_resolution`, `trace_feature`, `trace_javascript_semantics`, `trace_native_ui_action`
- `trace_native_values`, `trace_web_module_imports`, `trace_web_source_location`, `uninstall_adb_package`, `unload_frida_script`, `unset_bookmark`, `update_analysis_settings`, `update_unknown`, `verify_managed_native_boundaries`, `verify_reconstruction`, `verify_unknown_resolution`, `xrefs`

Source-only names (11): `define_native_data_types`, `inspect_deb_package`, `inspect_esp_nvs`, `inspect_firmware_vector_table`, `inspect_labview_artifact`, `inspect_macho_function_starts`, `inspect_oci_image_layout`, `inspect_pe_overlay`, `inspect_pe_unwind_ranges`, `inspect_vsix_package`, `inspect_yara_matches`. These require source-specific investigation and a separately pinned executable route; never report the 6.10.1 release as supporting them.

Shared names with different recorded schema blobs (236): `act_on_build_computer`, `address_name`, `address_to_file_offset`, `analyze_function`, `analyze_javascript_application`, `analyze_swift_types`, `analyze_web_bundle`, `annotate_native_function`, `audit_release_exposure`, `batch_decompile`, `binary_overview`, `build_call_path`, `build_reconstruction_obligation_ledger`, `capture_adb_screen`, `capture_browser_scenario`, `capture_electron_scenario`, `capture_native_ui_scenario`, `capture_process_scenario`, `capture_web_screenshot`, `check_build_task`, `close_binary`, `collect_adb_bugreport`, `comment`, `compare_application_versions`, `compare_artifacts`, `compare_bundles`, `compare_functions`, `compare_javascript_export_shapes`, `compare_managed_members`, `compare_process_captures`, `compare_source_to_bundle`, `compare_static_and_observed_endpoints`, `compare_wasm_interfaces`, `compare_web_captures`, `compare_web_screenshots`, `correlate_static_and_runtime`, `current_address`, `current_document`, `current_procedure`, `cutter_command`, `decode_android_resources`, `decode_interface_builder`, `decode_signal_recording`, `decompile_all`, `decompile_jeb_item`, `demangle_swift`, `discover_tools`, `discover_webmcp_tools`, `execute_rizin_command`, `export_web_scripts`, `extract_artifact`, `extract_firmware`, `extract_uefi_firmware`, `find_changed_behavior`, `find_xrefs_to_name`, `frida_session_status`, `gdb_console`, `get_call_graph`, `get_evidence_bundle`, `get_objc_classes`, `get_objc_protocols`, `goto_address`, `guided_workflows`, `identify_flutter_build`, `import_managed_reconstruction`, `inline_comment`, `inspect_adb_client`, `inspect_adb_device`, `inspect_adb_display`, `inspect_adb_package`, `inspect_adb_window`, `inspect_analysis_settings`, `inspect_analysis_view`, `inspect_android_class`, `inspect_android_jni_bindings`, `inspect_android_method`, `inspect_android_package`, `inspect_api_contract`, `inspect_apk_signature`, `inspect_apktool_client`, `inspect_apple_ips`, `inspect_artifact`, `inspect_asset_catalog`, `inspect_binary_hardening`, `inspect_binary_layout`, `inspect_byte_entropy`, `inspect_dart_aot`, `inspect_desktop_application`, `inspect_devicetree`, `inspect_dwarf_units`, `inspect_electron_fuses`, `inspect_electron_page`, `inspect_elf_debug_link`, `inspect_elf_dependencies`, `inspect_elf_notes`, `inspect_elf_unwind_ranges`, `inspect_erlang_beam`, `inspect_evm_interface`, `inspect_firmware_regions`, `inspect_go_binary`, `inspect_gpu_code_objects`, `inspect_il2cpp_metadata`, `inspect_jeb_client`, `inspect_kernel_build_config`, `inspect_kernel_module`, `inspect_keyed_archive`, `inspect_macho`, `inspect_managed_artifact`, `inspect_managed_members`, `inspect_managed_native_boundaries`, `inspect_maven_gradle_metadata`, `inspect_model_artifact`, `inspect_native_api`, `inspect_native_data_type`, `inspect_native_dispatch_metadata`, `inspect_native_exports`, `inspect_native_initializers`, `inspect_native_instruction`, `inspect_native_load_image`, `inspect_ntfs_journal`, `inspect_nuget_nupkg`, `inspect_packet_capture`, `inspect_packet_fields`, `inspect_pcap_capture`, `inspect_pcap_client`, `inspect_pe_certificates`, `inspect_pe_imports`, `inspect_pe_load_config`, `inspect_pe_resources`, `inspect_playwright_trace`, `inspect_plist`, `inspect_python_pyc`, `inspect_recorded_crash`, `inspect_rust_binary`, `inspect_signal_decoders`, `inspect_signature`, `inspect_sqlite_database`, `inspect_uefi_firmware`, `inspect_uefi_nvram`, `inspect_v8_code_cache`, `inspect_wasm_artifact`, `inspect_web_event_listeners`, `inspect_web_network_capture`, `inspect_web_page`, `inspect_windows_shortcut`, `inspect_with_objdump`, `install_adb_package`, `instrument_with_frida`, `list_adb_devices`, `list_adb_directory`, `list_adb_features`, `list_adb_packages`, `list_adb_processes`, `list_adb_services`, `list_architectures`, `list_bookmarks`, `list_browser_targets`, `list_documents`, `list_electron_targets`, `list_frida_devices`, `list_frida_processes`, `list_javascript_runtime_targets`, `list_jeb_units`, `list_names`, `list_procedures`, `list_segments`, `list_strings`, `list_unknowns`, `load_frida_script`, `match_native_functions`, `next_address`, `observe_javascript_runtime`, `observe_native_calls`, `observe_native_ui`, `observe_web_execution`, `observe_web_session`, `open_binary`, `open_jeb_project`, `prev_address`, `procedure_address`, `procedure_assembly`, `procedure_callees`, `procedure_callers`, `procedure_info`, `procedure_pseudo_code`, `procedure_references`, `project_android_application_graph`, `project_apple_application_graph`, `project_harmony_application_graph`, `project_managed_application_graph`, `pull_adb_file`, `pull_adb_package`, `push_adb_file`, `read_adb_logcat`, `read_adb_setting`, `read_bytes`, `read_function_instructions`, `read_guidance_section`, `reconcile_javascript_runtime`, `recover_javascript_sources`, `resolve_adb_packages`, `resolve_containing_procedure`, `resolve_native_call_targets`, `rizin_debug_command`, `search_android_classes`, `search_bytes`, `search_guidance`, `search_procedures`, `search_strings`, `set_address_name`, `set_addresses_names`, `set_bookmark`, `set_comment`, `set_inline_comment`, `start_adb_activity`, `start_adb_app`, `start_build_computer`, `start_frida_session`, `stop_adb_app`, `trace_android_references`, `trace_application_feature`, `trace_call_path`, `trace_dylib_resolution`, `trace_feature`, `trace_javascript_semantics`, `trace_native_ui_action`, `trace_native_values`, `trace_web_module_imports`, `trace_web_source_location`, `uninstall_adb_package`, `unset_bookmark`, `update_analysis_settings`, `update_unknown`, `verify_managed_native_boundaries`, `verify_reconstruction`, `xrefs`. Equal blob identity only establishes equality of this recorded projection, not implementation equality.

Released CLI registrar IDs (55): `setup`, `coreAnalysis`, `reverseEngineering`, `cutter`, `utility`, `binaryDiagnostics`, `wasm`, `apkSignature`, `capture`, `signal`, `evm`, `desktopApplication`, `releaseExposure`, `go`, `il2cpp`, `model`, `gpu`, `rust`, `pythonPyc`, `nugetNupkg`, `erlang`, `v8CodeCache`, `mavenGradleMetadata`, `sqlite`, `artifact`, `managed`, `firmware`, `uefi`, `android`, `pcap`, `flutter`, `frida`, `apktool`, `jeb`, `adb`, `browser`, `webRuntime`, `webNetworkCapture`, `advancedBrowser`, `browserScenario`, `electron`, `javaScriptRuntimeObservation`, `guidance`, `guidedWorkflow`, `analysisView`, `evidence`, `environment`, `process`, `desktopCapture`, `javaScriptRecovery`, `webScript`, `webModule`, `webSourceLocation`, `application`, `nativeFunctionMatching`.

Source-only CLI registrar IDs (8): `userConfig`, `labview`, `debPackage`, `vsixPackage`, `ociImageLayout`, `yara`, `sourceToBundle`, `staticObservedEndpoints`. CLI-only commands and multi-effect commands still require contract/implementation review. A registrar is not an independent effect.

#### Deduplication and residual queue

| Surface | Proposed existing owner | Required reconciliation |
| --- | --- | --- |
| Generic mission, guidance, unknown ledger, reconstruction closure, setup/configuration | ADF mission/composition/integration/verification and existing Skill Taster | Map each distinct policy or effect; REA-specific evidence operations may remain provider-owned. No duplicate kernel. |
| Native sessions, navigation, static functions, matching and binary layout | Rustify authorized artifact reconstruction + optional REA provider | Keep historical ELF and correspondence proofs; separate mutation, additional formats, provider-specific semantics, and uncovered native diagnostics. |
| Application graphs, Android, Apple, Harmony, JS, CLR, packaged runtime and feature traces | Rustify existing inspection and reconstruction route | Compare actual input/output contracts against 15 registered scopes; related tool names alone do not prove reuse. |
| Process, browser, Electron, desktop, device, debugging and witness | Existing authority, runtime observation and evidence owners; optional provider | Distinguish offline evidence from authorized live effects; host/device/platform availability separate. |
| Artifact, firmware, package, DB, PCAP, WASM, language and other static formats | Rustify artifact inspection; original optional provider | Separate format-specific observations and error/coverage contracts; avoid duplicating generic artifact identity/evidence rules. |
| Evidence delivery, bundle/view, environment, comparison and reconstruction | Existing evidence, Rustify oracle/gate, environment proof | Reuse exact historical proof only for its observed producer, input and scope; test distinct consumer behavior. |

This queue preserves all recorded names, including those already partially covered. It deliberately leaves full effect/verification denominators UNKNOWN until the CLI/MCP operations, their sub-effects, non-catalog workflows, source contracts, actual release catalog and existing owners are reconciled. No count of files, registrars or tools is a count of unique effects.

#### Initial offline static candidate (not admission)

Reviewed released CLI registrars and acceptance tests for SQLite, Python pyc, Maven/Gradle metadata and NuGet; reviewed SQLite and pyc result schema and NuGet result schema. Candidate [fixture](fixtures/rea-phase5-static-proof.mjs) uses existing optional REA provider and the existing Rustify artifact/evidence owner. It generates owned artifacts offline; no original targets, package installation or runtime execution of inspected artifacts. The NuGet DLL member is a deliberate inert placeholder; claim concerns archive metadata only. The selected CPython version is the actual fixture compiler; only its supported magic and observed output are asserted. Scope excludes SQLite live/WAL, Python execution/decompilation and full marshal/profile coverage, Gradle variants, NuGet package restore and unreviewed tool sub-effects.

| ID | Selected effect and frozen proof for this candidate | State |
| --- | --- | --- |
| S5-sqlite | Schema inventory, exact ordered page including 64-bit integer and blob; missing table selection refusal; input digest unchanged. | 0/3; authored |
| S5-pyc | Compiler-produced hash-based pyc, nested code and literal; truncated-header refusal; input digest unchanged. | 0/3; authored |
| S5-maven | POM coordinates and declared dependency; malformed XML refusal with exact snapshot digest; input digest unchanged. | 0/3; authored |
| S5-nuget | Package identity, dependency and lib member; non-ZIP invalid-format refusal; input digest unchanged. | 0/3; authored |
| S5-batch.cleanup | Owned temporary directory removed after independent per-condition results. | 0/1; authored |

Local candidate proof count 0/13. Separate version, image/lock identity, container absence, direct/composed owner admission and inherited gates remain required before recording a scoped PASS; not yet scheduled. Fixture must be run with the pinned provider and Node 24.22.1 plus Python 3 in the disposable image, with no host mounts, no network at runtime and bounded resources. Preserve exact typed failures. Continue implementing remaining compatible effects and only enable the coordinated runner path at the batch boundary. The fixture is a test-only candidate; it is not a new reusable parser or generic test framework.

Progress: historical 61/61 PASS; exact recorded MCP surface census 275/275 names enumerated, CLI registrar census 63/63; semantic disposition and full required proof denominators UNKNOWN; 4 new bounded fixture candidates authored, 0/13 candidate runtime conditions verified. No heavy runner dispatched. No source registry admission, common kernel change or main merge.


#### Phase 5 continuation — static batch expansion

Four additional bounded, release-backed offline effects authored in the existing static fixture, no provider installation or common kernel changes.

| Candidate | Positive oracle | Negative oracle | Integrity |
| --- | --- | --- | --- |
| S5-beam | Authored inert IFF chunks, exact atoms/export/import/lambda rows, Code header and chunk digest | Atom budget refusal (resource_constraint) | Exact input hash |
| S5-v8 | Owned Node-generated cache and synthetic narrow layout; header and payload identity, observed marker byte range | Foreign magic (unsupported_target), snapshot digest | Both inputs unchanged |
| S5-kconfig | Raw owned image, banner and exact selected gzip IKCFG entry, config digest | Malformed config is reported as malformed rather than absent | Both inputs unchanged |
| S5-dtb | Authored FDT v17 tree, model, paths, counts and empty reservations | Node budget refusal (resource_constraint) | Exact input hash |

Sources: released contracts and acceptance tests at 8bb01b514ac766c0c3ecc8f362bd38186eaec9c2: erlang/beamToolContracts.ts, v8/v8CodeCacheToolContracts.ts, native/binaryDiagnosticsToolContracts.ts, tests/acceptance/{erlangBeamCli,v8CodeCacheCli,kernelBuildConfigCli,devicetreeCli}.test.ts; corresponding domain schemas and fixture layouts. No claim of runtime BEAM execution, V8 decompilation, actual kernel configuration or hardware observation. No unrelated runtime installation.

Reviewed the canonical released contract manifest: 51 disjoint catalog groups, plus 2 browser subsets (not extra groups). CLI manifest maps 55 released registrars to setup and 19 families. This is a structural ownership anchor, not a semantic denominator. Additional reviewed contracts (Go, WASM, EVM, PCAP) remain queued: producer scope, optional host capability, summary/complete delivery and budgets are independent. Do not treat shared descriptions as proof of equivalent effects.

Progress: historical 61/61 PASS; 275/275 MCP names and 63/63 registrar names inventoried; static candidates 8, candidate runtime conditions 0/25 (24 slice conditions + one cleanup). JavaScript syntax checked by parsing fixture body only; actual Node execution and runtime results pending. Full semantic denominator and admission still unknown; no runner or merge.


#### Phase 5 — native metadata and numerical inspection batch

The existing Rustify artifact/inspection and evidence route remains the proposed owner; these four narrow source effects are not claimed as covered by historical ELF function matching or Rust dependency metadata. No new parser or common kernel change.

| Candidate | Positive oracle | Negative / boundary oracle | Integrity |
| --- | --- | --- | --- |
| S5-elf-notes | ELF64 PT_NOTE GNU build ID, descriptor range and digest | Truncated ELF invalid_request | Both files unchanged |
| S5-go | Sectionless ELF inline Go build provenance, exact module/version/setting and source range | Metadata absent remains unknown, not non-Go | Both files unchanged |
| S5-pe-imports | PE32+ DLL, named import/hint and ordinal, no delay imports | Invalid MZ refuses | Both files unchanged |
| S5-entropy | Known low/high byte distributions, adjacent runs, window and file-wide identity | Invalid non-power-of-two block size | Input unchanged |

Reviewed released 8bb01b514ac766c0c3ecc8f362bd38186eaec9c2 schemas in src/domain/{go/goBinary,native/elfNotes,native/peImports,native/byteEntropy}.ts, public CLI registration, corresponding acceptance tests and fixture shapes. Authored inert metadata carriers; no target execution or third-party input. Existing provider reused rather than copying implementation. Bounds exclude other native formats, Go string inference, PE delay-load variants, and additional metadata/evidence sub-effects. Entropy is a numerical observation, not an encryption or packing verdict.

Progress: historical 61/61 PASS, 275/275 MCP names, 63/63 registrars; 12 static candidates authored, runtime conditions 0/37 (36 slice checks plus cleanup). Syntax parse only; no runner dispatch or admission. Semantic full-effect denominator remains UNKNOWN. Keep the single heavy proof wave deferred.


#### Phase 5 — source-only residuals and coordinated static execution candidate

All 11 source-only MCP names now have a contract-level review at pinned HEAD 21cfc809bc9465b4c39d0f14874bdbbd58159f44. This is not implementation/parity review. Existing artifact or native owner is proposed; no generic kernel changes or copies of the external implementation. Every row remains BLOCKED for executable proof by the lack of a separately pinned source-build route; REA 6.10.1 cannot discharge these claims.

| Source operation | Distinct residual behavior / boundary | Proposed owner |
| --- | --- | --- |
| define_native_data_types | Atomic additive caller-defined C layout in analysis DB; duplicate type refusal, readback and annotation use; executable unchanged; persistence depends on session mode | Native session/metadata |
| inspect_deb_package | ar/tar control and payload inventory, dependency relations, supported codecs and md5 path cross-check; no install or signature proof | Artifact |
| inspect_vsix_package | dual manifest identity, activation and entrypoint/member agreement, capability and binary inventory; no install/signature verification | Artifact |
| inspect_oci_image_layout | Local index/config/layer graph, size and streamed digest findings, missing/unreferenced blobs; directory only, no execution/registry | Artifact |
| inspect_labview_artifact | RSRC block/section inventory, version and decoded byte counts; missing diagram/panel heaps are limitations | Artifact |
| inspect_yara_matches | Caller-owned rules and local sample, identities, bounded match observations and rule compilation failures; caller-selected engine | Artifact |
| inspect_esp_nvs | ESP-IDF v1/v2 partition format, CRCs, namespaces and typed entries, damaged/encrypted page flags; no decryption | Native metadata |
| inspect_firmware_vector_table | Explicit architecture/base/offset, exception/IRQ slots, shared-handler and anomaly inventory, optional caller SVD names | Native metadata |
| inspect_macho_function_starts | LC_FUNCTION_STARTS and LC_DATA_IN_CODE, selected slice, bounded paging and malformed range limitations | Native metadata |
| inspect_pe_overlay | File end from declared headers/sections, certificate separation, range hashes and sampled entropy; no packer attribution | Native metadata |
| inspect_pe_unwind_ranges | x64 exception-directory function ranges and chained fragment relationships; missing leaf coverage remains unknown | Native metadata |

Source locations: src/contracts/officialToolContracts.ts, native/binaryDiagnosticsToolContracts.ts, deb/debPackageToolContracts.ts, vsix/vsixPackageToolContracts.ts, oci/ociImageLayoutToolContracts.ts, labview/labviewToolContracts.ts, yara/yaraToolContracts.ts. Exact source profile, licenses, build dependency lock, and actual executable catalog are required before source-specific tests. No claim that these tools are newly implemented here.

The [static launcher candidate](fixtures/rea-phase5-static-proof.sh) stages the 12 released offline slices in one disposable Node 24.22.1 image, provider pinned 6.10.1, records package lock hash and image ID, no host mounts or runtime network, read-only, 12-core ceiling and named container cleanup. It is intentionally not wired to a workflow yet. Full static invocation selects all twelve; targeted rerun can select exact comma-separated slice IDs through ADF_REA_PHASE5_SLICES, recomputing only their required conditions plus cleanup. Missing or duplicate condition IDs cannot pass; setup failures retain UNKNOWN. A failed slice requires its full three-condition recheck; no unproved condition is carried as PASS. Actual runner and composed owner gates still pending.

Current state: 12 released static candidates, 0/37 runtime checks; 11/11 source-only MCP contracts read, 0/11 source-only operations runtime proven; historical 61/61 PASS. Full semantic review, source-specific build route, remaining static/live effects, coordinated workflow and final admission remain open. No runner dispatched.


## Distillation accounting correction — 2026-11-29

Audit: compare 5033f324b67631fe878c014fb787fe3865041fd9..5b1cf224638fec032cff9c36137ec91d7b8e22d1: 56 commits, 3,676 added lines; 2,293 test/fixture lines, 427 CI lines, 955 documentation/registry lines, one capability-index line. No new ADF Atom, Molecule, Preset or production Rustify code; 61 historical provider/composed fixture checks are preserved as scoped observations, not original reasoning parity. Reclassify the 15 released-provider history entries as provider_proofs; source review remains PARTIAL. Stop expanding provider-only Phase 5 tests pending source-linked reasoning/decision/connection reconciliation. The new Skill Taster boundary requires ADF-owned reasoning without upstream skill/orchestrator, explicit external dependency justification, and actual paired effect coverage before absorption admission. Existing provider evidence is usable only within its exact established scope. This correction does not establish any new REA reasoning parity or invalidate actual historical scoped execution results.


Phase 5 handoff superseded: freeze provider-only expansion; resume the source-linked reasoning/decision/composition reconciliation under the new Skill Taster boundary at main 23ec8b554605ebfa5f3135afe6a5000e9e055378. Existing 0/37 unexecuted provider tests remain separate candidates. No new provider test wave or distillation admission until the appropriate owner and proof obligations are established.

## Source-free re-intake — first candidate

Approved starting kernel: `e2fc7aab7171c9a30684f890bc6ccbd2796bed14`. The prior 61 scoped checks and 15 provider proofs remain historical provider evidence, not an absorption denominator. Source release guide pinned at `8bb01b514ac766c0c3ecc8f362bd38186eaec9c2`, specifically complete byte correspondence after name pairing. Deliberate re-intake requested. The current canonical source record was read: PARTIAL, 15 provider proofs, no REA distilled claim. Current trusted-checkout preflight could not be executed (GitHub DNS unavailable in local runtime); historical lookup is not a new preflight. Keep candidate only.

Taster frozen slice: B1 complete same-architecture same-range-shape byte fingerprint, unique across both supplied unmatched sets; B2 nonunique cross-side fingerprints stay unresolved with every occurrence preserved; B3 incomplete/unknown or nonmatching observations stay one-sided, not addition/removal or equivalence. Full artifact acquisition, name matching, context authentication, structural fingerprints, budget/cancellation and other upstream guide effects remain residual. Compared existing Rustify finite oracle and keyed-row verifier: neither implements nonunique correspondence of independently keyed occurrences. This is a narrow distinct decision primitive under Rustify, not a new preset or provider wrapper. Retain REA historical observation routes; Disher retirement stays deferred until consumer migration and proof. Cooker uses existing observation/decision/verification owners; no new saved composition required for this single direct effect.

Local candidate execution, Python 3.13.5: 7/7 in 0.023 s on actual authored ELF object files via cc/nm/readelf/objcopy and finite negative controls; no source skill, REA runtime, Node, Ghidra, install or target execution. Candidate blob `63ce91b938d6eba33c487ec2e59c4390ce54fd8d`; test blob `57cbee5f7e60f471f74de4a1a607504475c91780`. Actual local candidate results only; no original execution on identical fixtures or independent agent trial. Inspector admission: B1–B3 candidate-side observations PASS, paired source equivalence UNKNOWN; natural activation UNKNOWN. Full source coverage and current preflight remain unresolved. No distilled registry mutation. Batch the new candidate tests into the existing source-intake PR workflow; preserve existing gates, do not add a runner or kernel. Python stdlib is a scoped development-analysis choice, not a native runtime migration.


## Source-free REA re-intake roadmap — 2026-11-29

Mission: preserve transferable REA decisions, operations and meaningful compositions in their canonical ADF owners. Reuse proven equivalents; strengthen missing conditions; add an atom only for a distinct missing effect; preserve a preset only when a reusable connection adds value. REA is an original comparison arm or explicitly justified temporary observation provider, not the ADF decision/orchestration runtime. Existing specialist engines and native tools may remain where genuinely needed; keep their exact boundary, alternatives and cost visible. Do not retire a provider until retained consumer behavior and migration are proven.

Baseline: ADF main `e2fc7aab7171c9a30684f890bc6ccbd2796bed14`; REA skill/reference pin `21cfc809bc9465b4c39d0f14874bdbbd58159f44`; historical release proof pin `8bb01b514ac766c0c3ecc8f362bd38186eaec9c2`. Review scope starts with the 9 skill paths, 64 guide paths, 7 reference contracts and top-level documents enumerated above. Extend to consequential source modules and registered operations as observed. Paths/headings inspected are inventory, not completed semantic review; exact source effect denominator remains UNKNOWN until mapped. Keep this receipt and source-intake.json as existing owners, not another registry.

| Wave | Source effect neighborhood | Existing owner / candidate direction | State |
| --- | --- | --- | --- |
| P0 | Target selection, tool discovery, capability limits, deadlines and recovery | Mission, composition, Integration, Feedback; strengthen only missing routing distinctions | OPEN |
| P1 | Evidence identity, bounded views, paging, integrity, comparison and reconstruction obligations | Verification, subject observation, page-trace, keyed-rows, Rustify gate | OPEN |
| P2 | Native ELF/PE/Mach-O, symbols, byte ranges, matching, CFG/calls, debug and dependency metadata | Rustify; reuse tool observations, implement missing independent decision/normalization primitives | ACTIVE |
| P3 | Managed CLR/NativeAOT, member comparison, native bridge, Go/Rust and language metadata | Rustify, existing typed comparison and artifact owners | OPEN |
| P4 | JS/Electron, ASAR, module graph, source recovery, version/shape/route and static-runtime reconciliation | Rustify existing JS graph/IR and subject observation; residual artifact operations only | OPEN |
| P5 | Android APK/resources/signing/mapping/JNI/Flutter/device and Harmony | Artifact inventory, static graph and scoped runtime; keep device authority separate | OPEN |
| P6 | Apple resource and application bundles, packages/archives, OCI and other packaging | Existing inventory/identity; use native format tools, normalize only missing decisions | OPEN |
| P7 | Firmware, ROM, game/media/model artifacts and embedded formats | Existing bounded artifact inspection; validate layout/provenance; no target execution by default | OPEN |
| P8 | SQLite, recorded packets/signals, EVM and WASM | Existing data reconciliation and observation; retain decoder limits; read-only fixture comparisons | OPEN |
| P9 | Native/process/Frida, browser/Electron and recorded runtime scenarios | Existing provider proof, browser runtime proof, finite oracle and cleanup contracts | OPEN |
| P10 | Web API/HAR reconstruction, state/write evidence, coverage and environment export/witness | Existing observation/verification; evaluate distinct stateful reconstruction connection | OPEN |
| P11 | Desktop environment build, task/seed/checks, export/witness and measured performance | Tzaim, Rustify, verification-provider-proof and measured-improvement; retain a distinct preset only if warranted | OPEN |

Order: start P2 because of the current candidate and own-app reconstruction value, then P0/P1 to remove shared routing/evidence dependence, then P4/P3, P5–P11 in parallel where independent. This is a 12-wave work breakdown, not equal-weight effort or source effect coverage. A wave closes only when its exact effect inventory and all applicable admission/residual dispositions are established; record reproduction separately from review closure. Never count source-provider invocations or authored test counts as absorbed effects.

Checkpoint at `21159f6fd22195d426399ccfaa72e5e16e05563f`: P2 candidate B1–B3 implemented, 7/7 candidate tests and existing lookup/admission/parity verifier regression PASS on group runner 46247916190/job 141299176084. Exact REA preflight skipped by PR condition, original paired proof UNKNOWN. Registry: PARTIAL, 1/9 exact skill paths recorded covered, 15 historical provider proofs, 0 admitted REA effects. Waves closed 0/12, one active. Candidate-effect implementation 3/3 for the frozen body slice, paired and admitted 0/3 pending. All other wave effect totals unknown.

Next batch: reuse the existing isolated native matching lane to emit real original observations and exact projected original relations from the authored duplicate/differing-body and stripped fixtures. Compare on the host using the actual ADF atom with no REA access or original verdict in its input. Three cases: complete duplicate/rename/difference projection, missing body observations, and complete stripped rename. Check no opposite-side name and preserve whole relations. Run existing preflight with authorized bounded reopen of the exact release guide and unchanged historical source checks. Source engine runs only in the original arm; no new production dependencies. Retain existing historical tests and teardown. Results and admission remain UNKNOWN until actual runner completion; any failure routes to the responsible owner, not weaker acceptance.

Disher: keep historical provider evidence and active paths; map actual callers and remove redundant REA paths only after source-free replacement and consumer proof. Inspector: candidate-side unit results are not natural activation or paired semantic grading; run actual isolated independent routing trials before claiming preserved reasoning/composition. No new global pipeline, registry, or scheduler.


### P2 checkpoint — native owner replacement and direct ELF observation

At exact parent 94e3d99b1838b8cc40f9fcab3fed90c4ea3bf84f, group runner 46248259862/job 141300267159: exact bounded source preflight PASS, original matching and ambiguity batch both exit 0, container absence, actual paired B1–B3 relations match on three cases (complete duplicate/difference/rename projection, missing observations, stripped complete rename). Historical Python candidate 7/7 and paired 3/3 preserve evidence. No new admitted registry claim.

Current user intent: remove REA runtime dependence, native Rust where suitable. Freeze native replacement B1–B3 with same accepted behavior; exact byte comparison is stronger than digest equality for collision case, intentional difference to document. Add bounded E1 direct ordinary ELF64 x86-64 function symbol and raw file-body observations from exact local bytes; E2 use existing native body matcher to compare selected functions on the same compiled unstripped originals, without REA observations in candidate arm. Source guide requires exact observed ranges and bytes; direct file storage is not Ghidra memory equivalence outside the selected fixture. Existing source inventory is shallow tree/lexical, not this binary observation; existing oracle compares execution, not body correspondence. Reuse Rustify engine as owner. Native Rust module uses std only, no Cargo dependency/lock change. Replace unmerged Python production candidate rather than creating a parallel canonical comparator; historical tested blobs remain in Git. New Rust fixture transport is test-only, not an agent or production CLI.

Batch existing runner: native atom unit checks, original REA comparison on identical selected observed inputs, additional independent direct file arm on the unstripped pair with exact source result and digest stability, inherited Rust fmt/lock/Clippy/test/build. Only original arm uses Node/REA/Ghidra. Stripped function discovery, symbol origin/name matching, structural candidates, broader format and relocation handling remain unresolved. Do not claim native replacement or E1/E2 PASS until runner completes; no production dependency retirement or registry admission yet. Local Rust compiler unavailable and GitHub DNS blocked in local runtime, so native validation is runner-owned. No common kernel change or speculative preset; Cooker uses the direct library handoff. Disher preserves historical observations and any still-required specialist routes. Wave P2 remains active.

## Main consolidation

Historical provider-only Phase 5 inventory, 0/37 runtime-check candidates and the 4D closeout are preserved from `ceb05da3e01b3ffe9c2c2b45303c5be9ef59eb23`; the source-free candidate code and scoped evidence are preserved from `3149d3fec48ddcf1c16142cf61a0ce5ae0c0de8d`. Native ambiguity branch `1b035e457498bb43fdcb88dafb55d451e6e7e59d` was already squash-integrated; retain its provider evidence and later accounting correction, not a new absorption claim. No source-free admission, runtime retirement, or combined-head proof claimed. The original candidate PR run 46249233648 passed the scoped source-free unit and native matching jobs; combined-head regression remains pending.
