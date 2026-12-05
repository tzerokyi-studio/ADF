# Distillation 026 — specification scope and semantic dependency coverage

Base ADF: f5ee3fde3af0687e2fe9546967ebdb4429d9985b. Pinned sources reviewed.

| Source | Effect / disposition |
| --- | --- |
| [Addy spec-driven-development](https://github.com/addyosmani/agent-skills/blob/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/skills/spec-driven-development/SKILL.md) (b96b9f757adcff8c71ab9da3bce638791763a8fa) | Preserve conditional capability decomposition, stable module IDs, independently verifiable outcomes, direct dependencies and the applicable map approval boundary. Reuse ADF mission and composition instead of duplicating Specify/Plan/Tasks/Implement. Universal phase approvals, full spec authoring, delta-spec lifecycle, external spec tooling and automatic build orchestration remain separate/unverified. |
| [Addy spec eval](https://github.com/addyosmani/agent-skills/blob/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/evals/cases/spec-driven-development.json) (07887cc4846581357213335a5843d3b7026da992) | Apply a bounded manual example of case 2 using its actual portal brief. No independent agent grading; case 1 billing spec not executed. |
| [Pstack sharpen](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/sharpen/SKILL.md) (2a03402b704012a626e9351b4db9c05cfd3afd20) | Reuse source-grounded scope and evidence-based checks instead of increasing the task size. Full prompt rewriting and choice prototyping remain residual. |
| [Pstack interrogate](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/interrogate/SKILL.md) (169f5b478f4cb53a4c5ab6046576034b4b07cfe8) | Reference/application slice: a counterexample must be reproduced against the actual check, not just alleged. Multi-model adversaries, worktree fan-out and independent reviewer adjudication not executed. |

## Reassembly

MISSION.md already owns intent, scope, uncertainty and selective decomposition; COMPOSITION.md owns prerequisites and actual ordering. Existing batch-plan validates already declared graph order and resource footprints, not semantic dependency discovery. The useful missing composition is the proposal/approval boundary for a multi-capability spec plus a source-to-map check. One optional preset, no extra planner, atomic node, registry or kernel modification. A cycle should prompt examination of ownership/interface direction rather than mandatory merging of capabilities. This is a design refinement, not an independently demonstrated failure in the source skill.

## Actual evidence

Python 3.13.5, Git 2.47.3. Reconstructed [portal-brief.md](https://github.com/addyosmani/agent-skills/blob/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/evals/fixtures/spec-driven-development-decomposition/portal-brief.md) and checked its exact Git blob c8ecafe9918f2b7249337acc646e3ae3a5d97a21. Existing local batch_plan.py and evidence_json.py match pinned blobs f054d338c598657aba37876d2133eb3a6b3c6aa5 and 2f1fbc3dcc03317f25d33c79f73ecb786bb73609. Manually extracted four modules and direct dependency constraints from the brief: identity; billing depends on identity; notifications depends on identity and billing; reporting depends on billing and notifications. Acceptance statements and reviewer assignments are proposed based on the brief, not approved specs.

| Actual test | Observation |
| --- | --- |
| Ordered plan | Existing CLI exit 0, SINGLE, ordered units, no independence claim because footprints are unknown; no approval or execution proof. |
| Missing semantic edge | Remove notifications' billing dependency; actual CLI still exit 0 and same ordered batch, while a brief-derived direct-edge comparison detects the omission. This is an intentional boundary of the existing planner, not a bug in its declared contract or proof of an upstream agent failure. |
| Cyclic/unknown dependency | Actual CLI returns UNKNOWN/3 for both. |
| Manual map-only proposal | Temporary Git repo contains unchanged original brief and exactly one untracked capability-map.md with proposed status, approval request and reviewer-specific acceptance. No module spec or implementation written. |

Four unittest methods passed in 3.459 s with the actual brief and existing CLI. Exact tested fixture blob c10f40f38c568fc93dac49d6e7112dd2d6003669. Reproduce from repository root using ADF_ADDY_PORTAL_BRIEF=/trusted/portal-brief.md python3 experiments/fixtures/spec_scope_probe.py. Without the pinned source fixture the manual-map method is skipped. ADF_BATCH_PLAN optionally points to the trusted existing planner path.

These tests exercise the actual planner and a coordinator-authored map, not a model's ability to infer requirements or enforce approval automatically. No independent agent/source parity or full-suite regression claimed. The semantic-edge counterexample is a scoped observation, not a generic semantic verifier. Preserve required approval where applicable, without imposing new review gates on already-authorized routine work. Coverage snapshot records intake contact (58/85), not full skill absorption.
