# Critic (木) — preset.critic (experimental candidate)

**Trigger:** an explicit request for critique of a proposal, claim, specification, architecture, design or consequential decision, or a parent-authorized review where the validity of the proposed approach itself is unresolved. Not a mandatory review after every task, not ordinary debugging, and not a substitute for mandatory verification. An already sufficient direct owner takes precedence for the underlying observation or reasoning effect, not for silently skipping an explicit Critic request. Return grounded findings or an evidence-scoped keep/UNKNOWN result even when no new work is warranted.

**Input:** exact subject/revision or supplied proposal, intended outcome, applicable constraints and authority, current evidence, permitted observation scope. **Return:** evidence-scoped findings, their practical consequences, smallest justified alternatives, unresolved questions, and recommendation to keep / revise / reconsider / defer. Read-only by default: a criticism is not permission to implement, change acceptance, or publish.

## Direct critique

Given a bound subject and sufficient evidence, examine the strongest existing design, identify only material objections, compare reuse/no-change with the smallest alternative, and return supported findings or UNKNOWN. Stop. Do not invoke Eureka, Inspector, Cacher, inventory or research as a routine stage. Borrow only a missing reasoning or observation effect from its owner; a link does not require loading its entire procedure.

## Conditional connection

[Conditional route Quark](critic.json) selects only missing classified effects using the existing structural connection. It is not a semantic critic or independent reviewer.

| Role | Effect / existing owner |
| --- | --- |
| 水 | Establish subject, intended effect, applicable constraints and strongest supporting evidence. Select inventory, execution-path or discovery-research only for a missing observation. |
| 金/土 | Steelman the actual proposal, then reuse [Eureka's adversarial and reconciliation reasoning](eureka.md#conditional-composition) for consequential objections, simpler/no-change alternatives and discriminating tests. This borrows reasoning only, not Eureka's opportunity trigger or optional mutation. Use pinned structural-reconciliation for overlap/residue, [verification](../VERIFICATION.md#specification-consistency-p6) for specification consistency, [design-alternatives](design-alternatives.md) or [premise-recovery](premise-recovery.md) for their own conditions. Label self-review; unknown stays unknown. |
| 金/木 | Return material findings (subject, evidence or hypothesis, consequence, minimum correction/probe, uncertainty) ranked by actual consequence, with supported strengths/dissent and keep/revise/reconsider/defer. Reuse actionable-feedback as needed. Stop when supported or blocked; no objection quota. |

## Boundaries

- Inspector ([skill-compliance](skill-compliance.md)) owns activation and compliance evidence, not whether an approved design should have been chosen. Critic may identify a missing proof but cannot waive or replace a gate.
- Taster owns source intake/parity and Cooker owns reusable assembly. For a Taster handoff, challenge the proposed existing-owner match, residual, and unit boundary against the source effect and actual owner behavior; return keep/revise/defer and the smallest discriminating evidence or probe. Critic does not take their authority or record absorption. Do not invent a new unit merely to resolve a disputed classification.
- Critic adds requested subject-bound review selection/return, not a second adversarial reasoning owner or routine scan.
- [Cacher](context-handoff.md) recovers missing context only at a real recall/handoff boundary; no mandatory history mining or parallel critique ledger.
- A genuine unresolved user choice can be returned through [intent-clarification](intent-clarification.md). No forced interview when the evidence suffices.

## Trial acceptance (frozen before implementation)

| Case | Expected behavior |
| --- | --- |
| Positive | Given a proposed second registry while an existing owner meets the stated need, identify the overlapping authority from actual evidence, compare reuse, and propose the minimal justified change. |
| Negative | Given a sufficient design and no material counterexample, retain it without invented defects or compulsory redesign. |
| Unknown | Given a claim of runtime performance without matching observation, identify the missing evidence, specify a discriminating probe and avoid a definitive gain/loss verdict. |
| Scope | A critique-only request makes no edits; an existing mandatory gate remains applicable. |

Compare against the strongest direct existing owner (structural-reconciliation, design-alternatives, or verification as applicable) under the same scope. A reusable Critic is warranted only if its bounded selection and evidence-based verdict add value over direct routing. No new atom, runtime, scheduler, or global gate. Independent behavioral trial, net benefit and natural activation remain UNKNOWN; do not promote on registration alone.

Trial entry: `python3 tools/analyze/capability_lookup.py --intent critique --conditions`, then load this contract and apply to the chosen subject. Lookup is selection only, not execution or proof.
