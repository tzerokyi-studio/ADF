# Distillation 009 — refactoring and interface boundaries (Skill Taster)

Six upstream files reviewed (one is a previously reviewed source revisited for composition), plus the existing Rustify provider card. No new active node; apply the extracted effects to ADF itself.

| Source at immutable revision | Effect / disposition |
| --- | --- |
| [Addy code simplification](https://github.com/addyosmani/agent-skills/blob/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/skills/code-simplification/SKILL.md) (c4f794aa3fc63ea041989b30be7a3887c79c53ed) | Preserve output, errors and nonmutation across a focused refactor. Use the original unmodified test suite and direct old/new comparison. No automatic line-count or readability gate. |
| [Addy API/interface design](https://github.com/addyosmani/agent-skills/blob/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/skills/api-and-interface-design/SKILL.md) (ce58d72ed0ee6568400f36564c94becfaeede717) | Preserve existing plan record and result shapes; move resource normalization to validation. Atomic idempotency-key handling, retention, payload binding and state-changing APIs remain distinct pending effects. |
| [Pstack boundary discipline](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/principle-boundary-discipline/SKILL.md) (95b2209ce7d15ddbca7c2bf6ef3626ffdc8d595e) | Reuse the normalized footprint rather than reconstructing sets for every pair; retain existing conflicts helper for direct callers. |
| [Pstack subtract before add](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/principle-subtract-before-you-add/SKILL.md) (b8740ba6f06922d8e7ef3b23f9fb16e0fc4a876f) | Remove redundant ID set and duplicate resume output assembly. No new registry, workflow or runtime. |
| [Pstack refactoring](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/poteto-mode/playbooks/refactoring.md) (d4db06bb057f7b8a7df68d90896d9078a0656938) | Pin the real artifact and its behavior; compare original/candidate returns and exceptions; reuse existing metric-trial for measured acceptance. Reader-load judgment is not an automated metric. |
| [Pstack model the domain](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/principle-model-the-domain/SKILL.md) (88ba012f47bd51b2db0758c657610d56f871e1ba) | One graph identity map, one validated resource representation (None for incomplete footprint); avoid adding a type framework. |

Rustify provider card already identifies its bounded observation diff and record/replay owners. Do not create a competing general oracle. Cargo is unavailable in this local host; Rustify was inspected, not built/invoked. The Python probe is specific to the actual existing planner and reuses ADF's metric-trial. Broader semantic equivalence remains the existing owner's responsibility.

## Observed behavior and measurement

Original planner blob ac7267cd2774fc072466d1593e94b68a07a077a4; candidate 77da65c24e888461c122bbcf89c4e6a334aa7751. Existing test blob a0c7e6320aa00fe5cd37f7e8ecf83f4daa6c5173 unchanged. Python 3.13.5: baseline 14/14 (4.110 s), candidate 14/14 (3.663 s). Seeded 500 paired planner observations (including resume, generated dependency and resource sets, malformed cases): identical returned values or exception type/message, input hashes unchanged. Known-answer large fixture verifies one batch and all 16,110 independent pairs for 180 units with 80 shared read domains and one unique write domain each.

Five alternating timed calls per side, ns:
- baseline: 82245881, 81233611, 84398754, 81334315, 80479537
- candidate: 30621593, 25787375, 25679375, 25305124, 27911070

Median 81.334315 ms -> 25.787375 ms. Minimum observed baseline minus maximum observed candidate = 49.857944 ms, above fixed 1 ms margin. Existing metric-trial blob 53d8c81d36912b86221e8e2ed4ce3b880ccf2c78 returned PASS/KEEP for the measured fixture. Actual output digest and work count match. The benchmark represents a constructed high-fan-out planning workload, not typical agent execution or an end-to-end cost measurement. No profiler, full load isolation, statistical significance or full existing suite claim. More lines in the planner (14 net additions) trade a small helper boundary and one-time footprint storage for removal of repeated pairwise normalization; code size and actual reader load are not proven reduced.

Reproduce using trusted local source only (the fixture imports both Python modules; do not feed arbitrary upstream code). From an ADF checkout with the pinned baseline available:

```sh
git show e5d8a53b7b6aa3cff1f069d63962d7c926bd16fc:tools/analyze/batch_plan.py > /tmp/adf-batch-plan-baseline.py
git hash-object /tmp/adf-batch-plan-baseline.py
# expected ac7267cd2774fc072466d1593e94b68a07a077a4
python3 -m unittest discover -s tools/analyze -p test_batch_plan.py -v
python3 experiments/fixtures/batch_plan_refactor_probe.py /tmp/adf-batch-plan-baseline.py
```

Probe blob 25270d77ddb92ddb5522930b57da8e2c269d9694. Run Python without optimization flags so the fixture assertions are active. The measured decision is specific to the supplied observed fixture. Source skill parity outside these effects (including API schema compatibility, idempotency storage and independently assessed readability) remains unproven. ADF.md and the existing preset are unchanged.
