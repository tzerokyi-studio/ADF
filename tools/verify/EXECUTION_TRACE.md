# verify.execution-trace — grading eligibility (candidate)

Check an actual, trusted Claude Code stream-json execution trace before grading it. The caller supplies the observed executor exit status, not a success assertion inferred from text.

```sh
python3 tools/verify/execution_trace.py run.jsonl --executor-exit 0
```

ELIGIBLE (exit 0) means the supported trace structure has a successful terminal result, exactly one result event, no recorded permission denials, and a matching return for each recorded assistant tool call. A returned tool error can be a legitimate RED test: a separate grader judges recovery and task success. Unknown/non-turn event types are not interpreted. A terminal-only trace can be eligible, but cannot prove any tool was run. UNKNOWN (exit 3) means unusable or unsupported execution evidence; do not grade it as a behavioral failure or success. Nonzero executor status, unreadable/malformed/oversize input, duplicate JSON members, nonfinite numbers, excessive nesting and ambiguous tool or terminal events are rejected. Reuses the existing JSON boundary helpers and 32 MiB file cap, 128 nesting limit. The trace content and identifiers are not echoed.

Scope: this is not a runner, a general transcript parser, a validator of every Claude event schema, a proof that a trace is complete in the real world, a signature check, or a task-success verdict. Caller establishes model/version, process exit provenance, unchanged trace identity, authorization, expected task and tool execution environment. Other execution providers need their own supported observation contract. Do not silently truncate a trace to fit this limit. No actual agent invocation is performed by the checker.

Use only eligible actual agent runs as input to downstream criterion grading and [skill-parity](SKILL_PARITY.md); this is a conditional precondition for this supported trace format, not a mandatory stage for deterministic function/CLI observations. No agent-runner integration or automatic evidence ingestion yet.

Origin: [Addy execution-status.js](https://github.com/addyosmani/agent-skills/blob/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/scripts/lib/execution-status.js), adaptation under [MIT notice](licenses/addy-agent-skills-MIT.txt). Reproduce local tests:

```sh
python3 -m unittest discover -s tools/verify -p test_execution_trace.py -v
```

For direct paired source comparison, independently obtain the reviewed pinned JS file above (Git blob 0a4749e8e650642e4fe8975b41967f18fb8bff75), then supply its trusted local path via ADF_ADDY_EXECUTION_STATUS. This opt-in test executes that exact byte-checked source with Node.js; without it the comparison test skips. See [distillation 019](../../experiments/021-execution-trace-distillation.md).
