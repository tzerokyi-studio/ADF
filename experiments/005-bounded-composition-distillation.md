# Distillation 004 — bounded composition (Skill Taster)

## Sources and atom dispositions

Addy pinned revision e997ac5b9a74eab332d5e9793bb38a38c8cfdd74:

- [planning-and-task-breakdown](https://github.com/addyosmani/agent-skills/blob/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/skills/planning-and-task-breakdown/SKILL.md): reuse existing mission and dependency composition; extract acceptance-preserving boundaries and conditional budget packing. Semantic vertical slicing remains reasoning, not a file-count algorithm. No default duplicate task tracker, mandatory plan mode, file-count cutoff or blanket human review.
- [planning eval](https://github.com/addyosmani/agent-skills/blob/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/evals/cases/planning-and-task-breakdown.json): retain as reference for future agent evaluation. Current tests cover ordered units and acceptance presence, not the semantic quality of a generated vertical plan.
- [incremental-implementation](https://github.com/addyosmani/agent-skills/blob/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/skills/incremental-implementation/SKILL.md): reuse existing verified state, prerequisites, scope and evidence invalidation. Contract-first independent pair is tested; risk-first probing remains a judgment. No unconditional rebuild/commit for every file or fixed 100-line boundary.

Pstack pinned revision b7b93c36be9bcc36a74db438e0fd385d660bc559 under pstack/:

- [multi-phase-plan](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/poteto-mode/playbooks/multi-phase-plan.md): reuse plan-only mission boundary and local acceptance, extract dependency constraints; no mandatory PR decomposition, performance or live checks outside the actual acceptance scope.
- [guard-context-window](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/principle-guard-the-context-window/SKILL.md): scoped costs and optional limits; time-budget implementation only, not automatic token accounting or subagent delegation.
- [separate-before-serializing-shared-state](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/principle-separate-before-serializing-shared-state/SKILL.md): preserve read/write conflict and unknown-footprint boundaries in pairwise advice. Resource isolation and actual locks remain execution concerns.
- [sequence-verifiable-units](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/principle-sequence-verifiable-units/SKILL.md): reuse existing condition-driven verification, preserve whole declared units and ordering. No extra workflow stage.

Seven source files reviewed; only the deterministic slice is implemented. No claim of full upstream skill parity, independent agent trial or copied upstream implementation.

## Evidence

Python 3.13.5, local: 8/8 tests for single, split, unknown, dependency ordering, shared-resource conflicts, incomplete footprints, deterministic output and actual CLI exit handling. Exact blobs batch_plan.py 30ce7eaa1fff6d7c78c782ee67697624052c5720, test_batch_plan.py e8b41fc7a0e8d7cf8e5a2425fb5df9ab7219185e.

Practical probe on the existing local Floor Guard integration tree: test_report_gate 6/6 (wall 3.95 s), test_rust_gate 10/10 (wall 4.65 s). Both run separately via unittest. Feeding the observed durations as estimates yields SPLIT at an illustrative 6000 ms budget and SINGLE at 10000 ms; unknown resource footprints give no independent pairs. This is conditional packing replay, not execution under an enforced deadline or proof of speedup. A streaming shell probe was unavailable in this host, so only two real suites were measured synchronously; no complete suite timing or context bottleneck diagnosis.

The branch is optional and candidate. No scheduling, worker dispatch, actual parallelism, automatic semantic partition, token budget inference, or new evidence store. No kernel text added. The parent ADF loop still owns progress and evidence after a tool timeout.
