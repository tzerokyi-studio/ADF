# Consolidation wave 2 — independent component recovery

> **Historical receipt.** Historical wave-2 receipt. Its failure observations and exact source refs are retained; the old task queue is not current. Consult [adapter status](../README.md) and [later intake checkpoint](../../design/INTAKE.md#main-source-consolidation-checkpoint--distillations-051058) for subsequent work.

Base 6512d3ba3d5adb69e88d60644ab4a47023934f65. This is a selective intake, not a whole-branch merge; source branches and their history remain available. Recover independent components from #4 progress action, #5 platform folder service, #7 dense list/overlay/edge navigation, #8 disc visuals, #12 navigation/slider/viewport/bus/resize work/resize probe and runtime evidence checks, #13 reporting progress/ring/caption, #14 split-flap clock. Keep main's latest quiet controls, file targets, elevation and motion. No reference gallery shell or core. Preserve full original source tests in imported files; normalize obsolete egui Id APIs where found. No new third-party dependencies (platform crate uses std only). Existing audit rules stay unchanged. No blanket approval of all old PRs.

Exact input refs:
- #4: adffdde008d509a7177cb7f9f9bb02c6cf31c5a2
- #5: 18cd467e153cb39187483e44f49c613132cde345
- #7: d2bf7dc61098f675760505cd16fb8dc8bfd5f424
- #8: 26fec0e15efb4934742d1cbe4802638a0ef9d971
- #12: db46d38cbd808fac7c0833af3635e03caf613246
- #13: 6a453a9d9e1dcaa0a82e3f796ea04c5ed1ba58fe
- #14: c50fa88155a0ce2958e76f5d1736f0c32150951a
- #16: dda652d1977e70b36dddaa63ec817f875959338e

The #16 revisions to progress, flip clock, tactile gestures, completion, scroll and sidebar composition still require semantic reconciliation with main. The #9 bare action and #10/#11 shared components/native lint still need owner/token reconciliation and evidence. #12/#13 shared flat/controls/optical/chrome and rulepack changes, older optional examples, and unmerged compatibility pieces remain open. Keep original PRs for the remaining work; no fake merge ancestry.

Format and native gate before promotion. Native desktop, Windows and consumer validation separate.

Failure evidence: 45951164275 — COMPILE/CLIPPY, three legacy Context::run test calls and one collapsible resize probe branch. Migrate to egui 0.37 run_ui, preserve assertions and add existing native-feedback fixture tests to the Python gate. Exact revalidation required.

Failure evidence: 45951342363 — Python 13/13 passed, fmt passed; Clippy rejected constant chunks_exact in ring chart test. Replace with as_chunks. Also adopt #13's existing shared capsule renderer for legacy optical progress and the value-slider rail; preserve the host APIs and color roles, eliminate separate under-rounded fill construction. No new heuristic or rule ID; UI029 remains elevation in main. Painted appearance changes deliberately from the legacy split-color mesh to the independent track/fill capsule contract; desktop acceptance pending. Re-run all native gates.

Failure evidence: 45951493226 — strict Clippy passed, 67 UI tests passed and four headless tests panicked on intentionally unapplied texture deltas. Preserve render/geometry assertions; explicitly clear only the headless test texture output, as the existing flat test does. Real renderer texture handling unchanged.
