# Tzaim — Design principle → executable contract promotion

> Status: living governance policy, first established 2026-11-20. This document defines **how** a design rule becomes a CI gate; it does not claim every principle already has an implementation or has passed visual acceptance.

## Intent: accumulate taste without fossilizing it

Tzaim retains the owner's original design language while gradually turning repeated, verifiable UI patterns into shared executable contracts. The interface-design skill explains *why* a UI should work and feel a certain way. This document owns the promotion decision; [UI_CONTRACT_GATE.md](UI_CONTRACT_GATE.md) records the checks that actually exist. Tested rules belong to Tzaim's token, theme, component, layout, accessibility or lint/test code—not an unreviewable pile of agent instructions.

**Do not mistake principles for universal constants.** Optical balance, calmness, component fit and hierarchy can depend on context. Only hard-fail a specific, falsifiable invariant with known scope. No component-count targets, arbitrary aesthetic scores or automatic enforcement of every sentence in a skill.

## Maturity ladder

| Stage | Meaning | Enforcement |
| --- | --- | --- |
| **P0 — Principle** | Human-readable design intention, examples and counterexamples. May be broad or subjective. | Review only; never auto-fail. |
| **P1 — Candidate** | A concrete defect/pattern observed in a real component or app. Capture source revision, location, screenshots or interaction trace, relevant skill passage, root cause and proposed scope. | Backlog/review, no blocking. |
| **P2 — Contract trial** | State a testable invariant, normal example, violating example and exception boundaries. Add deterministic check/fixture and exercise it against existing legitimate consumers. | Nonblocking diagnostic or targeted tests during calibration; explicitly label provisional. |
| **P3 — Enforced** | Reproduced violation is reliably rejected, legitimate usage passes, diagnostics explain the repair, and the relevant CI job exercises the check on the exact commit. | CI exits nonzero; PR status required where repository settings permit. |
| **P4 — Reassess** | New real-world evidence exposes a false positive, false negative, obsolete assumption or better abstraction. Narrow, revise or retire the rule with tests. | Preserve useful safety; do not keep a bad rule just because it once passed. |

Promotion is **deliberate, not automatic**. Repeated independent violations are strong evidence; a single severe and clear correctness/accessibility regression may also justify a rule. Two occurrences alone never force promotion. A visual design judgment without an objective oracle remains P0/P1, not a pretend hard error.

## Per-rule promotion checklist

Record the following before moving a candidate into a blocking check:

1. **Identity and ownership:** stable rule ID, design principle/skill reference, affected component or app scope, and the canonical Tzaim module responsible. App-only policy stays app-owned.
2. **Observable evidence:** real regression, exact source revision, before/after screenshots or event/geometry traces as applicable, and explanation of why the shared rule generalizes.
3. **Deterministic invariant:** unambiguous PASS/FAIL condition, supported platforms/states/locales, and explicit cases outside its scope. Distinguish layout coordinates from decorative constants, and semantic tokens from user-provided data.
4. **Adversarial fixtures:** known-bad input must fail; known-good input and existing supported consumers must pass. Include boundary values, accessibility/IME, responsive and locale cases when relevant.
5. **False-positive review:** run the trial against actual app call sites, not only synthetic examples. Reject a checker that would block legitimate variants or could be bypassed by a common equivalent API.
6. **Repairable diagnostics:** name the source path/line, rule ID, violation and recommended shared token/component or fix; no blanket warning suppression.
7. **Evidence and rollback:** record test/CI run URL plus checked SHA; explicitly distinguish headless static/layout proof from physical KDE/Wayland, Windows and visual approval. Keep a scoped way to revise the contract.

A new check is **not P3** merely because someone wrote a regex, a test exists or the workflow file mentions it. Verify the corresponding successful and intentionally failing tests and CI execution.

## Separation of concerns

- **Skills / design philosophy:** rationale, visual vocabulary, perceptual tradeoffs, emerging ideas and examples. Retain broad guidance here.
- **Tzaim design governance (this document):** evidence ledger and promotion threshold. Do not duplicate the entire skill text.
- **Tzaim code + tests:** typed semantic tokens and roles, ownership-aware component APIs, geometry and state invariants, keyboard/accessibility behavior, locale/catalogue checks, visual fixtures where a stable oracle exists.
- **CI:** run the check and visibly reject provable violations, never silently self-fix or claim visual acceptance.
- **reference gallery / desktop host app / other apps:** consumer-specific exceptions and exact pinned revisions. Shared rules are adopted per consumer after its own integration validation; do not rewrite every consumer automatically.

Prefer a typed component/layout assertion over a brittle source-text search when the same property can be checked structurally. Pixel/image comparison is useful only with stable fixtures and reviewed tolerances. Human review remains decisive for taste and native platform behavior.

## Exception and de-promotion policy

Avoid global allowlists and permanent rule-wide `allow` toggles. A real exception records: rule ID, exact callsite/component, semantic reason, evidence, owner, and the case that will trigger re-review. Keep it as narrow as possible and test it. If many legitimate cases need exceptions, the rule's scope is wrong: return to P2, improve the API, or retire the rule. Do not convert personal taste into an artificial build blocker.

## Source audit — SKILLS/interface-design (2026-11-20)

The source for the following mapping is the **actual**
`internal/SKILLS/skills/interface-design/SKILL.md`,
plus its `references/egui.md`, `component-patterns.md` and
`experience-patterns.md`. The **status applies to exact listed scopes only**,
not to all app UIs or all natural-language claims.

| Skill principle | Tzaim contract/owner | Status | Evidence or next condition |
| --- | --- | --- | --- |
| All localized UI messages have typed complete locale keys | `I18N_CATALOG`, `I18N_LITERAL`, `I18N_UNKNOWN_KEY` | **P3 — enforced, extended lexical variants** | Expanded Label/Window/tooltip/status text constructor coverage; custom helpers and macro forms still bypass |
| Semantic colors, typography and spacing instead of app-local literals | `TOKEN_COLOR`, `TOKEN_TYPE`, `TOKEN_SPACING` | **P3 — enforced, extended lexical variants** | Expanded direct RGBA/additive/hex scanner variants, not every coordinate/helper argument |
| Shared action ownership rather than raw egui buttons | `ROLE_BUTTON` | **P3 — existing, limited** | Detects `ui.button` and `egui::Button::new`; full role census remains needed |
| eframe (defaults disabled) must preserve native clipboard and CJK system font fallback | `NATIVE_EFRAME_IO` | **P3 — enforced, scoped** | Explicit reference gallery features + good/bad manifest fixtures, lint gate verified at `b02d631`; physical KDE Ctrl+V and glyph shaping **not yet verified** |
| Small icon actions must separate visible glyph from adequately sized click target | `controls::icon_action` | **P3 — enforced, scoped** | `controls::icon_action` hit from `tokens::geometry::ICON_HIT` ≥36pt, good/bad geometry tests verified at `b02d631`; caller-supplied rectangles not covered |
| One selected capsule, label-measured unequal option widths, disabled radio navigation | `components::segmented` / motion tests | **P3 — component-specific tests** | Existing tests assert width and keyboard behavior; parent-scroll pixel behavior not proven |
| Reserved scroll lane outside content, stable track dimensions | `src/scroll.rs` / `tokens::SCROLL_*` | **P3 — existing, scoped** | Existing `scroll_tests` asserts inset/width/short panels; pixel-level groove/hover still human |
| Selection motion has bounded reversible transitions / reduced-motion snap | `src/motion.rs` / `components::segmented` | **P3 — existing, scoped** | Existing motion tests assert retargeting, reversal, resize; full rendered scroll transform not claimed |
| Dark/light semantic text contrast and finite capsule geometry | `src/theme.rs` | **P3 — existing, scoped** | Existing theme contract tests check inks/geometry; whole app screenshot still separate |
| Native title drag/resize excludes occupied controls; restore handles fullscreen | `tzaim-window::chrome` | **P3 — existing, scoped** | Existing geometry/press-pair tests; actual compositor runtime still separate |
| Flush reference gallery header/sidebar/workspace/tabs/body/bottom/status region geometry | `tzaim-app::layout::Regions::valid` | **P3 — verified, scoped** | 12 negative seam mutants + resolved layouts and native `reference gallery doctor` passed at `ee64150`; shadow pixels/arbitrary nested owners remain P1 |
| Recursive background-painted adjacency (including shadows) | Painted screenshot fixtures | **P1** | Source geometry alone cannot prove pixels at nested boundaries or shadow bands |
| Dropdown first-open width and gap=0 (explicit-width field-style menus) | `components::nav_heading_menu` / `dropdown_menu` | **P3 — verified, scoped** | First-open headless trigger/popup rect + opt-in control test passed at `ee64150`; bottom flip/painted seam remain P1 |
| Popup Escape/outside-click, focus return and bottom-edge flip | Menu input/OS tests | **P1** | Needs live pointer/key fixture and constrained viewport/IME evidence before enforcement |
| Reversible disclosure and overlay with keyboard/escape return | Overlay/reveal component tests | **P1** | Test state/focus and interruption with real component, not every popup globally |
| Full width ruler/slider visual rail and consistent 4pt rail, strokeless small knob | Shared slider contract | **P1** | Need component-specific measured ink/hit geometry and input behavior; don't enforce universal pixels across all sliders |
| Tzaim settings slider: 4pt rail, 12pt strokeless painted knob, finite progress even when range degenerates | `controls::setting_slider` / geometry tokens | **P3 — verified, scoped** | Shared tokens + finite range boundary/negative tests passed at `ee64150`; actual keyboard/pixels unverified |
| Context popup follows its owning row through scrolling | `components::context_menu::anchored_position` | **P3 — verified, scoped** | Parent-relative anchor translated-row fixture passed at `ee64150`; actual on-screen compositor still needs runtime evidence |
| Hit areas outside ink must not shift on ordinary icon hover | Optical hover geometry | **P1** | Must distinguish deliberate prominent motion and existing floating-icon variant |
| Cognitive calm, no redundant panels, tonal neutral accent and optical taste | Design review | **P0** | No credible universal automated oracle; keep human screenshot review |

**Promoted checks verified:** Tzaim reference gallery PR #10 at
`b02d631`,
CI run 44725997899:
`ui-contract` PASS (lint + 6 contract tests + 4 i18n tests);
`native` PASS (fmt, strict Clippy, 78 Rust tests, linked build, CLI
smoke, runner-local preview stage). No physical clipboard/IME/window review,
Windows execution or adoption by other applications is implied.

**Additional verified promotions (2026-11-20):** at
`ee64150`,
CI 44729428170:
`native` and `ui-contract` passed. This validates reference gallery structural
edge checks, explicitly connected dropdown first-frame geometry, shared
settings slider geometry/finite fraction, and context menu relative-anchor
tests. The last run executed 21 `tzaim-app`, 53 `tzaim-ui` and 9
`tzaim-window` library tests in the native gate. The updated
`ui-contract` now also runs all three complete library test suites; that
specific workflow change requires its own new green SHA.

**Third-pass lexical hardening (2026-11-20):** source
`69014dd`
passed CI 44730645745.
The existing `TOKEN_COLOR`/`I18N_LITERAL` P3 rules now reject additional
Color32 RGBA/additive/hex spellings and direct Label/Window/hover/status
text literals, with good/bad fixtures. This does **not** establish complete
Rust AST-based coverage of macro expansion, custom painted labels or
local numeric typography helpers; those remain P1/P2.

Only move a **P2 → P3** row once the exact committed source SHA is
verified by the UI contract job and relevant Rust tests. Mark physical
desktop verification separately. Maintain this table as the running
SKILLS-to-Tzaim promotion ledger.

## Current examples and next candidates

| Principle or pattern | Status | Boundary |
| --- | --- | --- |
| Native OS clipboard and CJK font fallback for reference gallery when default eframe features are disabled | **P3 — scoped, verified** | `NATIVE_EFRAME_IO`; negative-good fixtures, explicit Cargo features; CI run 44725997899. Real OS behavior requires KDE check. |
| Default `controls::icon_action` hit target separated from 18pt glyph | **P3 — scoped, verified** | ≥36pt derived from `tokens::geometry::ICON_HIT` and good/bad geometry tests; caller-sized variants remain P1. |
| i18n catalogue completeness; direct raw-label patterns; theme color, common font/spacing literals; basic shared button ownership | **P3 — limited patterns** | Already checked by `tzaim-lint` / Rust tests in the reference gallery PR. See [UI_CONTRACT_GATE.md](UI_CONTRACT_GATE.md). Lexical scanner is incomplete; P3 applies only to listed patterns. |
| UI text through custom helpers, semantic typography without ad-hoc literal arguments, component API aliases | **P1 — candidate** | Inventory real bypasses and define owner/scope before implementing further lint rules. |
| reference gallery structural region edge tiling | **P3 — verified, scoped** | Twelve deliberately shifted seam fixtures + `Regions::valid` exercised by reference gallery; painted shadows not covered. |
| Nested painted region adjacency: no exterior gutter, inner padding allowed | **P1 — candidate** | Needs screenshot/pixel fixtures for opaque shadow bands and nested owners. |
| Explicit-width dropdown first open attaches flush to trigger | **P3 — verified, scoped** | Headless first-open rect and opt-in test; action-only menus unaffected. |
| Popup flip/IME/escape focus and overflow with long labels | **P1 — candidate** | Needs real pointer, keyboard and constrained screen evidence. |
| Icon-only action: caller-supplied hit rect, assistive naming, stable optical ink across all variants | **P1 — candidate** | Standard `controls::icon_action` minimum hit rule is P3 above; floating/caller-sized variants and actual rendered ink/accessibility remain unverified. |
| Shared settings slider paint geometry + finite range normalization | **P3 — verified, scoped** | 4pt rail/12pt knob semantic tokens, equal/invalid range tests; native interaction not certified. |
| Context menu anchor preserves target-relative position on parent scroll | **P3 — verified, scoped** | Deterministic translated-row fixture; real scrolled popup frame still requires visual check. |
| Cognitive calm, restrained ambient effects, good optical balance, when to expose details | **P0 — principle** | Useful design review, not a deterministic machine score. |

These candidate labels are **planning entries, not claims of implementation**. Start with the cheapest clear regression already observed. Prefer adding one reliable test when fixing a component over inventing a broad generic checker up front.

## Normal working loop

When the owner points out a visual/interaction problem in natural language: **fix that instance → record the underlying principle and evidence → notice recurrence → propose a scoped contract → trial with good/bad fixtures → promote only after reliable detection**. Periodically prune duplicates and reconsider false positives. This is the default method for accumulating future design philosophy without asking the owner to restate every preference each time.

For the current reference gallery PR, the initial implementation locations are `src/contract_gate.rs`, `tools/tzaim_lint.rs`, shared tokens/components and `.github/workflows/verify.yml`. No new rule described here becomes blocking without a separately implemented and verified change.
