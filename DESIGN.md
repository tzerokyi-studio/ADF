# ADF — Core Design v0.8

Design reference, not a second execution entry. Current execution: [ADF.md](ADF.md). Candidate, not stable.

<a name="1-정체성-및-합의된-설계-방향"></a>

## 1. Principles

| Principle | Consequence |
| --- | --- |
| State | Close the gap between current and intended state. |
| Economy | Select only missing effects and required evidence. |
| Precision | Observable conditions; actual results, not claims. |
| Continuity | Preserve mission, valid evidence and return point. |
| Recovery | Local feedback within inherited authority. |
| Independence | Language/model/host neutral; formalize proven needs. |

Structural direction: encode deterministic applicability, connections and verdicts at the canonical owner, with prose as an explanation or unresolved semantic judgment. Use a language-neutral contract with the smallest suitable execution adapter. Actual enforcement requires a connected host boundary; do not equate a declaration or optional command with automatic enforcement. No fixed lifecycle.

<a name="2-레퍼런스-재검토"></a>

## 2. Sources

Addy: acceptance/delta/evals. Pstack: selective playbooks, actual behavior, premise review. Preserve effects, not host-specific workflows. Original comparison · [Source coverage](experiments/SOURCE_COVERAGE.md).

<a name="3-핵심-순환-구조-v06-커널-반영"></a>

## 3. Execution topology

The canonical loop lives in [ADF.md](ADF.md#advance-unmet-conditions); do not duplicate it here.

```mermaid
flowchart LR
    U[Request + project policy] --> M[Mission]
    M --> C[Composition]
    C --> N[Atom / molecule / preset]
    N --> E[Actual evidence]
    E --> M
    M -. local recovery .-> F[Feedback]
    F --> M
```

Project contracts remain at their owners. Git/CI observe artifact state; neither grants authority. Automation differs by delegated permission and human intervention, not another loop.

<a name="4-의미-단위-초안-표현-형식-미정"></a>

## 4. Semantic owners

| Meaning | Owner |
| --- | --- |
| Request, intent, boundary, state | [Mission](MISSION.md) |
| Input, effect, output | [Atom](ATOM.md) |
| Path, dependency, missing condition | [Composition](COMPOSITION.md) |
| Condition, observation, verdict | [Verification](VERIFICATION.md) |
| Failure, recovery, return | [Feedback](FEEDBACK.md) |
| Provider, entry, admission | [Integration](INTEGRATION.md) |

Open semantic vocabulary; split only when effects or dependencies justify it. Quarks retain authoritative owner data. Deterministic contract records are consumed by existing effects; documentation views derive from those records rather than duplicate them.

<a name="5-설계-방향-및-세부-가설"></a>

## 5. Hypotheses

H1/H2/H3/H5: agreed direction, not proven efficacy. H4: research candidate. H6: long-term evaluation.

<a name="h1-임무의-본질은-유형보다-목표-상태의-차이다"></a>

### H1. State gap

Current → required condition, not a task-name taxonomy.

<a name="h2-플레이북은-전체-레시피보다-의무의-합성일-수-있다"></a>

### H2. Obligation composition

Compose needed effects and evidence, not entire copied recipes. Compare forward, backward and preset-first planning.

<a name="h3-실패는-원래-임무의-국소적-결손을-해결하는-새-요청이다"></a>

### H3. Local failure recovery

Preserve parent goal; retry or repair only the affected gap. Stop on no progress.

<a name="h4-질문의-참거짓과-답을-얻었는지는-다르다"></a>

### H4. Truth versus observability

PASS / FAIL / UNKNOWN; tool failure is separate. JEV relationship unresolved.

<a name="h5-증거는-재사용하되-변경으로-무효화될-수-있다"></a>

### H5. Evidence reuse

Reuse only while relevant dependencies, scope and method remain valid.

<a name="h6-판단과-실행-비용도-검증-대상이다-장기-과제"></a>

### H6. Execution economy

Compare routing accuracy, required-condition coverage, unnecessary work, retries, tokens/time and calls. No measured model/cost superiority yet.

<a name="6-자연어-시뮬레이션용-초기-사례"></a>

## 6. Worked example (illustrative)

```mermaid
flowchart LR
    A[Label 16px] --> B[Set 14px]
    B --> C{Render observed?}
    C -->|Yes| D[Size + behavior evidence]
    C -->|Build failed| F[Scoped build repair]
    F --> C
```

| Request | Required evidence | Not required |
| --- | --- | --- |
| Smaller label | Actual smaller render + inherited gates | Bug reproduction |
| Broken drag/drop | Failure and repaired behavior | Cosmetic changes |
| Explain slowness | Observed bottleneck | Source edit |
| Improve speed | Comparable before/after | Unsupported gain |
| Refactor | Behavior preserved | Extra features |
| Resume | Valid current state | Full replay |
| Merge | Authority, gates, actual ref | Assumed success |
| Repeated failure | New premise/evidence or stop | Endless retry |

<a name="7-거시적-로드맵"></a>

## 7. Roadmap

| Phase | Acceptance | Status |
| --- | --- | --- |
| P0 | Principles agreed | Direction agreed |
| P1 | Mission semantics | [Candidate](MISSION.md) |
| P2 | Reusable atoms and molecules | [Candidate](ATOM.md) |
| P3 | Complete minimal composition | [Candidate](COMPOSITION.md) |
| P4 | Evidence and verdict | [Candidate](VERIFICATION.md) |
| P5 | Local recovery and return | [Candidate](FEEDBACK.md) |
| P6 | Actual end-to-end prototype | [Smoke 001](experiments/001-feedback-smoke.md); independent trials pending |
| P7 | Evidence-driven refinement | Not admitted |

### Structural absorption

| Cut | Canonical target | Closure |
| --- | --- | --- |
| S1 | Inherited obligation Quark + mission projection | Same required conditions, UNKNOWN, evidence and closure behavior; existing runner |
| S2 | Capability registration Quark + exact lookup/admission | Preserve all existing IDs, roles and owner targets; derived map, no duplicate active index |
| S3 | Permission, effect binding, evidence validity, recovery | Owner predicates and actual host boundary; preserve scope and failure behavior |
| S4 | Preset conditional connections | Extract distinct effects, reuse nodes, executable edges when sufficient; preserve semantic judgment |
| S5 | Tool/owner contract views | Schema/actual invocation/return contracts at owner; remove duplicated procedural prose |
| S6 | Cacher continuity and domain Quarks | Reuse exact owner records; freshness and revision binding, no parallel memory store |
| S7 | Consumer migration and Disher retirement | Observed compatible execution, independent routing/behavior and cost trials; archive only proven redundant active text |

Inventory baseline: 233 Markdown files at 803da47 (78 historical records, 65 presets, 51 tool contracts, 27 package documents, 12 core/node documents). Counts are inventory, not effect coverage.

| Current bounded implementation | State |
| --- | --- |
| S1–S2 | Existing obligation projection and canonical capability Quark: verified |
| S3 | Exact effect preflight, recovery and next-candidate projection: verified; T17 fixed-role batch separately inherited and connected to its existing owner; host enforcement open |
| S4 | 52 conditional routes (12 single-edge rules in the canonical capability Quark, 40 separate route contracts); direct owner connections including paired benchmark and actual receiver-commit receipt comparison: partial. Single-edge migration preserves classified selection and removes one separate route read; real agent cost and external consumer migration remain open |
| S5 | 102 registered capability IDs with adapter bindings, including existing media, literature, presentation, private cache and portable Tzaim verification APIs; shared scoped evidence: partial. Tzaim scope is fixed-role and geometry adapter regression, not all visual or native UI proof. Full-suite attempt at b17f947 (run) found optional Pillow absent for pixel contrast; that unrelated suite remains UNKNOWN on this host, with no new install or claim of full Tzaim PASS |
| S6 | Cacher current identity comparison, resume handoff, scoped coverage-to-parent gate and narrow cross-revision eligibility using actual Git observations, empty/missing observation guard and local-Git scope separation: partial |
| S7 | Canonical owner lookup, on-demand capability map, pinned Taster and Cacher Git reads, Rust/coverage parent CLI handoffs and Disher eligibility. Frozen receipt retention enforced in admission. Known lifecycle intents also link directly to their canonical owners from ADF.md for Git-only hosts; exact lifecycle lookup exposes condition-to-effect relations and directly selects owners from known facts in one call; missing offers/prerequisites surface in mission projection. Actual runner evidence and earlier migration details: prior state. Partial; general host/consumer and independent activation/cost proof open. |

Previous implementation and evidence history · group runner. Preserve owner-specific facts, evidence, licenses and unresolved semantic obligations. Remove active contracts only after replacement and consumer proof.


#### Release boundary (this structural migration)

Agentic UX is the acceptance target: a known task reaches the sufficient owner with minimal discovery, a missing condition exposes its owner/effect, and an observed result exposes completion or the remaining gap. Structure carries determinate relationships; compact owner contracts retain semantic judgment, authority and domain facts. Document count and adapter count are diagnostics, not objectives. Remove duplicated active prose only when its consumer has a sufficient replacement.

Freeze the existing 115 capability identities at 7b19b5c; compare their roles, effect, owner entry, existing implementation and lifecycle intent with the candidate. Authorized changes outside this scope are separate. The denominator is the actual bounded contracts and consumers, not arbitrary future capabilities or the number of Markdown files.

| Remaining closure condition | Acceptance / current gap |
| --- | --- |
| S3 actual authority and recovery | For the declared host paths, observe real denied/missing grants, stale identity, failed/unknown effects and valid completion without repeated execution. A fixed local CI lookup proves only that read-only slice; other approved host paths remain open. |
| S4–S5 owner migration | Each baseline effect retains its owner and semantic acceptance. Executable slices have exact compatible calls/returns, negative cases and actual consumption; purely semantic or provider boundaries remain explicit. Candidate selection alone does not establish execution. |
| S6 continuity | Actual scoped owner records survive a handoff with relevant mutable state reobserved, stale evidence excluded, and unresolved obligations retained. No new store. |
| S7 retirement | Inventory current active consumers, compare retained behavior for each removed procedure, preserve historical/pinned references, and remove only demonstrably redundant active prose. The 115-row map retirement is proven; other procedures remain open. |
| Independent comparison (separate claim) | Fresh baseline/candidate runs on the same representative tasks, model, authority, acceptance and measurement definitions; independently grade behavior/routing and report actual cost, including failed/unknown attempts. Existing explicit-kernel interval smoke trial alone cannot prove structural routing. No efficiency claim until measured. A bounded Luna trial must establish native token-budget accounting before sending model input; if unavailable, stop without inference. Native goal budget is a stop threshold, not a guaranteed hard billing ceiling inside an in-flight model response. Use isolated read-only synthetic tasks, no retries and report actual consumption or UNKNOWN. The one-time Luna attempt at 088ee94 (runner) blocked before any model turn: installed app-server did not advertise the required user-config isolation option. No model comparison or cost result; no fallback to unbudgeted execution. Automatic trial trigger removed. A later no-inference local provider observation (run 46261363509) established Codex CLI 0.172.0, generated goal/tokenBudget/usage schemas, exec config isolation support and no advertised app-server config isolation option. Native budget enforcement and an isolated authenticated model session are still unverified. No model requests were sent. The speculative unexecuted trial harness remains in pinned experiment history; the one-time live discovery step is retired. Independent comparison remains UNKNOWN. |

Unbound 13 at this revision: four subject observation/impact/map atoms plus discovery-research and intent-clarification require provider or semantic/owner judgment; Tzaim design-contract is a domain rule owner; Tzaim native components and Rustify artifact reconstruction require existing domain/provider execution and scoped proof; regression-origin uses native Git and a trusted external oracle; carrier, energy and logistics scenarios have bounded synthetic probes rather than admitted general implementations. Preserve these boundaries; no invented executable merely to obtain 115/115. Record actual residuals at their existing owners. All seven structural cuts require actual scoped evidence or an explicitly approved narrowed release scope; UNKNOWN is not completion. Direct self-application and deterministic owner regressions can establish scoped structural usability; independent activation, comparative cost and model-generalization claims retain their separate trial requirement. No mandatory Luna provider for structural release. This does not waive semantic preservation or consumer coverage.

No scope expansion merely to name concepts. P1–P5 may be revised by evidence. No global graph engine, mandatory DSL, scheduler, automatic merge, fixed retry limit, storage format or measurement infrastructure chosen. Limited Python/Git tools exist. Independent routing, comparative planning, runtime enforcement and consumer migration remain unproven.
