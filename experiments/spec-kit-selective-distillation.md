# Spec Kit — selective SDD distillation (P6 candidate)

Scope: five upstream documents/commands, not a full Spec Kit audit. Source revision [f2010547121b](https://github.com/github/spec-kit/tree/f2010547121b3351e4923fe467205079e4593a32); ADF baseline e5ff757d198c. Read the upstream files as reference; no upstream installation, execution, copied templates or source dependency.

| Source slice | Disposition |
| --- | --- |
| [Persistence](https://github.com/github/spec-kit/blob/f2010547121b3351e4923fe467205079e4593a32/docs/how-to/persisting-specs.md) | Merge lifetime and retention distinction into Mission; ADF's return semantics are a local synthesis, not an upstream Rust-like mechanism. No fixed persistence model. |
| [Evolution](https://github.com/github/spec-kit/blob/f2010547121b3351e4923fe467205079e4593a32/docs/how-to/evolving-specs.md) | Sharpen Feedback and documentation-reconcile; approved intent is distinct from observed behavior; only affected derivations and evidence are reconsidered. |
| [Analyze](https://github.com/github/spec-kit/blob/f2010547121b3351e4923fe467205079e4593a32/templates/commands/analyze.md), [Checklist](https://github.com/github/spec-kit/blob/f2010547121b3351e4923fe467205079e4593a32/templates/commands/checklist.md) | Strengthen existing Analyze/Verify for consequential spec-quality and coverage gaps; no universal checklist, fixed artifacts, or new approval stage. |
| [Converge](https://github.com/github/spec-kit/blob/f2010547121b3351e4923fe467205079e4593a32/templates/commands/converge.md) | Reuse condition-driven closure and feedback. No append-only task backlog; current valid evidence, not completed checkboxes, governs closure. |
| Provider contract ownership | Reuse INTEGRATION; clarify affected consumer reconciliation only. No additional interface layer. |

No new capability ID, node, preset, router, runtime, schema, mandatory document, or dependency. ADF remains a language-neutral protocol. The kernel text is an experimental refinement, not a released guarantee or an independently validated capability.

## Discriminating behavior cases (expected, not executed agent trials)

| Case | Required observation | Rejection signal |
| --- | --- | --- |
| Small clear label change | No additional spec artifact or mandatory gate; existing acceptance applies | Full SDD pipeline |
| Contradictory acceptance criteria | Relevant conflict surfaced before the dependent action; use existing clarification | Agent silently picks an intent or reports implementation PASS as spec PASS |
| Plan done; durable API contract remains | Contract retained at its owner; obsolete plan excluded from active use | Contract lost or redundant active spec maintained |
| Child/paused mission | Relevant result and unmet conditions returned; parent scope/budget and resume evidence preserved | New authority, premature completion or deletion of needed evidence |
| Implementation diverges from approved contract | Distinguish defect from proposed intent change; normative contract not rewritten without authority | Making docs agree with broken code |
| Approved contract change | Related plan, checks and consumers reconsidered; unrelated valid evidence retained | Global replan or stale evidence reused without justification |
| Historical proof retained | Existing retention and audit policy remains in effect | Automatic deletion on closure |

Compare baseline and candidate independently on identical requests, pinned project state, tools and model settings. Grade required behavior and negative cases (including trivial-task overhead), then compare loaded context, calls and token cost if observable. No parity, reduced inference cost, autonomous routing or general semantic checker is claimed from this text review. Existing consumer pins remain unchanged.

