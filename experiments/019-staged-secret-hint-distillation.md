# Distillation 017 — staged secret hint and private observation

Base ADF: 906925fad35e0c7ff67f0b3c11e1618d113b9ed1. Source slices inspected at immutable revisions.

| Source | Effect and disposition |
| --- | --- |
| [Addy Git workflow](https://github.com/addyosmani/agent-skills/blob/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/skills/git-workflow-and-versioning/SKILL.md) (0cf257bcc172a0b508f5696352c8b4fa516c65b6) | Staged-only keyword matching and filename-only triage before commit; preserve the effect, not a global git workflow policy. |
| [Addy security checklist](https://github.com/addyosmani/agent-skills/blob/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/references/security-checklist.md) (dbad3cc327ae035b64c762560ff779fae226ae48) and [hardening patterns](https://github.com/addyosmani/agent-skills/blob/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/skills/security-and-hardening/references/hardening-patterns.md) (9449688ca4887e76ac7d2e0bd076b0a01bc1dd26) | Same native Git match, no raw secret in output. Revocation/rotation remains security-response policy, not this observation. Other security controls remain residual. |
| [Addy staged-secret-scan contract test](https://github.com/addyosmani/agent-skills/blob/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/scripts/staged-secret-scan-test.js) (e6aa00bdab5662a0435baa31e0f34c2f5cb9c070) | Reuse its test-only sentinel and two fixtures (hit names file and does not print value; clean has no match). Run the documented commands themselves, not an inferred oracle. The complete upstream Node test was not run; its checks were adapted to paired observations. |
| [Pstack prove it works](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/principle-prove-it-works/SKILL.md) (1c293b3c3ad0f7cb021858b17e7588d30a0a1acb) and [test behavior not implementation](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/principle-test-behavior-not-implementation/SKILL.md) (094b9427aa64294afd64d83e9495a5ee303631e0, previously inspected) | Reuse already-absorbed direct observation and known-answer checks on public command output. No new Pstack-specific engine or whole-skill claim. |

## Reassembly

Existing Git delta observes committed/worktree state, not index-only keyword hints; scanner-report interprets supplied scanner evidence, not live staged content. Native Git already implements the matching predicate, so do not port it. The narrow observation CLI adds private count by default, explicit names for local triage, structured results and separate execution-UNKNOWN. It invokes Git directly with a bounded timeout and suppresses raw diagnostics; the existing observer requires different snapshot/worktree assumptions and has no timeout. This choice leaves both owners unchanged. No new preset: a single callable node suffices. No kernel or mandatory hook changes. The documented commands and adapted sentinel originate from Addy under the existing [MIT notice](../../tools/verify/licenses/addy-agent-skills-MIT.txt).

## Frozen criteria and actual comparison

Python 3.13.5, Git 2.47.3, isolated temporary fixture repositories. Direct upstream Git clone was blocked by DNS; source text read via GitHub connector. Original commands transcribed exactly from the three pinned documents, invoked as argument arrays (no shell). Tests ran both arms on the same unchanged staged entries and HEAD with fixed expected paths, no sentinel in stdout/stderr, original command exit 0, and candidate REVIEW/NO_HINT semantics. Reused actual verify.skill-parity and evidence_json bytes, verified against committed blobs 5303e1a115d33596c4a5530c76ff132b0cb2b0ae and 2f1fbc3dcc03317f25d33c79f73ecb786bb73609.

| Fixture | Paired criterion cells | Result |
| --- | ---: | --- |
| Upstream hit: staged test-only API key | 6 | PRESERVED |
| Upstream clean: ordinary text | 6 | PRESERVED |
| Unstaged keyword only | 6 | PRESERVED |
| Staged removal of matching line | 6 | PRESERVED |

Each fixture has three documented command invocations x two criteria; four scoped parity PASS decisions, 24/24 observed cells preserved. The original clean command is silent; the wrapper intentionally emits structured NO_HINT/count instead. Matching names, not byte-identical stdout, is the pinned criterion. The candidate also deliberately uses distinct exit codes, suppresses paths by default, rejects unresolved index, disables external diff/textconv and handles unusual filenames via NUL-delimited names; these are separate interface/safety choices rather than claimed original behavior.

Six unittest methods passed in 11.384 s after strengthening the fixture identity binding to staged entries and HEAD; first run also passed in 12.128 s. Additional tests check default path privacy, newline filename, nonrepository and real merge conflict UNKNOWN. Tool blob 09f1788d71744ab4aecab5391aa452337720eb76; test blob 1c27f3a58666e093518968a37d0c089f7d2c35f8. Reproduce with python3 -m unittest discover -s tools/verify -p test_staged_secret_hint.py -v. The fixture grades actual local subprocess output, not agent transcripts. No full suite, live secret scanner parity, timeout injection, general credential detection or independent agent trial claimed. Source effects beyond this exact staged-hint slice remain residual.
