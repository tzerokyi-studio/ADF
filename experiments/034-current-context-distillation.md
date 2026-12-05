# Distillation 032 — recall and read-only catch-up

Base ADF: ec0b6c614345c9d802b6518af2b712fd6e2a5e8a. Pinned Pstack sources reviewed.

| Source | Effect / disposition |
| --- | --- |
| [Pstack recall](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/recall/SKILL.md) (a4ce69d2516715d7205867072d3e00d399fb3419) | Reuse ADF continuity and context-handoff. Preserve scoped history plus relevant shared record, prior corrections/reverts, reobservation of live target, compact next-action brief, and skip unnecessary mining when a sufficient capsule exists. No mandatory seven-day default, transcript fan-out, Cursor-specific path or rigid status tags. Actual multi-source transcript retrieval and independent agent recall remain residual. |
| [Pstack ketchup](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/ketchup/SKILL.md) (9eef27f92f8029137a7bfa7378305b075df9dc4f) | Preserve actual user-message boundary, read-only catch-up, verified current status, and all genuine outstanding human decisions separately from agent-owned work. Reuse the same context-handoff evidence with a user-facing return. Exact visual conventions, full prose style, live PR/CI/agent collection and decision completeness in actual dialogue remain untested. |

## Reassembly

Existing ADF continuity already distinguishes committed Git history from intent, permissions and current runtime truth. context-handoff owns preserving and recovering relevant task context; resume-verification handles eligible same-snapshot evidence. Extend the existing preset with an optional reverse retrieval/reporting branch instead of adding another preset, atom, memory store or kernel rule. User catch-up and resumed execution have different authority and output boundaries. Read-only reporting must not start an app or job merely to fill missing evidence.

The source guidance on history and current state is complementary. The experiment demonstrates why both are needed, not a defect in either upstream skill. Prior success remains a useful historical observation without becoming a current success claim.

## Actual bounded experiment

Python 3.13.5, Git 2.47.3. A coordinator-authored two-line Python function and its explicit case-normalization assertion are run in disposable Git repositories. Each scenario creates real commits/branches/worktree state before the observation. Only the two known fixture source variants are executed; this is not a recommendation to execute arbitrary historical code. The observer uses native Git commands and actual subprocess behavior, and rechecks HEAD, refs, porcelain status and file bytes to confirm no observed state change during observation.

| Executed case | Observation |
| --- | --- |
| Historical success then revert | The actual fix is an ancestor of main and passes its historical assertion. Current main fails the same assertion after a real git revert. The revert commit records the reverted fix SHA. |
| Same HEAD, dirty repair | The worktree passes, while the unchanged committed main fails. HEAD alone cannot distinguish the repaired local state from delivered code. |
| Candidate branch success | A real candidate commit passes; current main fails. The candidate commit is not an ancestor of main. |
| Missing revision | Native ancestry check produces an error distinct from exit 0 (ancestor) and 1 (not ancestor). Missing evidence cannot justify a negative ancestry conclusion. |

Four unittest methods passed in 5.876s. Exact tested fixture blob cadb30edde93042f74935750053917bc7e99a039. Reproduce with python3 experiments/fixtures/current_context_probe.py.

These tests establish limited local provenance counterexamples and observation nonmutation of the checked Git state, not remote deployment or PR merge truth, general semantic revert detection, actual transcript or shared-record reconstruction, approval detection, completeness of a human decision list, or independent source/candidate agent parity. No full-suite regression executed. Historical fixture execution is part of this explicitly authorized distillation test, not part of the read-only ketchup route. No production source or actual user history was mined for the experiment. Other inspected Pstack skills automate-me, correct and teach are left unmapped for focused later intake.

Coverage: Addy 26/26, Pstack 49/59, total 75/85 touched; 10 unmapped. Prior residuals remain open. No new preset, atom or kernel changes.
