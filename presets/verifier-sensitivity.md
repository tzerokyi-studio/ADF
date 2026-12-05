# Verifier Sensitivity (木) — preset.verifier-sensitivity

**Trigger:** a meaningful test or verification claim needs evidence that its checker detects the targeted bad behavior, especially after checker/model drift or repair. Not every routine green test requires mutation. **Inputs:** named observable property, trusted verification command and covered code, independently established expected behavior, permitted isolated fault/restore scope. **Return:** actual baseline, negative and restored outcomes, exact identities, evidence of intended failure, and any uncovered or uncertain behavior.

| Condition / role | Connection |
| --- | --- |
| Coverage uncertain (水/金) | Read the actual verifier, covered code and relevant changes since its confirmed scope. [Conditional route Quark](verifier-sensitivity.json) selects the applicable committed identity/change observations. File identity is not semantic synchronization; inspect moved code, dependencies and new writers. |
| Baseline unavailable (土) | Run the actual owner verification at the current subject. Record the exact property, scope, verifier and observed result. A stale green model is not evidence about the current implementation. Where a check is conditional on a required input, branch, event or nonempty population, establish that this stimulus was actually exercised; a vacuously true predicate, skipped assertion or quarantined case cannot satisfy that required behavior. A deliberately empty case is valid evidence only for the corresponding empty-case obligation. |
| Sensitivity unproven (火/土) | In an authorized disposable copy, deliberately break one named observable behavior without changing the verifier or expected result. Run the same check and require the specific intended failure, not a generic nonzero exit, crash, build error or timeout. Where possible also make an independently justified behavior-preserving internal change and confirm the same check remains green. |
| Restore and assess (火/土) | Discard the isolated defect and restore/confirm original bytes and affected state; rerun the same check. If the check misses the defect, repair verification within delegated scope and repeat; if actual product behavior is broken, return the product finding rather than weakening the property. Missing or ambiguous evidence is UNKNOWN. |

If test-first order is itself a required condition, observe the intended failing check on the pre-fix subject before the repair; a retrospective fault replay can establish verifier sensitivity but cannot establish that earlier order. Use the existing applicable trace/order evidence or preserve UNKNOWN. Do not mandate test-first for unrelated work.

Reuse existing project runner and evidence owner. For a formal model, compare a failing trace against real code before calling it a product bug; change a property only with independently established intended contract changes. Do not advance the recorded synchronization point for an unverified check. This preset does not install a mutation framework, modify the live product, infer model equivalence, run autonomously or prove all possible faults. Existing project gates remain mandatory.

**Tested composition:** ADF's actual source-anchor checker + existing focused unittest + isolated Git commits + exact restoration, including a neutral rewrite. From ADF root:

```sh
python3 experiments/fixtures/source_anchor_sensitivity.py
```

This fixture is specific to the checked implementation, not a generic fault injection command. It copies trusted local source into a disposable repository and never edits the original files. [Evidence and limitations](../experiments/014-verifier-sensitivity-distillation.md). Candidate; independent agent selection and broader formal/live verification maintenance are not established.

For equivalent sandbox/mock and database-backed paths, verify each applicable route against the same independently established expected population and projection, not merely against each other. Preserve deliberate empty-result coverage separately from required populated cases. [ECC nonvacuous fixture](../experiments/fixtures/ecc_nonvacuous_probe.py) reproduces a missing projection that passes an empty-row predicate, identical wrong results from two providers, and the distinction between a present null and an omitted field. It exercises synthetic Python and SQLite routes, not a production provider or universal test coverage.

For a requested test-retirement comparison, identify the independent protected behavior and actual retaining test before deleting anything. Demonstrate the retained check detects the targeted regression with the same baseline/negative/restored oracle; a matching test count or source-text resemblance is not evidence. Reuse the existing defect-yield summary when comparing a declared defect cohort; missing or invalid detectors cannot disappear from the denominator. Machine-consumed literal contracts remain distinct from prose wording. [Scoped Gstack fixture](../experiments/fixtures/test_gstack_compositions.py).
