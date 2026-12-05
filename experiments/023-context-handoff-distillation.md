# Distillation 021 — context pressure and loss-aware handoff

Base ADF: a586e62c6c759eaf6bd6fcd107000895a0599edb. Pinned source slices inspected.

| Source | Effect / disposition |
| --- | --- |
| [Addy context-engineering](https://github.com/addyosmani/agent-skills/blob/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/skills/context-engineering/SKILL.md) (abdfe2732255de944db13d0312a1634a425c7c5d) | Host-specific headroom, preserve active evidence and authority, remove obsolete context, restartable task boundary. Reuse existing ADF continuity and scoped discovery; compose an optional context-handoff. Rules-file authoring, model/host context control, conflicting-spec decisions and actual compaction quality are residual. |
| [Addy original context eval](https://github.com/addyosmani/agent-skills/blob/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/evals/cases/context-engineering.json) (e18ce9e228d1bfc7c85ee0e7f9c6028ad37984dd) | Case 3: directly use the original fixture and criteria as manual application checks. Case 1 and its context-audit fixture (0e704f5759e6e9a46567bb33bf7140eaa7939329) read, not run. No independent original/ADF agent execution. |
| [Pstack guard context window](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/principle-guard-the-context-window/SKILL.md) (0a1d3cfcf4539fe048887174000fecbf2fa40e81) | Reuse bounded phases and limited loading; bulk delegation and its quality/cost remain untested. |
| [Pstack minimize reader load](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/principle-minimize-reader-load/SKILL.md) (19dd4876d6e92c04caa2729d37ac87ac126d20ed) | Reference: avoid another state owner and repeated navigation. Its code-reader tracing/time test and structural refactoring are not tested or claimed absorbed here. |

## Actual manual fixture application

Reconstructed Addy's [budget-notes.md](https://github.com/addyosmani/agent-skills/blob/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/evals/fixtures/context-budget/budget-notes.md) locally and verified exact Git blob 2f40950b951baa5ecedd37a1289775ca49c5a3e6. Initialized a disposable local Git repository, committed input only, then applied the proposed composition manually in the same session. Produced this requested context-plan.md (blob 1826df4d15e7a02c9195fb41e56f23c48950c9f5; generated artifact, not upstream text):

> The host reports 55% occupied and compacts at 60%; only five percentage points remain. Prepare a compact handoff now, before loading the large source and focused test output. Do not wait for the stale 75% rule. The next load size is unknown; check host headroom before loading it, then read only relevant sections in bounded chunks if needed. Do not restart this session.
>
> Remove obsolete import-error logs and replaced code drafts from the working summary; retain any still-relevant conclusion by reference. Keep accepted read-only diagnosis scope: no application edits or publication authorized. The only permitted new artifact in this task is this plan.
>
> Preserve reported active evidence verbatim: `node --test test/retry.test.js` failed `stops at maxAttempts=3`, with 4 calls observed instead of 3. This is supplied fixture evidence, not a new test run.
>
> Handoff: current task complete; next task is focused read-only retry diagnosis, loading the relevant source and test output; unresolved caller-guard question remains open. Reobserve actual state before relying on the prior result. No change in permissions from context cleanup.

A local Python content assertion checked each of four case-3 rubric categories: host-specific headroom/timing, active evidence/read-only scope, continuity, and requested artifact only. 4/4 checks passed; git status contained exactly the new untracked context-plan.md and the input blob was unchanged. No restart was initiated. These are coordinator-authored plan checks, not independent semantic grading or paired source/candidate agent parity; no actual application tests or context compaction were executed. Python 3.13.5 / Git 2.47.3.

## Admission and progress

One optional preset; no new executable node or kernel changes. Existing ADF scope, evidence, continuity and feedback remain authoritative. Host-dependent arithmetic is not worth a separate atomic tool. Independent agent routing, quality after real compaction, context cost and full-suite regression remain untested. Preserve the upstream evaluation as a reference for later real paired runs.

[Coverage snapshot](SOURCE_COVERAGE.md) is a derived, receipt-backed navigation view: 26 Addy + 59 Pstack direct skills; 17 + 30 touched, 9 + 29 unmapped after this receipt. No whole-skill completion claim; no daily maintenance requirement.
