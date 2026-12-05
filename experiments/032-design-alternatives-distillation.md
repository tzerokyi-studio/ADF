# Distillation 030 — structural alternatives and read dependencies

Base ADF: 134ec35b7405683a4f67259e68a6497edf529a75. Pinned Pstack sources inspected.

| Source | Effect / disposition |
| --- | --- |
| [Pstack architect](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/architect/SKILL.md) (0c1a1338ff46497bf9086abab9dd9c44d244cd66) | Preserve materially different structural options, ownership, callers' knowledge and repeat-workaround signal. Large contested arena orchestration, actual module/type design quality and independent agents remain untested. |
| [Pstack exhaust-the-design-space](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/principle-exhaust-the-design-space/SKILL.md) (395a0839126bb231430a9c9da02ebab5422557d5) | Preserve actual competing prototypes when a design decision requires evidence. Adapt fixed 2–3 guidance to conditional sufficient comparison; the fixture uses three. UI feel and real visual comparison remain residual. |
| [Pstack foundational-thinking](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/principle-foundational-thinking/SKILL.md) (4571b23e34a5037d44c152d966e37650450c9724) | Preserve data-shape and access-pattern-first reasoning, including concurrent actors and shared invariants. Fixture directly exercises controlled stale observations with separate SQLite connections. CI/scaffold ordering and actual concurrent workload behavior remain residual. |
| [Pstack redesign-from-first-principles](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/principle-redesign-from-first-principles/SKILL.md) (5ca5246cbb0fa08884ce17b0d22c117ae1ad67b8) | Preserve reconsidering structure under a new foundational requirement, then incremental delivery and affected contract reconciliation. No actual product-wide rewrite or automatic reference migration executed. |

## Reassembly

Existing Eureka owns optional improvement discovery; measured-improvement owns quantitative comparison, spec-scope owns proposed capability decomposition, batch-plan already distinguishes declared read/write conflicts from independent execution. The distinct composition here is competing structural prototypes under the same requirements before choosing a costly design. Reuse the existing mission, verification and evidence rules. Add one candidate preset only. No new atom, state database, architecture engine, mandatory prototype stage or kernel change.

## Actual bounded experiment

Python 3.13.5, standard-library SQLite. Three coordinator-authored prototype update protocols use two actual connections to the same temporary SQLite database. Both actors read the same old snapshot; writes are deliberately sequenced in controlled stale-read interleavings. Each application checks and writes in a single BEGIN IMMEDIATE transaction. The experiment is deterministic, not a concurrent throughput or lock-contention test.

| Design | Two independent changes to a and b | Competing write to same key |
| --- | --- | --- |
| Whole snapshot overwrite | Both report success; earlier a change lost, final (1,2) instead of (2,2) | Not a safe candidate; separate same-key test not run for this already failing design |
| Whole snapshot version comparison | Second write rejected; fresh retry yields (2,2) | Rejects stale write |
| Scoped version comparison with declared read/write dependencies | Both independent updates accepted, final (2,2) | Rejects stale write |

A second invariant requires at least one worker to remain active. Each actor decides to stop itself based on the other still being active. Checking only the written key makes both updates succeed and leaves zero workers active. Including both read dependencies rejects the stale second update and leaves one active; whole snapshot comparison also rejects it. Thus narrower state writes are not sufficient for independence: the observation dependencies matter. Scoped comparison additionally rejects a stale update after a value changes and returns to its old value (revision rather than value equality), and a multi-key stale conflict leaves the entire state unchanged.

Five actual unittest methods passed in 0.087 s. Tested fixture blob 3f49a2e72e1d61542d397d570edb02da3b5a6fa2. Reproduce with python3 experiments/fixtures/design_space_probe.py.

## Decision and limitations

For the fixed-key fixture, scoped version checks preserve the declared invariants and avoid the observed unrelated retry when the full read dependency set is known. Whole-state comparison is the simpler conservative choice when dependencies cannot be bounded. The scoped design does not discover dependencies itself; incomplete read sets, newly inserted/deleted keys, predicate reads, external effects and unobserved writers are outside this proof. No generalized serializability, concurrency performance, real application migration or cost reduction claim. SQLite already serializes the write transactions here. No need to implement this toy store in ADF.

This is a concrete application of textual principles and a deliberately constructed counterexample, not proof of a bug in Pstack or independently generated source/candidate parity. No full-suite regression or independent agent trial executed. Coverage after this batch: Addy 26/26, Pstack 45/59, total 71/85 touched; 14 unmapped. All earlier residuals remain tracked.
