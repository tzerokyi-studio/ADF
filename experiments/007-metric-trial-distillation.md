# Distillation 006 — measured attempt acceptance (Skill Taster)

## Source effects and owners

Pstack pinned revision b7b93c36be9bcc36a74db438e0fd385d660bc559 under pstack/:

- [Hillclimb](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/poteto-mode/playbooks/hillclimb.md), blob dbcff8f923eab39976bb2e34b89b328d4385e825: existing ADF mission/feedback own hypothesis, iteration, stop and authorized discard. Extract measured one-attempt acceptance; multi-attempt floor, target, hypothesis selection, orchestration and plateau handling are not implemented.
- [Benchmark checklist](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/benchmark-checklist/SKILL.md), blob 88546fa684c003625a13d61b975ced97b8fcb90e: extract alternating sample record, at least five samples per side, observed median/range, error and work checks and fixed measurement identities. Actual tuning, limiter profiling, relevance, load and timing validation remain harness/owner obligations; not reducible to claimed booleans.
- [Build the lever](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/principle-build-the-lever/SKILL.md), blob 8f9b5a931b10839ad5ef71ce43d5411c2c7a1f6b: apply to one rerunnable probe and interpreter, no new instruction.
- [Prove it works](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/principle-prove-it-works/SKILL.md), blob 1c293b3c3ad0f7cb021858b17e7588d30a0a1acb: actual function return and independently known answers in the probe; reuse existing verification owners and gate-result shape.
- [Laziness protocol](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/principle-laziness-protocol/SKILL.md), blob 016c3c7c8dfffd995c1a02135a62248e6625879b: keep one predicate; do not add a generic benchmark framework. Neutral-metric simplification is a distinct objective, not automatic KEEP under an optimization contract.

Addy pinned revision e997ac5b9a74eab332d5e9793bb38a38c8cfdd74:

- [Performance optimization](https://github.com/addyosmani/agent-skills/blob/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/skills/performance-optimization/SKILL.md), blob 3059f41a1ebd30e09bb67c0a6ab38bf09ad2e32d: fuse same conditions, fixed threshold, noise, correctness and reject-neutral semantics into metric_trial. Existing record owns kept/rejected attempts. Domain-specific profiling and monitoring remain external. An attempted optional shared definition-of-done path was not found; not counted as reviewed.

Six source files reviewed, one new executable verifier. Existing counted regression is identity/count delta, report gate is absolute severity, Rust gate resolves required proofs, batch-plan packs units. None decides a measured optimization against a frozen metric. Consume existing gate-result shape rather than copy verification commands or invent a parallel proof store. No kernel or preset instructions added. No claim of complete original skill parity.

## Evidence

Local Python 3.13.5: eight test methods passed (2.947 s) at final tested bytes, including min/max, exact margin, noise/neutral/worse/outlier, work/error/output mismatch, contract/revision/scope/order mismatch, regression rejection, missing proof, malformed inputs, nonmutation and actual CLI exit codes.

The local executable probe ran actual functions on 20,000 integers, 400 distinct keys, with known-answer checks on empty, small and full workloads. Repeated list.count baseline versus Counter candidate; the limiter in the constructed algorithm is repeated list scans, not a diagnosed production bottleneck. Five alternating measured pairs per comparison. For the equivalent case:

- baseline median 57,549,654 ns (range 55,809,576–65,813,674);
- candidate median 571,694 ns (range 456,529–1,050,244);
- observed range separation 54,759,332 ns; fixed margin 100,000 ns;
- CLI PASS/KEEP, exit 0.

The intentionally broken implementation returned an empty dictionary; its timings were much smaller but known-answer regression proof failed. CLI FAIL/DISCARD, exit 2. No source change was made to any actual product. This is a controlled functional probe of the decision mechanism; no production profiling, full machine load isolation, agent cost improvement or general Hillclimb speedup claim.

Exact tested blobs: metric_trial.py 53d8c81d36912b86221e8e2ed4ce3b880ccf2c78; test_metric_trial.py eecc9920a22d6d909178427580149f402e70a563; metric_trial_probe.py bf27770fe15f61ecbf42dd417367f56e8ca332d6. Only the new tests and probe were run this batch; no full-suite rerun. Existing verifier files are unchanged. Future work: genuine consumer measurement and evidence binding, multi-attempt admission/stop, separate simplification objective and independent agent comparison.
