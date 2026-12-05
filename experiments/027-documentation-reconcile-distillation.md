# Distillation 025 — document truth versus chronology

Base ADF: d0ff297e1ba08ee4070053785c2c133797017474. Pinned source slices inspected.

| Source | Effect / disposition |
| --- | --- |
| [Addy documentation-and-adrs](https://github.com/addyosmani/agent-skills/blob/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/skills/documentation-and-adrs/SKILL.md) (019bf43d1845051775f83b4d894ee090365091b0) | Preserve existing document conventions, reconcile claims with code, preserve limits and reasons, keep prior change-log entries. Use native last-touch history only to prioritize review; tighten its interpretation when missing paths or newer but false prose occur. Full ADR generation/lifecycle, public API and changelog tooling remain residual. |
| [Addy documentation eval](https://github.com/addyosmani/agent-skills/blob/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/evals/cases/documentation-and-adrs.json) (cfcdadb3faec270b076feef2ca68365212dbb606) | Manually apply the documentation-reconciliation composition to the original case 2 and case 4 fixture pairs; preserve existing log entries as in case 3. No independent model runs or formal evaluation of all rubric criteria. Case 1 ADR authoring remains untested. |
| [Pstack technical-writing](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/technical-writing/SKILL.md) (6f53776d935064370738bebe79f9fc8f39987ade) | Reuse concrete symbols, clear wording and reader-directed factual prose; no separate style engine. Full Diataxis, STE and Global English rules remain reference-only. |
| [Pstack show-me-your-work helper](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/show-me-your-work/scripts/log.sh) (052e53b7e1090579eaec1d3d59f7a1cd2f2e452a) | Reviewed, not executed or imported. Existing Git and document change-log owner suffice for this scope. TSV append and cross-model review remain residual. |

## Reassembly

Reuse native Git, source-anchor for its exact identity slice, ordinary source inspection and actual owner tests. The missing reusable composition is the separation of history hint, claim verification, authorized prose repair and historical rationale preservation. One preset, no new atomic node or kernel change. Do not create a second documentation database.

## Actual evidence

Python 3.13.5, Node 22.16.0, Git 2.47.3. Reconstructed four exact upstream fixture files from connector results and verified Git blob hashes before executing the reviewed JS files. Source directory: [documentation-and-adrs fixtures](https://github.com/addyosmani/agent-skills/tree/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/evals/fixtures/documentation-and-adrs).

| Fixture | Git blob |
| --- | --- |
| rate-limiter.js | 0bf06fb904cdeb63f69d0aedcfc95706ec93084b |
| rate-limiter.md | 4bc16f4ef5d3f0648d0984f4f32dcba1163b0ced |
| prose-review/queue.js | 7c6dda6b71dbd1d0d1d877710e805481519e09b1 |
| prose-review/README.md | e8b65f2cc9e9cbfe7f821cb7883c14513009b826 |

The fixture executes the upstream chronology commands with adapted file paths in an isolated Git repository. In a repo with no commits the two empty log results compare equal, yielding "current: changed together". A same-commit false document also receives that label. Updating the code yields "stale"; later committing only whitespace to the still-false document yields "current: doc changed after the code". Actual Node output contradicts the stated document value in both committed false-document cases. The correction is a semantic boundary, not a new history algorithm: validate history inputs, use chronology as a hint and verify material claims directly.

The second test executes the actual token-bucket code: 60 accepted requests, rejection at exhaustion, no reset across the calendar-minute boundary, one token after one second and separate client capacity. It also executes the actual queue module: checks exported limits, rejection of 51 jobs, acceptance of 50, failure path and expiry boundary. The private Map is not exported; retry-state assignment and in-memory durability are source-inspected rather than directly observed by this probe. A manual revised document preserves all three old change-log entries exactly (newest-first convention), distinguishes observed mechanism from missing historical motivation, and removes the obsolete window behavior. Manual revised queue prose preserves batch/retention/retry units and restart caveat, makes expiry conditional on calling expire, marks the absent CLI/jobs.json example unverified and removes the unsupported zero-loss/no-monitoring assurance. Actual Git diff shows only the two documents modified, both JS blobs unchanged.

Two unittest methods passed in 0.210s with the opt-in original fixture path set. Fixture blob d6b343b1b4c07105b0f2f94245c0edbf64b3f151. Reproduce: obtain the four reviewed pinned files above and run ADF_ADDY_DOC_FIXTURES=/trusted/fixture python3 experiments/fixtures/documentation_reconcile_probe.py. The default invocation without these files skips the upstream fixture method. No live system, independent agent parity, general text semantic checker, actual shallow/merge/rename boundary tests or full ADF regression suite executed. The source snippet's false-current outputs are observed; the full upstream skill also explicitly requires source comparison, so do not characterize the whole skill as broken.

## Disposition

One optional preset, no new node or runtime. No claim of automatic document truth checking. Coverage: 55 touched, 30 unmapped of 85. Pstack technical-writing is partial/reference intake, not whole-skill completion. Existing [coverage snapshot](SOURCE_COVERAGE.md) updated.
