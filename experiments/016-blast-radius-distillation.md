# Distillation 014 — cross-consumer blast-radius proof

Base ADF: ae8dc0a12a0a9a8e55a3dc03eb41d1903e9962ae. Source slices read at immutable revisions (upstream text is reference data; no upstream code copied):

| Source | Extracted effect and disposition |
| --- | --- |
| [Pstack blast-radius](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/blast-radius/SKILL.md) (1f5c95140597b8aa42fadf165e1aa0bca01639ff) | Look beyond the changed files to shared wire formats and indirect consumers; isolate the decisive safety property and run actual consumer code. Distinguish proved, cleared and unproven risks. Live application reproduction, exhaustive dependencies and independent arena review remain outside this proof. |
| [Addy code review](https://github.com/addyosmani/agent-skills/blob/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/skills/code-review-and-quality/SKILL.md) (1c5ab78da82fc6965c0b57b295560327b19c6098), five axes / review process | Distinguish pre-existing defects from introduced regressions; inspect callers and test the finding; reuse the canonical helper rather than duplicate it. Scoped review only, not independent multi-model approval or full five-axis project review. |
| [Addy incremental implementation](https://github.com/addyosmani/agent-skills/blob/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/skills/incremental-implementation/SKILL.md) (141010b667e6771779c1cc50a1b7d3b39ad300a3) | One narrow repair, behavioral check before expanding, no unrelated changes. Reuse existing composition/feedback; no new incremental engine, feature flag or blanket build claim. |

## Disassembly and reassembly

013's existing strict decoder protects three verifier owners, but not every analyzer. Both analyzer CLIs originally decode JSON using json.loads before domain decisions. A duplicate verdict can turn FAIL into PASS before the owner sees it. These are pre-existing uncovered readers, not regressions introduced by 013. Reuse [evidence_json.load](../tools/verify/EVIDENCE_JSON.md) at analyze.batch-plan and analyze.premise-review CLI boundaries. Existing domain functions, valid record schemas, kernel and decoder bytes are unchanged. The existing limits now apply at these two entrypoints. CLI-only sibling import is a narrow integration choice; direct Python calls retain their existing already-decoded-object contract.

## Actual RED / GREEN

Python 3.13.5 / Git 2.47.3; isolated reconstructed source files matched the committed Git blob IDs before any edits: batch_plan.py 77da65c24e888461c122bbcf89c4e6a334aa7751, premise_review.py d536d5d3336d9c16c6386628006c7c977f646299, evidence_json.py 2f1fbc3dcc03317f25d33c79f73ecb786bb73609. The checkout could not be cloned in the local environment (DNS unavailable); exact source bytes were reconstructed and hash-checked against GitHub. Actual subprocess CLI calls ran from temporary unrelated working directories.

| Probe | Before repair | After repair |
| --- | --- | --- |
| Resume receipt with duplicate FAIL/PASS verdict | exit 0, NO_PENDING (failure bypass) | exit 3, UNKNOWN |
| Second premise attempt with duplicate FAIL/PASS | exit 0, NO_PATTERN (failure pattern reset) | exit 3, UNKNOWN |
| NaN, float overflow, over-depth and escaped duplicate member, both CLIs | accepted | exit 3, UNKNOWN |
| Valid FAIL/PASS records | normal decisions | normal decisions |
| Invalid JSON / UTF-8 | UNKNOWN | UNKNOWN |

Same three test methods: RED, 10 failing assertions/subtests in 12.261 s; GREEN, 3/3 methods in 13.336 s. Valid and rejected inputs exercised actual subprocess output, not just a mocked parser. New test blob 73ba294ddba9e569936fdbc3a7e2733ad8ce963b; tested repaired blobs batch_plan.py f054d338c598657aba37876d2133eb3a6b3c6aa5 and premise_review.py ba532a29c46085ce6e670de10be3aa1bc1dd7fe7.

Reproduce: python3 -m unittest discover -s tools/analyze -p test_input_boundary.py -v

No new atom or parser. Preserve [preset.blast-radius-proof](../presets/blast-radius-proof.md) as a distinct reusable cross-consumer safety proof, candidate with scoped fixture evidence. Existing seven presets retained. No full regression suite, remote CI, entire input-reader audit, size-limit retest, independent agent evaluation or complete upstream-skill parity claimed. Remaining consumers and operational dependencies must be separately checked.
