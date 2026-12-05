# Regression origin (木) — preset.regression-origin

**Trigger:** an observable behavior worked at a known revision and fails at a later revision; its introduction point is unknown. **Input:** exact good/bad endpoints, stable target property and trusted repeatable probe, comparable environment, authorized isolated checkout. **Return:** proven transition or unresolved candidate range, evidence of the causal mechanism and verified repair if authorized.

| Role | Effect / existing owner |
| --- | --- |
| 水/土 | Preserve current evidence and independently run the same property at both endpoints. Verify exact revision, ancestry, comparable dependencies/environment and the probe's applicability. If endpoints cannot be established, investigate rather than bisect. |
| 金 | Reduce the failure to a discriminating observable property. Use a probe external to the changing history, or establish equivalent harness identity at every revision. A genuine target failure differs from a build, tool or observation failure. |
| 水/土 | In a disposable trusted checkout use native Git bisection to narrow the range. Map verified good to exit 0, target failure to 1, unavailable/inconclusive observation to 125 (skip); abort on unexpected execution failures rather than treating all nonzero exits as bad. Do not run arbitrary historical code outside an approved execution boundary. |
| 金/土 | Inspect the native bisect result and log. A skipped candidate, flaky/non-monotone history, incompatible environment, or unresolved merge ancestry can prevent a unique origin. Replay the proposed bad commit and relevant parent(s) and inspect actual code differences; a transition is a lead, not yet causal proof. |
| 火/土 | If authorized, change only the suspected cause on the relevant target and rerun the unchanged probe and applicable parent gates. Preserve failure and repair evidence; reset the disposable bisect session and verify its state. Never reset or rewrite the user's shared checkout. |

Use native Git, existing source observations and the parent [feedback loop](../FEEDBACK.md), not a new bisection engine or issue tracker. Example commands inside an isolated trusted checkout, with a separately controlled probe and previously verified endpoints:

```sh
git bisect start <bad-sha> <good-sha>
git bisect run <trusted-probe-command>
git bisect log
git bisect reset
```

The probe must explicitly normalize runner errors, signals and timeouts; native Git interprets many nonzero statuses as bad. Preserve the log before reset. This recipe assumes a suitable monotone regression interval; a unique result under that assumption is not proof of the globally earliest defect across arbitrary history. No automatic retry, repair authority, production gate or new kernel stage.

Distinct from [premise recovery](premise-recovery.md) (failed fixes under a shared assumption), [blast-radius proof](blast-radius-proof.md) (other consumers) and [verifier sensitivity](verifier-sensitivity.md) (checker fault detection).

**Scoped proof:** `python3 experiments/fixtures/regression_origin_probe.py` — native bisection, actual behavior, adjacent transition, causal repair, and skipped-neighbor ambiguity. [Distillation 015](../experiments/017-regression-origin-distillation.md). Candidate; controlled linear history only.
