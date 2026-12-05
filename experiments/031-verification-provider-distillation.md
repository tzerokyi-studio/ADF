# Distillation 029 — project-owned verification entry and actual side effects

Base ADF: 7fb634991810b97655b967b593a9949b97be5c13. Pinned Pstack source inspected.

| Source | Effect / disposition |
| --- | --- |
| [Pstack create-verification-skill](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/create-verification-skill/SKILL.md) (140d033a001e8d27acd14b06004506c43053b199) | Preserve repository-first discovery, launch/usable doctor/drive/evidence/owned cleanup, actual side-effect proof for dry-run, and a tested representative journey before promotion. Reuse existing provider admission, verification and evidence ownership. Cursor-specific generated skill registration, feature-map templates, browser/PTY/service setup and maintenance of multiple journeys remain residual. |
| [Pstack tdd](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/tdd/SKILL.md) (ca6f24c963001d9d518db2936dfe3d12f29b4e94) | Preserve focused intended failure before correction, unchanged acceptance and repeated real check; do not force a new test harness where impractical. ADF verifier-sensitivity already owns deliberate fault injection/restore; the fixture exercises that slice rather than adding a second TDD node. No comparison of real bug-fix agents or costly integration alternatives. |

## Reassembly

ADF's existing verification semantics, provider card/admission, browser-runtime-proof and verifier-sensitivity cover the individual mechanisms. The useful composition is proving a project-local drive entry all the way through owned teardown, including actual side effects and retained evidence. Add a candidate preset only; no new atom, universal generator, runtime, mandatory feature map or kernel change. The optional cheap TDD route is not permission to skip a mandatory test.

## Actual bounded experiment

Python 3.13.5, Git 2.47.3. A coordinator-authored synthetic product CLI actually starts a fresh data directory, reads its initialized state, writes and reads a value via public subprocess invocations. Its verification recipe runs those commands and compares actual file bytes, checks the exact fixture script identity, captures scoped JSON receipts and removes only the scratch directory it owns. Receipts live outside operational scratch and are read after teardown. The enclosing unit-test temporary directory, including receipts, is subsequently deleted by test cleanup; no persistent raw evidence cache is added.

| Executed test | Observation |
| --- | --- |
| Real CLI path and cleanup | Dry-run leaves bytes unchanged, normal write and readback agree on value 42, receipt survives scratch teardown and contains observed state. |
| Deliberate faulty dry-run, then restoration | A controlled one-line fault makes dry-run exit 0 and write state. The same recipe fails with the specific unexpected state change assertion. Failed scratch is cleaned, red receipt remains; restoring original bytes makes the same recipe pass with separate green receipt. |
| Ready marker but unusable state | Real init prints READY; deleting state makes actual doctor fail. |
| Wrong subject identity | Changing script bytes after init makes doctor reject the mismatched fixture. |

Four unittest methods passed in 11.738s after strengthening the successful-path receipt (initial four passed in 12.708s). Exact tested fixture blob 10a8af0c1e29fb9d42b9706002e482f95a2bb208. Reproduce with python3 experiments/fixtures/verification_provider_probe.py.

The red case is an intentional synthetic fault and restoration, not an independently discovered bug in an upstream implementation. The fixture demonstrates a bounded application of source prose; no executable upstream oracle, generated Cursor skill, independent agent comparison, actual customer app, service/PTY/browser isolation or full ADF regression suite executed. The identity and dry-run scope are limited to the tested script and state file; absence of network or other side effects is not proven. A successful fixture is not automatic provider admission. No claim of whole-skill parity.

Coverage after this batch: 67/85 source skills touched, 18 unmapped; Addy 26/26, Pstack 41/59. Existing residuals remain open.
