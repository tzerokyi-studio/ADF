# Distillation 044 — recover existing component and reuse exact evidence

Base ADF: b92821b1da2a6eeb0d5ab3b205fe5216531903ed. Bounded exit: establish the missing dropdown source and its actual historical verification, reconcile the existing intake map, and avoid reimplementing an existing effect. Owner allows example presets to remain deferred; no branch merge or source import required.

## Source recovery

Tzaim main remains 4e0b315. Wave 2 is eight commits ahead of d6dd9d9; the main tree includes dense list, edge navigation, dismissible overlay, flip clock, ring chart, bus diagram, progress/action, value slider, viewport, paper and disc visuals. Both older gallery branches still diverge from current main: PR #10 (51 ahead, 47 behind), PR #11 (65 ahead, 38 behind), according to the GitHub comparisons from current main. Twelve PRs remain open at inspection; the original 19-PR census was historical. Open PR status alone is not evidence that a feature is absent from main.

Both #10 head and #11 head retain the following identical Git blobs, absent under these paths in main:

| Path under src/components/ | Blob |
| --- | --- |
| dropdown_menu.rs | 87e44e39c6a225613e0a5f7bdb1083c56412c04d |
| nav_heading_menu.rs | 9de1aac7266edf6aa6432b3cbf4b4bea9c5b27d8 |
| feedback_theme.rs | 1facc4bcb95c6646e4c32e78c5c93d60ce05d617 |

Cargo.toml, Cargo.lock and components/mod.rs differ between the two heads. Identical component bytes do not establish compatible compilation, policy, or behavior across the diverged trees. DropdownMenu is an action-only wrapper around NavHeadingMenu; explicit connected width is opt-in, default action menu uses a 200pt minimum. The original first-open test constructs one egui frame with connected_width(190.0) and checks left edge, bottom-to-top gap and width within 2pt. It is not a proof of the stricter portable seam predicate, default trigger width, selected-row scroll reveal, upward placement, actual rendered pixels, or all input modes. The source cites prior UI reference and upstream UI reference; rights/provenance still require review before copying.

## Actual observed CI and disposition

| Revision | Trusted GitHub run/job observations | Disposition |
| --- | --- | --- |
| #10 81acc829 | 44730896791, native job 136270062026, exact TZ_REVISION and TZ_NATIVE_PASS markers; 21+54+9 library test results passed; named attached_menu_aligns_on_the_first_open_frame test explicitly OK. | Recover this historical component test reference, not current main acceptance. |
| #11 905e626 | 45325443904, native job 138214062316 fails with deprecated egui APIs, unused imports and other lint errors; ui-contract job 138214062708 reports 67 passed, 5 failed in one suite. | Do not promote or transfer #10's verdict to #11, even though the three component blobs match. |
| main 4e0b315 | 45951584040, native job 140348435392, exact markers, 3+71+14 Rust tests and 13 Python tests passed. | Already replayed in [distillation 001](002-ci-evidence-distillation.md) with six scoped PASS gates. Reuse that receipt rather than build another verifier or rerun identical historical replay. |

The main approved CI contract is not the approval contract for either historical branch. Branch logs were inspected, not submitted to the existing exact-main interpreter under a substituted contract. Desktop acceptance remains NOT_VERIFIED. No new tests run, no native toolchain or direct clone available in this host. Existing 55/55 package regression from 043 remains historical, not a fresh execution.

## Reassembly and exit

Use the existing attached_popup measured-geometry predicate only on independently measured observations at the required frame. The native first-open test is the historical source evidence; the portable checker alone cannot establish that a later measurement is the first frame. Keep these as complementary, not equivalent. No new atom, preset, renderer or mandatory intake stage. Map correction and reference recovery are the only landed effects. Both source lookup and evidence disposition complete; no branch merge, consumer pin update or promotion. Next prioritize core regression and a real cold-session/consumer verification trial rather than more example component census.
