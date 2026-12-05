# Distillation 034 — meaning-preserving explanation and comment review

Base ADF: df62b5e47949dcafe408e9aa7a01560d3c4b6a01. Pinned Pstack sources reviewed.

| Source | Effect / disposition |
| --- | --- |
| [bro](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/bro/SKILL.md) (b1701b778639c08bfc306291d70170c525c66a68) | Reuse plain-language restatement with technical meaning intact. |
| [unslop](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/unslop/SKILL.md) (583fe48499c8f8f71bd2deef4228d1f0129c03c7) | Preserve concrete mechanisms, consistent terminology and removal of filler. Do not import an English word blacklist, punctuation policy or prohibition on requested metaphors/emojis as global rules; preserve intended tone and evidential qualifiers. Exact stylistic parity remains untested. |
| [teach](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/teach/SKILL.md) (6146b65c4543af52c2693e844fc0ac4e4c010fae) | Combine existing mechanism and rationale exploration, adapt detail to the actual question, preserve uncertainty and keep explanation read-only. Separate real agent invocations, progressive diagrams and comprehension evaluation remain untested. |
| [how](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/how/SKILL.md) (dbddbecf2a911a5216c3a611f20bf95db809a938), [why](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/why/SKILL.md) (99397830ddc11c8d7118272a4a3b2e59c8803891) | Reuse the already established separation of code mechanism and recorded motivation. Missing historical motivation stays unknown. |
| [no-comments](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/no-comments/SKILL.md) (1789564454c627cb8d4ee8580822d7e368cef122), [comment-sicko](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/agents/comment-sicko.md) (14c2402f3d8c81b39d75747d6eb892f343e6a903) | Preserve useful detection of redundant narration and structural remedies for recurring workarounds; reject deletion on uncertainty and removal of unenforced constraints by default. Preserve legal/public contract/externally forced constraints and machine-consumed directives. No independent comment agent, automated deletion or broad refactor executed. |

## Reassembly

Existing documentation-reconcile owns source-grounded prose and retention of qualifiers. Add a conditional explanation/comment-review branch there; reuse Eureka for authorized structural encoding rather than inventing a second prose engine or comment linter. Improve the actual batch-plan contract with an explicit example of exact resource-name matching. The planner and its behavior are unchanged. No new atom, preset or kernel change.

## Actual checks

Python 3.13.5, Git 2.47.3. Local existing batch_plan.py and evidence_json.py verified against Git blobs f054d338c598657aba37876d2133eb3a6b3c6aa5 and 2f1fbc3dcc03317f25d33c79f73ecb786bb73609. Coordinator manually wrote the concise explanation in BATCH_PLAN.md. Its material claims are checked against the actual CLI, not a semantic text grader.

| Executed case | Observation |
| --- | --- |
| Exact domain names | Write dir and read dir produces no independent pair. Write dir and read dir/file produces an independent pair because the planner does not infer parent paths. Caller must model the shared resource. This is the existing contract, not a planner defect. |
| Unknown footprint | Unrelated read name yields no independent pair with incomplete footprint; complete declared footprint allows advice. No actual scheduling or execution proof. |
| Machine-consumed comment | A synthetic Python source with a Latin-1 coding declaration actually runs and prints the expected text. Deleting only the declaration causes SyntaxError; restoring it restores output. This demonstrates why syntax alone is insufficient to classify a comment as removable. It is not an observed output of the upstream comment agent. |

Three unittest methods passed in 4.796s. Exact tested fixture blob b44350e1d854a9184ad4802c19a079298f322183. Reproduce at the pinned planner revision with python3 experiments/fixtures/plain_explanation_probe.py. The fixture asserts exact planner/helper identities; if they change, review its relevance before updating the pins.

No independent agent test, actual reader comprehension trial, generic semantic prose checker, repository-wide comment audit, upstream agent execution or full regression suite. The comment-deletion policy refinement is a chosen boundary, not a measured improvement in model behavior. No product comments deleted.

Coverage: Addy 26/26, Pstack 55/59, total 81/85 touched; four unmapped. Earlier residuals remain open; contact is not complete absorption.
