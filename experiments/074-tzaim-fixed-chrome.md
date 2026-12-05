# Fixed chrome affordances (owner correction)

Source: ADF 8585a9fda937afda936e2d7ee9de8d7453ab0ec6, compact UI application b81ffce. compact UI application exposed a text Settings
menu and text dark-mode switch after a T05 general icon-first redesign.
Owner explicitly requires a single gear entry and a Sun/Moon icon
inside the theme switch, with zero visual exceptions.

Effect: strengthen existing T05 (T05a), supply one native constructor per
role, extend existing hard source gate UI040/UI041 and action observations.
No new kernel, second rulepack or user-facing fallback. Use the same pinned
Lucide SVG stack as desktop host app (egui-lucide 0.2.0, egui_extras 0.37.0 svg).
The component owns the glyph and geometry; host owns navigation/theme
state and localized accessible names. Light-left/dark-right and a 64x36
switch are implementation decisions, not independently approved measurements.

Verification obligations: focused static and semantic fixture gates,
hard waiver negative controls, native Rust fmt/lock/Clippy/tests/build,
actual consumer adoption and live visual/input/theme/return proof.
No runtime observation or native acceptance claimed at source submission.
Existing original Tzaim repo stays active until candidate and consumer
admission. compact UI application consumer migration remains separate and required.

## Observed recovery

- 46240973050: Python checks PASS; previous accumulated native format differences and the new SVG lock blocked exact Rust verification. Applied runner canonical bytes in 9abeed9.
- 46241090463: 15 static gate tests and 8 action tests PASS, full fmt/lock PASS. Strict Clippy exposed pre-existing native issues: unused Rect, deprecated Ui::id, nonexistent LayerId::unique. Scoped prerequisite repairs match actual compiler signatures. Tighten literal scanning to direct argument boundaries and multiline calls; extend the existing action verifier to reject extra icons and absent declared required controls, distinguish moving thumb from settled endpoint. New verification pending.

## Owner scope extension — language-neutral inherited batch

The owner requires every fixed component in the mandatory batch, including
quick JS and Python UIs. Add the frontend change trigger to existing ADF
VERIFICATION, not a second router. Strengthen the existing action checker
with a complete role registry and independently scoped required frames:
all roles classified, applicable roles present, both theme modes per
target, omission/stale revision/unknown evidence never PASS. Same schema
for all languages, no new runtime dependency. JS/Python adapters and
actual consumer capture remain unimplemented; synthetic fixtures do not
prove those implementations. Previous run 46241283992 passed Python
checks and native fmt/lock; existing relocated native strict Clippy
findings (dates/status/rich composition/test layout and must-use results)
remain unresolved and are separate from this portable gate.

## Structural reconciliation — universal contract stays with Tzaim

Tzaim was already language-neutral before this correction. The owner asks to
strengthen its existing contract, not introduce a new universal layer. Keep
only the general UI change trigger in ADF VERIFICATION; T17 owns acceptance
and T05a owns the two fixed faces. Reuse the existing action verifier batch
and evidence identity/reuse rules. No mandatory fresh full rerun, parallel
router or policy copy. All hard-role obligations remain included in acceptance.
Valid evidence may be reused; no unobserved role is treated as PASS.
The preceding run 46241784556 passed Python checks and fmt/lock, but native
Clippy remains blocked by inherited findings. This reconciliation changes
routing prose only; it does not admit native or non-Rust adapters.

## Consolidation

Owner requested main consolidation. Merge latest main (426bd3af760e1ae9cedb04073ae4db99d9b3fd3a) while preserving the intake-admission atom and Taster/Cooker/Inspector/Disher entries. 46241996805: Python and fmt/lock PASS, strict Clippy FAIL on 11 inherited lint diagnostics. Apply let chains, derived default, test module ordering, and explicit unused test returns without weakening gates. Reverification required; consumer and live desktop proof remain separate.

- 46243706821, 3f73ce5: Python, fmt/lock, strict Clippy PASS. Native UI tests 137 PASS, 5 FAIL; all five panic on dropping unapplied egui 0.37 `TexturesDelta` in headless logic fixtures. Explicitly clear returned texture updates in those five tests using the upstream API; keep every original assertion. This is not render acceptance. New exact-revision run required.
