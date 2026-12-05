# Distillation 051 — recover branch-only component and lint sources on main

Base ADF afd7f5938aa6278b15f92bd08748df570e7c5e5a; owner explicitly directed on 2026-11-28 to collect Tzaim in ADF main now and defer native builds. This changes source placement, NOT the verification verdict or consumer release policy. Main may contain unverified candidate source. No release, consumer pin changes, or upstream retirement.

Recovered all 26 branch-only shared component files, native lint implementation and CLI, and design promotion provenance from Tzaim #11 905e626. The source inventory comparison verified path, Git blob and mode for 29/29 files, 331509 bytes. Original code and embedded tests retained verbatim; no reference gallery application or editor/project-state crate. This is a private source recovery, not a license grant. Several source comments identify prior UI reference/upstream UI reference provenance; review original notices and applicable licenses before external distribution.

The new files are intentionally NOT declared in components/mod.rs or lib.rs yet, nor is the CLI registered. #11 failed native CI; #10 evidence applies only to its exact older revision. Missing token/theme roles, old API calls, competing flat controls, markdown dependency/lock, native lint's reference gallery-specific fixture, and variant semantics need reconciliation before activation. Existing active workspace is not overwritten. Prior native candidates 048–050 also remain unverified. Build deferral is the owner's explicit current instruction.

Source manifest (path relative to rust/; each is an exact upstream blob):

| Path | SHA | Bytes |
|---|---|---:|
| src/components/alert_dialog.rs | 50fca3d956591b3ad28942a1969e17252f16158c | 10571 |
| src/components/card.rs | 6b7a79521681d1aa6e5748cd67df88ef1c7710cb | 9727 |
| src/components/composition.rs | 5e5e6dfaf3050f1522c9fec6d7f5ba1f4862c0be | 8323 |
| src/components/content.rs | 6ca9c3514788e708638e1155d62dc23c63cb35ce | 8937 |
| src/components/context_menu.rs | 2e41a8cc6bb8e820a31a045c40126eae5991a1d1 | 6339 |
| src/components/data_display.rs | 8210a8604904284e4b1fc0a29c8782743c9c2bb1 | 5272 |
| src/components/dates.rs | 0d802237eeb5d6ee948012d7b5ab90b5f6cbfd2a | 19257 |
| src/components/dropdown_menu.rs | 87e44e39c6a225613e0a5f7bdb1083c56412c04d | 4310 |
| src/components/feedback_action.rs | dd2208e36781f9101028ed4150d01cebf78642a5 | 2742 |
| src/components/feedback_theme.rs | 1facc4bcb95c6646e4c32e78c5c93d60ce05d617 | 981 |
| src/components/file_input.rs | 2c8347d58a4f29e57fd0e614172befaa4b51fcd3 | 10733 |
| src/components/forms.rs | 05ed67bc5f8530574cdbb2f007a56328ce459956 | 6064 |
| src/components/layers.rs | 735bf02f1d6ff92d89a7a772b170a30057e06a45 | 6952 |
| src/components/list.rs | f2522cf44fe0f8f446dfd269d1719e5ff80f522f | 15775 |
| src/components/markdown.rs | 34c30464d4ba3dbac333ad29a39634002baab729 | 11451 |
| src/components/media.rs | ec903350cf4e017599e2be8b7d11c7b0b31950fc | 11774 |
| src/components/more_menu.rs | 52d049033012e6392a6006e7888e25cff6d68c95 | 5341 |
| src/components/nav_heading_menu.rs | 9de1aac7266edf6aa6432b3cbf4b4bea9c5b27d8 | 19033 |
| src/components/rich_composition.rs | 8b78ad144d65cb079bcb1bf12420552b3702bd36 | 14624 |
| src/components/selection.rs | 9ab3da2821ca953613481a81ac92106171888637 | 16160 |
| src/components/status.rs | e2605bf8e3c00efa60b2d04556211a8572d7ffac | 5872 |
| src/components/tab_list.rs | 0e8e0cff055e17b8aa2ba1b1c39a12a72840e5b0 | 26492 |
| src/components/table.rs | 730f7107ed03ae54906a6127b9bed0c15a0e88cc | 15824 |
| src/components/text_layout.rs | 31d5d8d5a9f271a5d2f7ae705db2634368389e20 | 1912 |
| src/components/toast.rs | 129b32969c02ed59dd86704adb6d60f30af12efa | 20549 |
| src/components/tree_list.rs | bf0448fe97d62f6836866d64241593cada28c646 | 27673 |
| src/contract_gate.rs | 89adcf4b4fcde51ec050af03adc4b506b7b3891a | 20196 |
| tools/tzaim_lint.rs | 1def24c9214896fd317849cdc105d360727c9a78 | 1455 |
| docs/DESIGN_RULE_PROMOTION.md | f4aefed0345ad7efc75a072dcc5c1fc73877d9ce | 17170 |

Next: reconcile source dependencies and variants without duplicating design ownership, retain remaining branch effects, then run native checks when requested. This receipt proves recovered bytes, not successful execution.
