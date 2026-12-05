# Distillation 023 — telemetry provenance and actual diagnostic proof

Base ADF: 62b68a9488e1a0e773e9b894298ecf9a394814a9. Pinned source slices inspected before selecting the effect.

| Source | Effect / disposition |
| --- | --- |
| [Addy observability-and-instrumentation](https://github.com/addyosmani/agent-skills/blob/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/skills/observability-and-instrumentation/SKILL.md) (7cfd593d226bf66bdd557a2f248e6f95780d618e) | Preserve the question-first, structured event, correlation-plus-entry-point propagation and actual-error observation slice. Use existing product logger and verification effects. Metrics, traces across real services, alerting and operational delivery remain residual. |
| [Addy observability checklist](https://github.com/addyosmani/agent-skills/blob/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/references/observability-checklist.md) (ad40d7aa3fca5d2091fa45be234c14aee22c3588) | Apply bounded allowed fields and actual output checks to fixture. No claim of comprehensive PII detection or production readiness. |
| [Addy original eval](https://github.com/addyosmani/agent-skills/blob/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/evals/cases/observability-and-instrumentation.json) (296cf60405425230e5928a73a36cbf47a4639937) | Read, not run as an independent agent eval. The broader payment retry instrumentation task also asks for RED metrics and actionable alerts; do not count this narrow log experiment as its completion. |
| [Pstack prove-it-works](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/principle-prove-it-works/SKILL.md) (1c293b3c3ad0f7cb021858b17e7588d30a0a1acb) | Reuse actual output verification and a rerunnable fault probe. |
| [Pstack show-me-your-work](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/show-me-your-work/SKILL.md) (bf64d5de06efce56152c4a6030a084213c69b228) | Reference/disposition only: separate reviewable decisions from operational events; keep evidence pointers at the existing owner instead of adding a second TSV log. Append-only trail, transcript audit, helper and independent cross-model review remain unabsorbed. |

## Reassembly

Use existing Explore/Analyze/Transform/Verify roles and verifier-sensitivity; a product-specific instrumentation adapter belongs to the product. Preserve the distinct conditional composition in preset.telemetry-proof, not a generic logger, telemetry collector, schema or new node. Existing approval, privacy, evidence and admission rules remain authoritative. No kernel change.

Before writing the fixture, fix three operational questions: which logical entry point initiated a run, which run failed, and what was its actual error code? The local driver explicitly supplies three different origin identities and distinct request IDs through a JSON stdin process boundary. The worker actually performs integer division, including division by zero, and emits structured start and result records. The driver records dispatch events and combines these with captured subprocess stdout; work completions are deliberately interleaved by reversing order. These are three logical origin scenarios, not real HTTP endpoints, cron invocations or distributed services.

## Actual verification

Python 3.13.5, Git 2.47.3. Five unittest methods passed in 3.665s after strengthening the negative control; earlier five passed in 3.647s. Exact tested fixture blob 1db73baa654cf7e8307376921d53876f1549418f.

| Scenario | Observed result |
| --- | --- |
| Correct propagation | All nine dispatch/start/result records match independent fixture expectations; log query returns run-b / cli / ZERO_DIVISOR |
| Guess origin downstream | Correlation IDs, event order, allowed fields and outcomes still pass the weaker oracle with origin comparison disabled; correct oracle rejects wrong attribution |
| Missing error event | Actual trace lacks required event; oracle rejects |
| Unapproved payload field | Synthetic marker field actually appears; field allowlist rejects |
| Wrong request ID | Actual event attached to wrong run; oracle rejects |

The counterexample supports Addy's existing distinction between correlation and provenance, not a defect in Addy's source. The fixture is a controlled application of textual source requirements; no runnable upstream implementation or independent agent pair was executed. No artificial skill-parity score. Reproduce with `python3 experiments/fixtures/telemetry_proof_probe.py`.

Remaining: independent agent application against the original eval, actual production logger integration, HTTP/queue identity propagation, authentication/spoofing, metrics label cardinality and alert delivery, complete privacy verification and full ADF regression suite. Fixture oracle is not a general verifier. Coverage snapshot marks source intake contact, not whole-skill parity.
