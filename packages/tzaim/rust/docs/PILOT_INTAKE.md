# P0/P1 — first implementation candidate

> **Historical receipt.** Historical pilot receipt; do not restart its bootstrap or treat its old gate status as current. See [current adapter and verification limits](../README.md). Original provenance and unresolved acceptance remain relevant.

Source contract: desktop host app design and browser, plus paint_header lines 747 onward. Architecture: prior UI reference segmented control. Independent implementation from behavior and numeric role constraints; no source or icon assets imported verbatim. No distribution license selected. Do not publish.

Role coverage before reverse-port:

| Host role | Owner now | Proposed owner |
| --- | --- | --- |
| Browser filter rail/active capsule | desktop host app design::paint_segment_slider | Tzaim materials::paint_segment_rail |
| Browser filter selection/labels/icons/compact/overflow/native drag geometry | desktop host app browser::header_layout and paint_header | desktop host app initially; full widget only after separate fidelity/ownership proof |
| Generic radio group in gallery | Tzaim SegmentedControl | Tzaim |
| Regular circle action | desktop host app design::icon_response and icon_action variants | P2 after first gate |
| Caption, media transport, sort popup | Existing desktop host app owners | Unchanged, intentional exceptions |

P0/P1 source candidate includes a host-free egui core, optional eframe gallery, semantic role tokens, theme, optical capsule, time-based parent-local x/width motion, keyboard navigation and caller-controlled selection. Fallback when even compact choices cannot fit is explicitly reported to the host. Icon callbacks are host-provided; sample gallery uses original simple geometry. Light theme is provisional. No CJK font coverage, accessibility backend, real pointer/keyboard input, native DPI or capture comparison is claimed. Tests presently cover pure motion, geometry and navigation; add actual egui interaction harness before P1 exit.

### Gates (not yet verified)

- Formatter: bootstrap PR job exports the formatter diff; commit exact formatted bytes before switching to strict check.
- Lock: initial resolution is unlocked; commit the generated Cargo.lock before making the gate locked.
- Strict Clippy, library tests and native gallery link: require exact terminal run.
- Hosted run 43779651453 failed; job log unavailable (404), cause unknown. Owner connected a Tzaim self-hosted runner. Use same-repository PR-only exact-head checkout, 12 Cargo jobs, pinned Rust 1.99.1 (matching desktop host app), no OS package installation or global settings changes. Format/lock export is not compilation evidence.
- Do not merge, tag, publish, or touch desktop host app until the required gates pass.

- Run 43780997335: strict Clippy rejected deprecated `egui::Id::new` in tests and gallery; use `Id::unique` on exact pinned egui 0.37. Build/tests not reached. Reverify.
