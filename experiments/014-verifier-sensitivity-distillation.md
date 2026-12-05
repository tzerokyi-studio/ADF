# Distillation 012 — verifier sensitivity (Skill Taster)

Four upstream sources read at immutable revisions. Preserve the distinct verified composition rather than introduce a generic mutation runner or duplicate evidence checker.

| Source | Effect / disposition |
| --- | --- |
| [Addy TDD](https://github.com/addyosmani/agent-skills/blob/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/skills/test-driven-development/SKILL.md) (aa28050a4533a06fdd02e50102649705878e0b24) | Capture a failing behavioral test for the actual defect; use the owner's test runner and known outcome, then require a green restoration. Reuse existing ADF feedback and test obligations. Full TDD implementation workflows, browser testing, and test resource classification are not automated here. |
| [Pstack maintain-verification](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/maintain-verification-skill/SKILL.md) (a2680b91fead45a0b4963d8c367a854956bea59d) | Preserve verification-vs-product distinction and rerun actual verification. Live feature-map coverage, health checks, session lifecycle and harness-gap maintenance remain separate unimplemented effects. |
| [Pstack maintain-formal-verification](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/maintain-formal-verification-skill/SKILL.md) (5d2f7f2228a3b771ca5b03124fc265ddfc53c5fc) | Verify a deliberately broken property can fail, discard the defect, preserve bounds and unchanged promise, distinguish stale verification from real bug. Reuse existing source identity and Git observation. Formal model synchronization, counterexample replay and sync-commit maintenance remain reasoning/verification tasks, not implemented engines. |
| [Pstack test behavior not implementation](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/principle-test-behavior-not-implementation/SKILL.md) (094b9427aa64294afd64d83e9495a5ee303631e0) | Directly test the same observable contract against a faulty and an equivalent internal expression. Preserve a behavior test that distinguishes the two, not a check of internal call order. |

New reusable recipe: preset.verifier-sensitivity. No new atom, schema, mandatory kernel instruction, mutation runtime or alternate evidence store. Existing verify.source-anchor, standard unittest, native Git and parent feedback suffice for the demonstrated composition. Existing measured-improvement is not a substitute: this recipe tests the sensitivity of a verifier, not a performance candidate.

## Actual local evidence

Base ADF commit fbf951d65608a5fc39de50fd0944d3b7295c9b50. Local copies checked against committed blob IDs:
- source_anchor.py fda784785d969b2f9d2b4a77595d2cbe896b578b
- git_delta.py 648ab02c6748c320ca0ae118aa2e3f392f158869
- test_source_anchor.py 0df0693df2b7cbcaf3088a416554c6bd7e9d4e0c

Python 3.13.5, Git 2.47.3. The first broader probe invocation (three complete seven-test suite runs) exceeded the execution time limit; no successful result claimed. Reduced to the single named test for the four-state sensitivity proof, and ran the existing seven-test source-anchor suite separately: 7/7, 11.454 s. The final probe additionally requires restored anchor exit 0 and was executed after that edit.

The actual fixture copies the three original files into a temporary Git repository. The deliberate defect compares only cited lines instead of the complete file; the original test changes content outside the cited range and expects FAIL. An independent invocation of the unchanged original checker observes changed implementation bytes and unchanged test bytes. The neutral rewrite changes equality to the negation of inequality, preserving the compared byte values. Final restoration verifies identical Git tree and exact file bytes in both the disposable and original locations.

| Stage | Actual focused unittest exit | Result |
| --- | --- | --- |
| Baseline | 0 | PASS |
| Deliberate defect | 1 | One assertion failure: 'PASS' != 'FAIL'; not a tool crash |
| Equivalent internal expression | 0 | PASS |
| Exact restoration | 0 | PASS |

Actual original checker exits: changed source 2, unchanged test 0, restored source 0. Final fixture returned PASS. Temporary revisions (not durable repository objects): baseline 0ec096d31e2f9bf95677d0312258126fbb543c58; broken 7cee16d4a0794e2fc200f1a26b2456e59a8f9c48; equivalent 1d9dab872ce7d1d5ee285c13e168941bfa102c26; restored eeb15e0f8e3a4a3a3286249f7964ea9d2f25c471. Final probe blob b89ce8709e6a0f91e6e1ffe7e7dd95d7a5fcf031.

Reproduce with python3 experiments/fixtures/source_anchor_sensitivity.py. The original verifier and tests are unmodified. Evidence covers one focused fault, one equivalent expression and restoration; no whole-program equivalence, arbitrary mutation adequacy, formal-model sync, independent agent execution, full regression suite or cost reduction claimed. The recipe is candidate with scoped fixture evidence.
