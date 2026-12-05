# Premise Recovery (木) — preset.premise-recovery

**Trigger:** distinct attempted fixes appear to fail the same condition while relying on a common premise. Not for duplicate logs, mere tool timeouts or unrelated failures. **Inputs:** normalized shared premise, fixed gate contract and scope, ordered authentic attempt observations, permitted diagnostic scope. **Return:** whether a direct premise probe is warranted and its actual result; hand back to the parent mission.

| Condition / role | Connection |
| --- | --- |
| Failure evidence missing (土) | Obtain actual behavior observations and existing owner gate results with exact revision, scope, obligation verdict and sources. A compatible result shape is provided by [verify.rust-obligations](../tools/verify/RUST_GATE.md); do not impose Rust policy on other languages. |
| Repeated failure suspected (金) | Feed those gate results unchanged as each attempt's result to [analyze.premise-review](../tools/analyze/PREMISE_REVIEW.md), with matching declared premise and gate contract. |
| PROBE_PREMISE (水/金) | Choose and run an observation that differs if the premise is false, before another fix relying on it. A contradicted premise changes the hypothesis, not the acceptance condition. An inconclusive probe leaves uncertainty. |
| Repair justified (火/土) | Parent may perform an authorized bounded repair; rerun the actual gate, append a genuine result and re-evaluate. NO_PATTERN alone is not success. |

```sh
python3 tools/analyze/premise_review.py attempts.json
```

The [capability Quark](../capabilities.json) binds the existing analyzer directly for the repeated-failure classification slice; probe choice and repair stay with the parent. Analyzer UNKNOWN means unusable evidence, not permission to keep retrying. No semantic premise inference, automatic root-cause diagnosis or reviewer orchestration. Preserve actual observations and avoid repeated attempts without new evidence.

**Proof / reproduction:** [premise distillation](../experiments/008-premise-review-distillation.md), test_actual_failed_fixes_and_discriminating_probe in test_premise_review.py invokes the existing gate CLI on real known-answer observations, then probes the assumption and observes the corrected behavior. [Fresh replay](../experiments/012-preset-restoration.md). Candidate; the probe selection is reasoning, not an executable automatic diagnosis.
