# Distillation 024 — bounded canary decision

Base ADF: 055529acb6166549b438b310e53a3eef0a93d0fb. Pinned source slices inspected.

| Source | Effect / disposition |
| --- | --- |
| [Addy shipping-and-launch](https://github.com/addyosmani/agent-skills/blob/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/skills/shipping-and-launch/SKILL.md) (0c277c1c70d9c98ddf461bb6f052c453d9c70dc7) | Extract numerical canary decision thresholds, immediate hazard overrides, high burn hold and remaining-budget restrictions. Separate observation from deployment authority. Readiness checks, staged execution, feature flag lifecycle, rollback rehearsal, production monitoring and deployment remain residual. |
| [Addy shipping eval](https://github.com/addyosmani/agent-skills/blob/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/evals/cases/shipping-and-launch.json) (8f205fa844a18e144b0fd6dc2950710dd713e9f3) | Reviewed, not run. Its launch readiness and pressure-resistant go/no-go criteria are not the same as this post-start canary observation; keep them separate. |
| [Pstack outcome-oriented execution](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/principle-outcome-oriented-execution/SKILL.md) (c49be0bc74783f0dee013101365ae09b2abb48a2) | Reference only: planned reversible intermediate work and explicit verification boundaries. It does not authorize broken production rollout or replace required gates. Migration-specific behavior remains unabsorbed. |

## Owner and boundaries

Existing metric-trial compares equivalent successful work to decide whether to retain one optimization; it is not a multi-signal operational rollout threshold. Existing telemetry-proof can help establish observed signals; it does not measure them here. Reuse strict evidence_json and the existing approval/verification/feedback contracts. The distinct operational recommendation is one small analysis node, not a new rollout preset, universal policy or deployment system.

The source reference table leaves exact client-error 0.1% and business-decline 5% equality unclassified; choose HOLD. Interpret the overlapping green/yellow error/latency boundaries as green at exactly +10%/+20%, red strictly above +100%/+50%. Relative comparisons with a zero baseline are undefined for this policy and stay unknown; no invented denominator or smoothing. Budget exhausted is FREEZE/HOLD, not itself a rollback instruction. The supplied comparability and hazard flags are caller-established observations; the tool cannot authenticate or collect them. Invalid records HOLD; separate confirmed emergency response remains with the owner. These explicit choices are not evidence of upstream implementation bugs.

## Actual tests

Python 3.13.5 / Git 2.47.3. Six unittest methods passed in 4.883 s using synthetic but exact numerical observations, actual Python decisions and CLI subprocesses. Sixteen reference-table known-answer subcases (four per metric) matched the expected result, including selected explicit shared-boundary interpretation. Separate tests cover the two undefined equality cases, zero baselines, budget policy edges, high burn, each critical flag, unknown/incomparable metrics, red with missing evidence, normalized rate instead of raw counts, read-only behavior, malformed counts/duplicate JSON and CLI exit codes. The source is a textual threshold table, not a runnable oracle; this is known-answer reproduction, not paired independent agent parity. No fabricated parity score.

Tested blobs: rollout_decision.py f272ac093e2342f93e49ee823c6a8ba02ecd6424; test_rollout_decision.py 14052865ac1a1ddb3b38bbe2c715cc0fec20dcbf; existing evidence_json.py verified against pinned blob 2f1fbc3dcc03317f25d33c79f73ecb786bb73609.

No live metrics, actual canary, statistical power check, production authorization, real rollout/rollback or full ADF regression suite tested. No kernel or preset changes. One candidate analysis node only. See [contract](../tools/verify/ROLLOUT_DECISION.md) and [source coverage](SOURCE_COVERAGE.md).
