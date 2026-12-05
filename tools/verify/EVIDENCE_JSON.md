# Evidence JSON — shared verifier input boundary

Internal helper, not a separate capability or authorization gate. The Rust obligation, scanner report, metric trial, batch-plan, premise-review, rollout-decision, skill-parity, counted-regression and Tzaim geometry and action ownership CLI readers use evidence_json.load for their JSON input files. Existing owner-specific domain validation remains in place. Counted regression uses the same reader for baseline and report; geometry uses it for observations and pinned tokens; its in-process evaluate function is unchanged.

The reader accepts UTF-8 JSON, rejects duplicate object members at every nesting level (including escaped aliases), nonfinite constants and floating-point overflow, invalid JSON and invalid UTF-8. It reads at most 32 MiB + one byte per input file and rejects files exceeding 32 MiB. After parsing, it rejects more than 128 levels of object/array nesting. Parse recursion errors become ordinary invalid-input errors. The generic error does not echo evidence contents, keys or file paths. Existing CLI exit 3 / UNKNOWN (metric HOLD) semantics apply. The analyzer CLIs preserve their existing UNKNOWN decision shape. A large but otherwise valid file exceeding these bounds is unsupported, not a PASS or proof of product failure. Split or change the approved observation method explicitly; do not silently truncate evidence.

Use trusted local input file paths and an appropriate execution environment. This is not an authenticated evidence source, complete schema validator, parser sandbox, comprehensive resource-exhaustion defense (nesting is checked after decoding), exact decimal parser, or prompt-injection detector. An already decoded Python object passed directly to a decision function cannot reveal duplicate keys in its original wire representation. Execution-trace separately uses shared JSON parsing primitives for JSONL, rather than this file-load entry. Readers outside the scoped integrations are not certified; this is a scoped integration, not a global security guarantee.

Reproduce from the repository root:

```sh
python3 -m unittest discover -s tools/verify -p test_evidence_json.py -v
```

See [distillation 013](../../experiments/015-evidence-boundary-distillation.md) and [distillation 014](../../experiments/016-blast-radius-distillation.md) for analyzer boundary replay, and [distillation 033](../../experiments/035-structural-correction-distillation.md) for the Tzaim geometry boundary repair.

## Shared evidence atoms

The existing helper also owns nonblank text, lowercase hexadecimal identity with explicit accepted lengths (SHA-256 by default), bounded nonnegative integer ticks (excluding booleans, maximum 2^53−1), and strict compact sorted-key JSON SHA-256. Metric trial, skill parity, rollout, report gate, Rust gate, batch plan and premise review import only the applicable atoms. Contract digests preserve existing valid JSON encoding (including escaped Unicode); batch resume hashes its already validated projected contract. No normalization of text/identifiers, no equivalence or authorization inference. Raw artifact/file digests, Git identity policy and consumer-specific gate/aggregation semantics remain separate. Analyzer imports resolve the existing repository-local verify directory, including direct in-process use.
