# Distillation 018 — evidence across a changed Git base

Base ADF: 345a1de3fb6a531a54ab1f74c64d75233fa6e6c3. Source slices pinned and read, no upstream code copied or installed.

| Source | Extracted effect / disposition |
| --- | --- |
| [Pstack shipping](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/poteto-mode/playbooks/shipping.md) (8f7e7b9ffbfce6eb81bd0a5eb363a086188d4223), step 3 | Native patch-ID comparison at the old and current heads. Distinguish patch drift from revision drift; verify actual relevant artifact/behavior before carrying a receipt. Preserve fresh checks and review. Explicit build-noise comparison, independent cloud-agent verdicts, contiguous stack admission, bottom-up merging/retargeting, queue observation and forge selection remain residual. |
| [Addy CI/CD and automation](https://github.com/addyosmani/agent-skills/blob/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/skills/ci-cd-and-automation/SKILL.md) (eab42601b1d0d780cdf3b998e11c48773b75a436) | Reuse existing required-check and feedback policy; do not use patch identity as a replacement for mandatory CI. Its original pipeline-generation eval (1d4a300a39fc5e38ed43af056de46150bd9c3214) tests triggers, gate failure, step order and secret handling; outside this slice, read but not run. Production rollout, deployment and infrastructure effects remain residual. |

## Disassembly and reassembly

Existing source-anchor checks a cited file's bytes at a descendant, not two patch ranges with potentially divergent history; resume-verification explicitly forbids cross-snapshot evidence reuse. Existing VERIFICATION.md already permits condition-specific reuse only when relevant changes are independently excluded and policy permits. Preserve those owners unchanged. Use native Git patch comparison plus the actual condition owner, complete relevant inputs and current policy, preserving this distinct composition as preset.rebase-evidence. No new runtime node, schema, engine, or kernel modification. A matching patch alone is deliberately insufficient, even though the upstream shipping text uses patch ID as a reuse indicator. This is a conservative refinement, not a claim of identical shipping decisions.

## Actual observations

Python 3.13.5 / Git 2.47.3. Real temporary Git repositories and Python subprocesses. The single-commit native comparison is operationalized as git show --format= followed by git patch-id --stable; the reconstructed comparison uses explicit base/head git diff and the same native patch-id. The source did not specify an exact CLI invocation; this is a selected implementation of the stated comparison. Reuse verify.skill-parity and evidence_json (local bytes hash-checked against Git blobs 5303e1a115d33596c4a5530c76ff132b0cb2b0ae and 2f1fbc3dcc03317f25d33c79f73ecb786bb73609). Each case grades the patch-ID equality relation against its independently fixed expectation. Then separately observe the actual product function and fixture-specific eligibility (complete two-file dependency footprint, matching tree entries, policy allows reuse).

| Fixture | Patch relation (both arms) | Actual candidate output | Evidence disposition |
| --- | --- | --- | --- |
| Unrelated base file, actual cherry-pick onto new base | equal | A ! | eligible for the fixture property; mandatory fresh or incomplete scope still blocks reuse |
| Changed dependency on new base, actual cherry-pick | equal | B ! | recheck |
| Changed whitespace inside Python string literal | equal | A! | recheck |
| Changed patch | different | A? | recheck |

Original observed output in all four fixtures: A ! (with one space before !). The second and third cases demonstrate concrete false positives if one treats normalized patch IDs as semantic identity. Four paired criterion cells PRESERVED for the narrow comparison, not for the whole source skill. Four unittest methods passed (6.435 s) after adding the explicit fixture-only eligibility checks; the initial four methods also passed (6.894 s). Exact fixture blob 31fbe12efc6c2526c23386088219b6abe5fd00db. Reproduce: python3 experiments/fixtures/rebase_evidence_probe.py.

The fixture uses controlled single-commit text patches, not production builds or general dependency discovery. It does not perform a real remote PR merge, test multi-commit/merge/binary/empty patches, simulate build noise, run independent agent evaluations or the full ADF suite. Keep those untested effects residual; do not infer full upstream parity or automatic authorization.
