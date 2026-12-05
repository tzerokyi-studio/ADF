# Distillation 031 — parallel coverage and custom workflow composition

Base ADF: 85a6e6b9779acf72d9a94dfeca2b65ebd4f8f580. Pinned sources inspected.

| Source | Effect / disposition |
| --- | --- |
| [Pstack swarm](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/swarm/SKILL.md) (cf1deb77e2c7b83f9bda0551430ea166bf062977) | Preserve frozen required coverage, self-contained slice contracts, exact subject/method matching, independently assessed results, bounded replacement of invalid results, visible gaps and consolidated findings. Reuse existing batch-plan and read-only resume rules. Actual cloud/local subagent dispatch, model configuration, independent agents, races and first-pass/rank-all/best-of selection remain residual. |
| [Pstack figure-it-out](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/figure-it-out/SKILL.md) (625a53c4d8be54dcca071952859aeaa1e0ccff9c) | Reuse ADF mission framing, condition-driven composition, scoped verification, feedback and existing evidence ownership rather than importing a second general-purpose workflow. The fixture applies a narrow explicit predicate and actual checks on isolated slices. Large migration, risk-first sequencing effectiveness, delegated judge, mandatory upfront playbook/audit trail, long-running hypothesis loop and whole-product acceptance remain untested. |

## Reassembly

COMPOSITION.md and ADF.md already define conditional construction of a route when a suitable preset is absent. batch-plan validates declared independence and its resume mode keeps matching read-only PASS receipts while preserving pending units, including unresolved failure. Do not create another graph engine, aggregator or task store. The missing reusable connection is scoped fan-out and evidence reconciliation before interpreting coverage. One candidate preset, no new atomic node or kernel change.

The local coordinator determines the actual observation and applies the declared known-answer check; the worker merely emits the observed value and identities. A matching receipt alone is not proof of authenticity or correctness. The planner does not authenticate the worker, discover semantic slices, or establish parent acceptance. All workers in this fixture are trusted code, read-only, and run locally.

## Actual bounded experiment

Python 3.13.5 and Git 2.47.3. Existing batch_plan.py and evidence_json.py match pinned blobs f054d338c598657aba37876d2133eb3a6b3c6aa5 and 2f1fbc3dcc03317f25d33c79f73ecb786bb73609. Three required keys a/b/c have independently specified known answers (10/20/30); the actual target bytes and worker-script bytes are hashed before launching. The fixture launches all three subprocesses before draining them, checks their returned slice/value/identity and gives the existing batch-plan CLI genuine observation receipts bound to its returned resume contract. The subject and method hashes are checked again after collection. Invalid/missing receipts get at most one replacement attempt under this fixture policy. Known failures are not silently retried.

| Executed case | Actual observation |
| --- | --- |
| Complete coverage | Three worker results match; actual planner returns NO_PENDING and all three reused. |
| Defect plus dropout | Actual a value is 99; b process fails on both attempts due to absent key; c passes. Planner retains a as unresolved failure, b as missing/unknown, and reuses c only. |
| Stale target | A worker returns the expected b value from different actual target bytes; rejected twice, b remains a gap. |
| Method mismatch | A modified worker script returns the right c value with a different script digest; rejected, one replacement with the expected script completes the plan. |
| Wrong slice | Actual worker returns a rather than assigned b; rejected twice, b remains pending despite other green results. |

Five unittest methods passed in 13.941 s. Exact tested fixture blob b593f51370a874c9955501c269631739511969d3. Reproduce with python3 experiments/fixtures/parallel_coverage_probe.py.

No new deterministic verification interpreter is justified by this narrow case. The fixture's ordinary JSON decoding and self-reported identity are limited to trusted local worker output; they are not hostile-input or provenance security checks. A read-only frozen single-file scenario does not prove shared-resource isolation for arbitrary writers or live state, independent agent reasoning, measurement comparability, performance gain, real race semantics or remote dispatch. No full-suite regression or independent source/candidate agent parity executed. The experiment verifies coverage mechanics rather than the whole upstream workflows. The separately read recall skill remains unmapped pending its own focused intake.

Coverage: Addy 26/26, Pstack 47/59, total 73/85 touched; 12 unmapped. Earlier residuals remain open.
