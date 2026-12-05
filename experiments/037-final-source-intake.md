# Distillation 035 — final initial source intake, type boundaries and host-specific effects

Base ADF: a53c7dcf518f2a66c00e39d79ff86040336312b7. Pinned Pstack sources inspected.

| Source | Effect / disposition |
| --- | --- |
| [typescript-best-practices](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/typescript-best-practices/SKILL.md) (e1e5aa7c97ed39c425d60d933a96424a3f14539e), [patterns](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/typescript-best-practices/references/patterns.md) (f8dd99b63ecb469a090b8fa0a7e235d3239cb9ec) | Preserve constructive types, exhaustive variants, truthful boundary validation, simplest total signature and reuse of existing schemas. Actual compiler/runtime probes refine the time-range example and nonempty indexing boundary. Full TypeScript conventions, schema libraries, real project tests and telemetry rules remain scoped reference material. No TypeScript policy globally imposed. |
| [ketchup-video](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/ketchup-video/SKILL.md) (c0c614288dea9f413a418064d7e7d37791dd9e5e) | Reuse context-handoff report facts and outstanding decisions; retain evidence-derived visuals and actual rendered-output verification as optional requirements. Defer media rendering, slide transitions, subtitle timing/readability and exact presentation rules; no rendered video or video parity trial. |
| [poteto-help](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/poteto-help/SKILL.md) (11bc4e47429373201c4edd371c4fbcfe428c33ab) | Reuse canonical entry/index and distinguish help from action. Do not import Cursor-specific help map, slash commands, installation steps or mode semantics. Help routing and user comprehension not independently tested. |
| [setup-pstack](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/setup-pstack/SKILL.md) (7358536071ed21b257da26adc1aec452c3d46466) | Reference/defer host-specific configuration. Retain observed availability, user choice and authorization boundaries in existing integration prose. No hardcoded model slugs, role defaults, effort migration, entitlement probe, installer or user configuration edits. No model selection or migration test. |

## Actual bounded TypeScript experiment

TypeScript 5.8.3, Node 22.16.0. Five unittest methods invoke the actual compiler with strict, noUncheckedIndexedAccess, noEmitOnError and ES2020 flags; successful emitted JS is executed for runtime cases. Synthetic examples are coordinator-authored, using the reviewed source representation and principles.

| Case | Observation |
| --- | --- |
| start plus plain numeric duration | Source representation permits durationMs = -1; actual compiler accepts and runtime comparison confirms end before start. The stated invariant does not follow from the representation alone. |
| Validated branded duration | 25 accepted, end 1025; negative, Infinity, NaN and string inputs rejected at runtime. Direct unvalidated negative number is rejected at compile time (TS2345). This does not guarantee finite or valid end for arbitrary start/overflow, nor prevent deliberate assertions. |
| Lying predicate | Incomplete user guard compiles; runtime missing name is undefined. Type declaration alone cannot establish the external data contract. |
| Exhaustive switch | Added unhandled variant yields TS2322 at never assignment; no JS emitted. |
| Nonempty tuple | First element works; arbitrary numeric index cannot be returned as a guaranteed string under noUncheckedIndexedAccess (TS2322). |

Five methods passed in 6.420s. Exact tested fixture blob 9fe8ff282d145f2a1d85896d29e4939c20b9b41e. Reproduce with python3 experiments/fixtures/type_boundary_probe.py using installed tsc and Node. Missing tools skip this fixture; skipped is not a pass. No dependency installation. No general type refinement, schema validation, hostile input or project integration proof.

## Reassembly and intake boundary

Extend existing design-alternatives and context-handoff recipes, plus existing provider integration guidance. Do not add a new atom, preset, global language policy, media engine or second router. No kernel change.

All 85 direct skill names at the two pinned source inventories now have an explicit intake disposition: Addy 26/26, Pstack 59/59. This is source contact, including partial absorption, reuse, reviewed/deferred or rejected slices. It is not a whole-skill parity metric. Earlier residuals are not erased by this milestone. The actual tests are limited to the above compiler/runtime cases; no independent source/candidate agents, full suite, media render, help dialogue or host configuration executed. Existing source and consumer authority remains intact. Next use existing regression/evidence mechanisms and prioritize consequential residual effects and actual consumer acceptance.
