# Startup (木) — preset.startup (experimental candidate)

**Trigger:** explicitly authorized construction of a new application or its first runnable vertical slice, when there is no established buildable application baseline. Native Rust is the initial field-trial profile, not a requirement for all applications. Skip for ordinary feature edits, an existing app with a known direct path, a design-only request, or a trivial one-effect scaffold.

**Input:** approved first-slice intent and exclusions, target repository/worktree and revision, applicable owner policies, permitted tools, concrete acceptance and available resources. **Return:** actual source/artifact identity, independent core behavior and delivery evidence, unmet conditions and next effect. A source-only candidate is a partial result, not a runnable app.

## Reusable connection

The parent mission owns intent, implementation authority and closure. Select only missing effects through [Startup's conditional Quark](startup.json); this is a preset rather than a fixed Molecule because UI, toolchain, delivery and scope applicability vary.

| Role | Existing connection |
| --- | --- |
| 水 | Bind the actual project and baseline. Use [Project Entry](project-entry.md) only for unknown structure; read relevant project policy and approved spec. A design document or blank repo does not establish toolchain, dependency or runner readiness. |
| 金 | Define the smallest end-to-end observable slice; reuse [Spec Scope](spec-scope.md) and [Bartender](intent-clarification.md) only for missing material decisions. Check the actual execution and dependency path before committing to it. Separate product acceptance from provisional prototype choices. Observe build environment, pinned dependencies, access, license and delivery path early; blocked execution does not prevent independent authorized source work. |
| 火 | Prefer existing proven source and typed interfaces; do not create a parallel design system or absorb dependencies into ADF just to use them. For native UI use [Tzaim](../packages/tzaim/README.md) and its [Rust adapter](../packages/tzaim/rust/README.md) when applicable. Implement one small vertical slice through real domain state and a callable core interface (CLI/structured API where owner policy requires it), minimal frontend if applicable, and an explicitly labeled mock adapter only if the real provider is unavailable or intentionally deferred. Mock behavior never proves provider parity. Keep project source at its owner; use existing [remote change](../tools/verify/GITHUB_QUERY.md#remote-changes) or local Git effect, preserving exact revision, permissions and readback. |
| 土 | Observe the actual runner/toolchain and invoke existing owner checks. For Rust follow [Rust change evidence](rust-change-evidence.md), native delivery and dev-loop policies; inherited UI/fixed-affordance checks apply where relevant. Distinguish source readback, dependency resolution, formatting, lint, tests, linked build, headless smoke, desktop acceptance and real provider behavior. Unknown/unavailable stays UNKNOWN; no promotion from source alone. |
| 木 | Return at the approved first-slice boundary. Use [Cacher](context-handoff.md) only if an existing durable owner return is insufficient. Preserve blockers, next effect, actual results and candidate feedback. Use the ordinary mission path for subsequent feature work. |

No scaffold generator, new runtime, compulsory project layout, universal frontend, package installation, automatic CI setup, publication grant or second planner. Existing owner constraints take precedence. A prototype does not approve remaining product scope or justify bypassing delivery policy.

## Cooker retention and evidence

Strongest existing baseline: Project Entry + Spec Scope where needed + ordinary mission implementation + native Rust delivery/Tzaim + Rust change evidence. Startup adds the reusable greenfield connection: early delivery feasibility, bounded first executable slice, independent callable domain path, explicit mock/real boundary and return to normal iteration. It does not replace any of those owners. Direct paths remain preferable when sufficient.

Initial manual field observation: media application draft PR #1, source revision ed75a44, implementation record. The source branch and commit were read back; the domain fixture, CLI, native UI and mock adapter were authored. Cargo/toolchain and trusted runner were unavailable/unverified; no build, tests, visual acceptance or provider proof. This is prior manual composition evidence, not an invocation of Startup or a successful app-delivery trial.

Next independent trial: compare the strongest baseline above against Startup on the same approved greenfield task, starting snapshot, model/tools, permissions, budget and rubric. Measure actual first-slice correctness, missed obligations, rework, tool calls/context/cost and time to verified output. Include a positive runnable case, an existing-app/direct-path negative control, and an unavailable-runner UNKNOWN case. Keep actual trial evidence with its owner. No automatic admission, mandatory activation, cost reduction claim or repeated forced use until evidence warrants it.
