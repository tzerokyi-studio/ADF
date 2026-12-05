# analyze.premise-review — repeated failed assumption (candidate)

Use only for a suspected repeated failure under one declared premise, not every operation. Read-only advice for the existing ADF feedback loop. It does not discover root causes or authorize a retry.

```sh
python3 tools/analyze/premise_review.py record.json
```

Input: schema `adf/premise-review@1`, scope, gate, premise (one normalized statement or stable identity), gate_contract_sha256 (fixed 64-hex digest of the actual verifier/acceptance contract), and attempts in actual chronological order. Each attempt has premise, gate_contract_sha256 and result (existing gate result with exact revision, scope and obligations: gate, verdict, sources). The caller must establish the actual shared premise, comparable verifier, environment and chronology, distinct meaningful attempted fixes, and authenticity of observations. Different revision IDs alone do not prove different meaningful fixes.

The analyzer groups only matching premise, gate, scope and contract. Distinct observed failing revisions since the most recent distinct PASS count; duplicated receipts do not count again or reset the pattern. Missing gate/UNKNOWN/no source is not a failure. Contradictory PASS and FAIL at the same snapshot or invalid inputs produce UNKNOWN. Two or more qualifying failures yield PROBE_PREMISE with evidence pointers; otherwise NO_PATTERN. Neither is proof of root cause or permission to modify state. A changed premise or a newly passed target needs its own evidence, not a fabricated reset. The caller must reconcile stale or flaky observations.

Use a discriminating observation that would differ if the premise were false; return the evidence to the existing feedback loop. The parent owns repair, safe retry, scope and stopping. No automatic diagnosis, log text similarity, retries, independent reviewer, external calls, or new history store. Exit 0 = analysis returned; 3 = unusable evidence.

```sh
python3 -m unittest discover -s tools/analyze -p test_premise_review.py -v
```

See [distillation 007](../../experiments/008-premise-review-distillation.md).
