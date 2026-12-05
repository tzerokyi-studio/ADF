# Distillation 045 — reconcile the existing native intake branch

ADF main at fb1a852893f990b042728d2ef2cd6b6f8c0ddbd5; existing feature head 8d1f015ca6070ea78a74903c50a38a9534e8f2e6. Owner requested completing Tzaim before moving to other providers. Initial candidate assembly recovered the consolidated source, but the branch-name conflict exposed a preexisting native intake branch. Reuse that original source owner instead of creating another native copy. No new duplicate subtree is committed.

## Exact source identity

Tzaim 4e0b315, private same-owner migration only; preserve original attribution and unresolved redistribution conditions. Compared complete recursive trees through authenticated GitHub API: 55/55 selected source/build/audit/test files, 43 Rust files, 416723 bytes, all relative paths/blob SHA/modes identical in existing `packages/tzaim/rust/` subtree 83715269c675df22edaa07bd00626e0688168dcc. Ten reference documents and existing adapter README are retained. No reference gallery app, binary, new dependency or new runner. Original source CI demonstrated 88 Rust and 13 Python tests plus native fmt/clippy/build gates; not a fresh relocation run.

## Reconciliation

Existing branch was 3 commits ahead and 48 behind ADF main. Preserve both histories by making a two-parent merge commit on the existing feature branch. Base the resulting tree on current main, attach the existing Rust subtree unchanged, reconcile direct adapter lookup, component map, enforcement boundary, and intake documentation. Retain all newer main verifiers and fixtures unchanged. The earlier branch's incompatible geometry @2 schema/profile requirement is NOT silently merged: its two-kind variant gating is a legitimate scoped idea, but replacing @1 here would discard newer contract coverage and require a full explicit migration of all fixtures/callers. Keep its original commit afc83f283ec68d2c58bed2a1d2580ca5af54c73b available for later compatible reconciliation. No new atom besides the restored branch's direct typed API index entry; no new preset.

## Remaining gates

Current ADF main has no Actions workflow; this host has no cargo/rustc. No new native build or test claimed. Keep the feature branch unpromoted until trusted relocated native gate, corrected fixed-mask rail and other required behavior reconciliation, native lint and consumer acceptance. Optional branch-only example components remain recoverable. Do not retire original Tzaim or alter consumer pins. Source recovery and branch reconciliation are complete, full native admission is not.
