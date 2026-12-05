# analyze.rollout-decision — reference rollout thresholds (candidate)

```sh
python3 tools/verify/rollout_decision.py observation.json
```

Use only when the service owner has adopted the reference thresholds below for a bounded active canary. This is a read-only interpreter, not a release gate, monitor, deployment controller or permission to increase traffic or roll back. Project-specific SLOs, actual current deployment identity, mandatory release readiness, rollback safety and approvals remain authoritative. Do not substitute these example defaults for an existing policy.

Input schema `adf/rollout-observation@1`: baseline and canary each carry errors (count/total object), p95_us (integer microseconds) and business (nonnegative integer ticks of the same higher-is-better normalized measure). Canary also carries new_client_error_sessions (count/total for sessions with newly observed error types). Each measurement can be null if unavailable. Counts are exact integers bounded by 2^53−1, total positive, count no greater than total. `comparable` is true only when the caller has established the necessary identities, sample adequacy, population and time-window comparability, monitoring and measurement validity; false or null makes metric signals unknown. No estimator or evidence authentication is implemented.

The caller supplies observed true/false/null flags data_integrity_issue, security_issue, user_issue_spike and high_burn_rate, based on an independently defined and approved detection policy; false means the check actually established absence in scope, not that it was omitted. Supply budget_remaining_bp (0–10000 basis points of remaining error budget, or null), and slow_rollout/high_risk (true/false/null). All named fields are required, with null explicitly representing missing evidence. Malformed records HOLD without a positive authorization; a separately confirmed emergency still follows the owner's incident policy.

| Signal | ADVANCE | HOLD | ROLLBACK |
| --- | --- | --- | --- |
| Error rate, relative to baseline | at most +10% | above +10% through +100% | above +100% |
| p95 latency | at most +20% | above +20% through +50% | above +50% |
| New client error sessions | none | positive through 0.1% | above 0.1% |
| Higher-is-better business measure | neutral/improved | decline through 5% | decline above 5% |

Exact 0.1% client error and 5% decline are conservative HOLD choices where the reference table leaves equality ambiguous. A zero baseline for a relative metric returns UNKNOWN even for two zero values; adopt a separately justified absolute rule if needed. Ratios use rational arithmetic, not rounded percentages. The four numeric signals require comparable observations. Valid independently observed integrity/security issues or a user issue spike recommend ROLLBACK. High burn rate recommends HOLD. Remaining budget above 20% is NORMAL; positive through 20% is SLOW_ONLY (only explicitly slow, non-high-risk rollout can advance); zero is FREEZE and holds feature rollout. Unknown budget holds. A valid rollback signal takes precedence over missing observations or hold; all signals must permit advance otherwise. UNKNOWN signals yield aggregate HOLD, not a claim that the service failed.

CLI exits: ADVANCE 0, ROLLBACK 2, HOLD 3. Result includes per-signal decisions and budget policy for valid records. The shared strict JSON reader handles ambiguous/nonfinite evidence. No state is changed. An ADVANCE recommendation is only the numeric/flag threshold decision; actual stage advancement requires separate owner authorization and current gates. No automatic command execution or production operation.

```sh
python3 -m unittest discover -s tools/verify -p test_rollout_decision.py -v
```

See [distillation 024](../../experiments/026-rollout-decision-distillation.md). Reference defaults from [Addy shipping-and-launch](https://github.com/addyosmani/agent-skills/blob/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/skills/shipping-and-launch/SKILL.md), not a general industry release policy.

## Optional consecutive observation diagnostic

`confirm_patterns(rounds, patterns, minimum=2)` in the existing module evaluates a declared ordered round population and stable baseline-relative pattern identities. Each round is a mapping from pattern to true (present), false (observed absent) or null/missing (unknown); an entirely missing round is null. Missing slots break confirmation, distinct patterns never combine, and confirmation history persists when a later round clears the pattern. Caller establishes distinct ordered rounds, observation validity and a matching baseline. The result is an observed confirmation diagnostic, not health certification or permission to delay an independently confirmed emergency. Default rollout CLI and rollback rules are unchanged. Source: [Gstack canary](https://github.com/garrytan/gstack/blob/44df37961bdad86e9e4cacf5c99b3c391f69266e/canary/SKILL.md.tmpl), adapted to the existing owner and explicit unknown evidence.
