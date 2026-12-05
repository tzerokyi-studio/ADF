# verify.metric-trial — one measured optimization decision

JSON CLI inputs use the shared [evidence JSON boundary](EVIDENCE_JSON.md); invalid or unsupported input stays UNKNOWN.

Use when a bounded experiment has an independently established baseline, candidate, frozen comparison contract and required behavior/regression evidence. Do not use for arbitrary metric guesses, incomparable workloads, or a subjective simplification without a separate acceptance condition.

```sh
python3 tools/verify/metric_trial.py trial.json
```

Input schema `adf/metric-trial@1`. The contract contains metric, unit, direction (min/max), minimum_delta (positive integer ticks), samples_per_side (at least five), expected_work (positive count), expected_output_sha256, required_gates (nonempty unique names), scope, harness_source, harness_sha256, workload_sha256 and environment_sha256. The owner independently fixes this contract before measurements; `contract_hash` computes its canonical JSON digest. Integer ticks avoid nonfinite numeric values and implicit unit conversion.

Baseline and candidate each have revision (exact 40/64 hex immutable snapshot identity), contract_sha256, source, and gates. Gates consume the existing gate-result shape: revision, scope, verdict, close_allowed, obligations (gate, verdict, sources). All required gates must be present and pass; an unresolved failure cannot establish a successful candidate. Existing owner verification remains authoritative. Pairs are ordered [baseline, candidate] samples with side, revision, contract_sha256, value, errors, work, output_sha256 and source. Require the exact declared sample count, zero errors, same nonzero expected work and correct expected output. A changed contract, incomplete observations or missing regression evidence cannot yield KEEP.

Decision: PASS / KEEP (exit 0) only when the observed ranges separate in the required direction by at least the fixed minimum margin and both gate results pass. FAIL / DISCARD (2) for a verified candidate regression or a valid measurement that does not demonstrate the required improvement. UNKNOWN / HOLD (3) for insufficient or mismatched observations. The separation rule is deliberately conservative, not a statistical confidence test; a rejected optimization need not be slower. Preserve the measurement ranges and reasons in the existing mission evidence record.

The caller is responsible for independently validating the harness, profiling the bottleneck, representative workload, tuning, order, environment, identity and provenance, measuring actual successful work, and satisfying applicable verification. This interpreter does not collect data, authenticate records, establish statistical significance, authorize changes or rollbacks, or prove that a metric matters to users. It only decides one attempted optimization, not the full multi-attempt Hillclimb stop predicate or a simplification tradeoff. No autonomous loops or extra evidence store.

Reproduce:
```sh
python3 -m unittest discover -s tools/verify -p test_metric_trial.py -v
python3 experiments/fixtures/metric_trial_probe.py
```
The counting fixture is a local demonstration, not a product benchmark. See [distillation 006](../../experiments/007-metric-trial-distillation.md).
