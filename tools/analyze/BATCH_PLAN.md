# analyze.batch-plan — conditional execution packing (candidate)

Use only when known call limits, measured cost, or a concrete coordination question justify checking an existing plan. A semantic unit is a whole accepted effect, not a line count or a file. This helper does not discover semantic cuts, infer dependencies, schedule workers or verify execution.

```sh
python3 tools/analyze/batch_plan.py plan.json
```

Input example:
```json
{
  "schema": "adf/batch-plan@1",
  "budget_ms": 6000,
  "units": [
    {"id":"a","estimate_ms":3950,"depends_on":[],"acceptance":"A tests pass","reads":[],"writes":[],"footprint_complete":false},
    {"id":"b","estimate_ms":4650,"depends_on":[],"acceptance":"B tests pass","reads":[],"writes":[],"footprint_complete":false}
  ]
}
```

Units must already be in dependency order with unique IDs and nonempty independent acceptance conditions. Use estimates with sufficient overhead allowance; an estimate is not a time guarantee. Budget null means no imposed split; a known total within budget stays SINGLE. Otherwise pack consecutive whole units without reordering. Missing estimates or a single oversized unit return UNKNOWN, with affected units identified for investigation rather than arbitrary subdivision. Exit 0 is a planning result, not evidence that any unit ran or passed; exit 3 is UNKNOWN.

Pairwise independence requires no direct/transitive dependency and no declared read/write or write/write overlap, with both footprints explicitly complete. The tool compares the exact resource names you supply. It does not inspect files or infer aliases: a write to `dir` and a read from `dir/file` can be reported as independent unless you represent their shared resource with the same domain name. Account for aliases and external resources when declaring the footprint. An independent pair is not a ready set, scheduling permission, or a guarantee of concurrent safety. Unknown footprints never produce positive pair advice. Existing ADF composition and verification own actual ordering, acceptance, evidence validity and final integration.

No runtime dependency, global stage, persistent task list or automatic splitter. The tool is an optional deterministic check for already-structured inputs; don't construct records merely to use it. See [distillation 004](../../experiments/005-bounded-composition-distillation.md).

## Optional observed footprint reconciliation (ABFS candidate)

When an actual scoped execution observation contradicts or challenges an existing declared resource footprint, the caller may supply `observed_footprint` on the applicable unit:

```json
{"reads":["actual-resource"],"writes":[],"complete":true}
```

Use the same exact resource identities as the declared plan. The caller establishes observation provenance, applicability to the unit and scope, and completeness; use actual authorized provider evidence rather than an inferred access list. The optional `footprint_observations` return preserves observed undeclared reads/writes and, only for complete observations, declared resources not observed in that execution. CONTRADICTION or UNKNOWN withholds the affected unit's independence advice. NO_CONTRADICTION is not a proof of complete future behavior; declared access is never narrowed, and an incomplete declaration is never upgraded. Raw evidence stays with its existing owner. No observed footprint leaves the original input and output behavior unchanged.

In read-only resume mode, an unresolved supplied observation blocks dispatch and affected receipt reuse (including dependent units); independently eligible unrelated receipts remain in the result. Reconcile the declared contract with valid evidence before continuing. No new execution trace provider, runtime discovery, filesystem/path alias interpretation, scheduler, cache, authority, or cross-revision evidence reuse. A partial observation may establish a positive contradiction but cannot establish absence of another access. Unobserved declared resources are diagnostics, not permission to remove them.

Origin: ABFS [declared/observed access post-processing](https://github.com/google/abfs/blob/cf026bcbdb5bf8bb49685c765ce5038da7577398/binding/evalprocess.go) and [matching policy](https://github.com/google/abfs/blob/cf026bcbdb5bf8bb49685c765ce5038da7577398/ninjago/match.go). This candidate preserves a bounded comparison principle, not ABFS filesystem capture or complete source parity. Tests are in the existing batch-plan suite.

## Optional resume filter

For read-only verification units against one trusted observed snapshot, add a `resume` object to the same plan record. Set each unit's `reuse_allowed` explicitly from actual policy. All units must have complete declared footprints and no writes to the subject or shared resources; isolated temporary test fixtures are outside that subject footprint. Otherwise the resume mode returns UNKNOWN. Ordinary batch packing is unchanged.

```json
{
  "snapshot": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
  "scope": "approved environment, method and target identity",
  "evidence": []
}
```

The first call returns `resume.contract_sha256` (hash of the ordered semantic unit contracts, not their time estimates). For each genuine observed result, the existing mission record can supply a receipt with `unit`, `snapshot`, `scope`, `contract_sha256`, `verdict` (PASS/FAIL/UNKNOWN) and `source`. A timeout alone establishes no PASS. A unit is reused only when policy permits reuse, the matching receipts are exclusively PASS, and all its declared prerequisites are reused. Conflicts, missing/stale evidence and required reruns remain pending with reasons. `resume.observations` separately reports matching per-unit verdicts and evidence sources, even for a unit that cannot be reused; a rerun policy never erases a recorded FAIL. An altered snapshot, scope or semantic plan invalidates the corresponding receipts; changed time estimates alone do not. Pack only remaining units. NO_PENDING means this read-only plan has no unfulfilled execution units, not that the parent mission is complete.

The caller must establish current snapshot completeness, policy, actual evidence authenticity, environmental stability and isolated resources. The tool does not infer freshness, hash the actual environment, execute a retry, authenticate receipts, supersede failures automatically or persist state. Do not use it for write operations, live mutable external state or mandatory fresh checks. Reuse within the same snapshot only; cross-revision evidence reuse is not implemented. Use the existing mission record rather than a new history database. See [distillation 005](../../experiments/006-resume-distillation.md).

### Scoped resume and parent coverage

The existing CLI accepts `--current-snapshot` and `--current-scope` together for guarded resume. With `--mission`, `--gate`, `--contract-sha256`, `--current-revision` and `--owner-source`, it invokes the existing coverage connection and reports parent PASS (0), FAIL (2) or UNKNOWN (3). These are supplied trusted observations, not collected by this CLI. An independently approved gate and contract are required; inherited owner gates are excluded. Without a parent, exit 0 means a supported plan result, not parent closure.

### Resume dependency readiness

`resume.dependency_ready` is the ordered subset of pending read-only units whose declared prerequisites already have eligible reused PASS evidence. A failed or missing prerequisite leaves dependent units pending, while unrelated valid evidence remains reused. `batches` still describes the pending plan, not an unconditional dispatch list. Recompute readiness after actual owner verification and reconciliation of superseded receipts. A changed snapshot/scope/contract invalidates matching reuse under the existing rules. Readiness alone is not execution permission, concurrency safety, or a budget fit; UNKNOWN plan decisions block dispatch. This does not introduce cross-snapshot reuse or a scheduler.

Three scoped local tests passed: `python3 -m unittest discover -s tools/analyze -p test_resume_ready.py -v`. Candidate planner blob `52ec37ad7b8ac1f5820ad19e70e11ea0790a9149`, test `377c74e17e817904d3f6e884f7a48704e2df72ed`. Synthetic receipts test eligibility, not real verification execution. Full regression and independent routing remain pending.

## Optional ordered output-path projection (candidate)

When only a complete normalized successful event journal of an initially empty output namespace is available, [file_effects.py](file_effects.py) `surviving_outputs(events, complete=...)` derives surviving paths and kinds after creation, subtree removal and rename. Prefer actual final-tree observation when accessible. Each event is (add, path, kind), (remove, path, None) or (rename, old, new); require explicit known directory parents, normalized relative paths, and supported kinds. Up to 10000 events. Incomplete coverage returns UNKNOWN; malformed or ambiguous events reject. This projected result does not replace raw observed read/write effects: transient writes remain relevant to conflict detection. No capture, filesystem writes, provider parity, permission, or content proof. Candidate source comparison in [intake](../../experiments/abfs-intake.md#ordered-output-path-projection-candidate).

### Optional build access roles and capture completion (candidate)

`file_effects.classify_build_access` classifies one already normalized read/write as input, dependency, response file, order-only, directory, hidden read, declared output, depfile or extra write, preserving auto-snapshot labels. This is a diagnostic, not a depfile parser, symlink resolver or permission to exclude accesses. Use actual raw effects for independence; a directory modified by the execution or order-only input still has its own observation scope. `capture_footprint(reads,writes,finished=...,drained=...,dropped=...,errors=...)` converts independently observed terminal/drain/loss/error status into the existing observed-footprint record. Positive observed effects survive partial capture; any incomplete finish, stream drain, loss or error withholds completeness. Caller establishes provider scope, trusted status and complete normalization, including children, alias handling, event filtering and unreported loss semantics. Do not infer no loss from ordinary process exit or valid decoded prefix. The existing batch plan and observed byte cache keep incomplete evidence ineligible. No new tracer or default runtime. Source [ABFS classification](https://github.com/google/abfs/blob/cf026bcbdb5bf8bb49685c765ce5038da7577398/binding/evalprocess.go), [CASFS overflow integration](https://github.com/google/abfs-casfs/blob/c946f8efd1e7fa3dc2cae35745da9d2a507a00d9/api/integration/overflow_test.go).

`file_effects.input_origins(events,complete=...)` provides an optional diagnostic for normalized ordered read, ordinary write, proven independent full replacement and proven complete subtree replacement. Preserve raw reads, distinguish reads of preexisting or uncertain data from reads of proven self-created data. An ordinary write invalidates overlapping provenance rather than treating open-for-write as proof of full overwrite. Incomplete journals return UNKNOWN origins. No alias resolution, negative-read inference, automatic operation normalization or permission to drop dependencies; raw footprint continues to own conflict detection. Source [tap patch overwrite ancestry](https://github.com/google/abfs/blob/cf026bcbdb5bf8bb49685c765ce5038da7577398/binding/tap/patch.go), conservative narrower projection rather than full source parity.

## Optional bounded dependency diagnostics (Ninja candidate)

For a complete caller-supplied acyclic adjacency (including explicit leaves), `dependency_paths.count_paths(graph,start,goal,complete=...,excluded=...,limit=...)` counts edge-distinct paths without enumerating them, preserving duplicate edge occurrences. Native graphlib topological ordering and saturated dynamic programming; EXACT, ABOVE_LIMIT (lower bound only) or UNKNOWN for incomplete/cyclic/missing adjacency. Exclusions remove node identities, not inferred aliases; known start=goal counts one empty path unless excluded. No graph acquisition, impact verdict, scheduler, or automatic graph reconstruction. Prefer native build graph queries if available. Bound 10000 nodes/100000 edges, count cap up to 10^12.

For already acquired compiler-style depfile bytes, `depfile.dependencies(data,target)` returns deduplicated dependency identities in observed order for exactly one matching record, or UNKNOWN for missing/ambiguous records. The bounded subset accepts one target per record, space/tab, newline continuations, comments and escaped names. UTF-8, 1 MiB cap; unsupported Make syntax rejects. No general Make interpreter, variable expansion, filesystem resolution, symlink/alias normalization, stale depfile detection, freshness or completeness guarantee. Caller selects the actual build target, binds the depfile to the exact build, normalizes paths through the existing provider and retains raw observations. Prefer native build tooling where sufficient. Source [path count](https://github.com/google/ninja-go/blob/dd79e994423fd7d3e85057ce42f3be82ed4b7fcf/subcommands/cmd-path.go) and [depfile parser](https://github.com/google/ninja-go/blob/dd79e994423fd7d3e85057ce42f3be82ed4b7fcf/parse/depparse.go). Scoped source comparisons pending.

Depfile continuation is accepted only at an unescaped token boundary; an escaped backslash before a record newline remains part of the filename. Ambiguous inline unescaped hash and embedded continuation reject rather than silently narrowing dependencies. Actual CASFS TapDecode is exercised as a provider in the boundary fixture; decoded prefix and zero decoder error alone cannot establish complete capture. Retain terminal/drain and explicit dropped/error counts before using existing planner or cache eligibility.

## Optional dispatch pressure observation

When an already planned batch must satisfy an adopted live resource-pressure policy, use native admission or the existing [resource-window pressure gate](../verify/RESOURCE_WINDOW.md#sampled-resource-pressure-gate-ninja-candidate) before dispatch. PAUSE or UNKNOWN withholds affected new work under that policy; READY only clears that observation, not dependency, resource occupancy, permission or freshness obligations at actual execution. The plan remains unchanged; no built-in scheduler or automatic waiting.

## Optional access and upstream-change diagnostics (candidate)

`file_effects.select_accesses` filters authorized already-normalized observations (request identity, response identity, direction, canonical relative path, role). Exact selected paths or selected roles match, subject to the explicit direction filter. Deletion has no role. Preserve matching rows and occurrence order, including repeated attempts; a partial population reports UNKNOWN with positive matches, never proves absence. Resolve patterns through an existing native trusted query first; no regex engine, capture, indexing service or alias inference. `triage_build_change` classifies a known output delta and direct changed inputs against individually observed producer deltas: UPSTREAM_ASSOCIATED only with complete evidence, no input additions/removals and all changed inputs having changed producers; REVIEW for independently observed other changes or no changed inputs, UNKNOWN for unresolved evidence, NOT_CHANGED for an observed unchanged output. These are investigation hints, not causality, suppression, root-cause proof or permission to omit work. Mixed and unknown inputs remain visible, unlike order-dependent early return in the source. See [ABFS intake](../../experiments/abfs-intake.md#diagnostic-provenance-wave).

Scoped original comparisons and owner tests passed in run 46296709446: [access provenance](../../experiments/fixtures/abfs-access-provenance-parity.json) and [upstream association](../../experiments/fixtures/abfs-upstream-association-parity.json). No live provider or causal inference parity.

## Optional pending-count/age batch trigger (candidate)

For a provider with explicit batching policy, `pending_batch_trigger` returns DUE for a known positive backlog above the count threshold or a nonempty backlog above the elapsed threshold. Both boundaries are strict. An empty complete backlog is EMPTY; a known below-threshold complete observation is WAIT; unresolved evidence is UNKNOWN unless a valid positive observation already establishes DUE. Partial counts must be trusted lower bounds; elapsed ticks share a caller-established clock and explicitly defined anchor. Use the age of oldest pending work if that is the actual latency policy; the source Git pack policy uses time since last pack update, not per-item age. No automatic timer, dispatch, retry, packing or deadline guarantee. Native batching first; this is an optional decision, not a new stage. [Source scope](../../experiments/abfs-intake.md#pack-batch-and-native-integrity-wave).

Observed finite count-age comparison 10/10 and partial/empty owner tests PASS at run 46299112133, [paired receipt](../../experiments/fixtures/abfs-pending-pack-batch-parity.json).

## Optional dirty directory recomputation frontier (candidate)

For a provider with an already-observed stable directory inventory and upward dirty propagation, `dirty_directory_frontier(rows,complete=...)` selects dirty directories without unresolved dirty children, pruning clean/excluded branches and withholding uninspectable or unknown branches. Each row is (canonical relative directory path, dirty, excluded, inspectable); empty path is the included root. None denotes unknown. Complete describes inventory membership, not certainty of every attribute. Incomplete inventory returns UNKNOWN without ready advice. PARTIAL may contain independently observed ready siblings; OBSERVED is a selection, not completed work. A dirty ancestor must remain dirty until descendants and its own generation have actually been reconciled. Caller establishes stable coherent observations, all relevant children, actual lock/authority and provider-native recomputation, then rechecks readiness before execution. No filesystem scan, lock, automatic mutation, retry, new scheduler or cross-generation reuse. Prefer native provider where available. [ABFS source scope](../../experiments/abfs-intake.md#dirty-directory-frontier-wave).

Observed finite dirty-directory frontier comparison 8/8 and unknown/lock/incomplete inventory owner tests PASS at run 46301047035, [paired receipt](../../experiments/fixtures/abfs-dirty-directory-frontier-parity.json).

For already observed complete acyclic dependency graphs, `dependency_paths.inherited_priorities(graph,requested,complete=...)` returns max nonnegative integer priority for each node including every dependent's inherited urgency. Zero means unrequested; unknown/cyclic graph returns UNKNOWN. This is planning advice only: actual ready checks, executor ordering, fairness and capacity remain separate. `closure_cut(graph,roots,verified,complete=...)` selects reachable required identities in prerequisite-first order, stopping at independently verified receiver closures (including their descendants shared via other paths). Present headers alone are insufficient; verified closure identities must be current for the exact graph/scope. Prefer native Git rev-list or provider-native graph traversal. No actual acquisition, authorization, queue, retry, mutation or closure proof. Same graph bounds as path counting. [Scoped source and native comparison](../../experiments/abfs-intake.md#bulk-residual-graph-and-provider-wave).
