# Composition v0.2 — effect assembly

Candidate contract; use existing execution and planning forms.

<a name="1-레퍼런스와-adf의-차이"></a>

## 1. Sources

Addy/Pstack: reusable procedures. ADF: connect missing conditions to effects and preconditions, not fixed playbook versus free planning. Original comparison.

<a name="2-조립-원리-후보-목표에서-역으로-실행은-순방향"></a>

## 2. Reverse composition, forward execution

```mermaid
flowchart LR
    G[Acceptance gap] --> N[Select effect]
    N --> P{Inputs ready?}
    P -->|No| E[Compose missing prerequisite]
    E --> P
    P -->|Yes| X[Execute within boundary]
    X --> V[Actual result + evidence]
    V --> G
```

- Required conditions + constraints minus valid evidence → remaining gaps.
- Reuse applicable preset or direct atom/molecule. Resolve missing prerequisites; execute the applicable dependency path.
- Retain supported path; changed premise/failure → feedback and affected-path replanning.

<a name="비교-실험으로-유보-합의"></a>

### Comparison pending

| Arm | Planning |
| --- | --- |
| A | Forward from current state |
| B | Backward from goal |
| C | Applicable preset first |

Same mission, initial state, tools, mandatory evidence, model/settings and budget where possible. Compare new versus recurring tasks separately. Correct acceptance first; unnecessary work, replans, calls, tokens/time second. No winning algorithm or new infrastructure assumed.

<a name="상태-중심-조립-v06"></a>

## State-centered composition (v0.6)

[Structural advance](tools/analyze/structural_path.py) composes the existing mission projection with exact registered effects, supplied host offers, prerequisite evidence and effect preflight. Only one ready unmet candidate is returned; complete PASS closes without selecting another effect. Incomplete scope, unsupported bindings and unresolved prerequisites remain explicit. Semantic ordering, actual authority, resource accounting and execution stay with their owners. Evidence may eliminate a transform.

<a name="bounded-reconnaissance-and-macro-composition"></a>

## Bounded reconnaissance and macro composition

Unclear next effect at scale → only missing [Project Entry](presets/project-entry.md) effects. Direct known effects bypass. Inventory/path/map owners: [subject observation](atoms/subject-observation.md), not intake.

<a name="analyzemission-path-金"></a>

## analyze.mission-path (金)

**Input:** parent goal/boundary/acceptance + observed state + relevant map/constraints.  
**Entry:** consequential next effect/order unclear. Ready known effect → bypass.

| Decision | Rule |
| --- | --- |
| Cut | Independently acceptable observed outcomes and direct dependencies; [spec-scope](presets/spec-scope.md), then [batch-plan](tools/analyze/BATCH_PLAN.md) for declared units/footprints. Choose cuts by demonstrated independent acceptance and actual dependencies. |
| Order | Authorized ready effect resolving consequential uncertainty, critical dependency or evidenced risk at proportionate cost. Explain material alternatives; ground estimates/edges/scores in evidence or mark UNKNOWN. Obtain smallest discriminating observation if uncertainty reverses choice. Keep dependency readiness and execution authority distinct; satisfied dependencies alone do not grant dispatch. |
| Challenge | Before consequential multi-unit plan, test plausible missed requirement, shared dependency or riskiest premise. Repair affected cut or retain gap. |
| Delegate | Child carries scoped acceptance, constraints and necessary input/evidence; existing mission/verification and sufficient delegated context. |
| Batch | Establish selection coverage/exclusions; reuse valid preparation; bind authorization per effect. Check permission/conflicts per effect; retain actual per-item completion/unknown; select pending effects only. Independent reads may batch without assumed concurrency/gain. Replan affected group only. |
| Coordinate | Use actual accepted prerequisite evidence at relevant scope. Re-evaluate remaining independent blockers; readiness requires all applicable prerequisites. Use owner state + conditional write for competing claims. |

**Return:** supported next effect/bounded path, prerequisites, acceptance refs, blockers/unknowns and material rationale. Return planning evidence only; execution, authority and completion belong to their owners. Reconcile child results through state composition and [context-handoff](presets/context-handoff.md). Stop planning when next effect and boundaries are grounded.

[Scoped ECC pilot](experiments/061-ecc-macro-entry-distillation.md#cross-mission-ownership-correction). No automatic planner, tracker, batch engine or claim service.

<a name="3-조립의-최소-규칙"></a>

## 3. Connection invariants

| Invariant | Requirement |
| --- | --- |
| Compatible | Actual output satisfies downstream input/precondition |
| Complete | Path covers intended state and mandatory acceptance |
| Bounded | Preserve approved authority, scope and mandatory obligations |
| Reuse | Same valid input/evidence once; compare actual effects |
| Minimal | Least unnecessary work among sufficient paths; choose from grounded alternatives |

Record expected and observed effects separately. Missing effect/tool/prerequisite → unmet return.

<a name="4-예시-레이블-크기-축소"></a>

## 4. Worked example: smaller label

```mermaid
flowchart LR
    A{Target known?} -->|No| B[Locate label]
    A -->|Yes| C[Set size]
    B --> C
    C --> D{Render requires build?}
    D -->|Yes| E[Build]
    E --> F[Observe smaller label]
    D -->|No| F
```

Boundary: unrelated UI/behavior unchanged. Acceptance: actual smaller render + applicable project gates. Skip known target; recheck invalidated evidence. Verify the requested visual change. Illustrative composition; registration and test status remain separate.

<a name="5-유레카-후보-노드-이름보다-연결부가-중요하다"></a>

## 5. Connections over names

Alternative implementations are equivalent only for the required condition/effect. Screenshot, accessibility tree and render measurement are not interchangeable by name. A preset preserves a useful connection; reuse canonical atoms and molecules and existing admission.

<a name="프리셋-보존-판단--조합-자체의-가치"></a>

### Preset retention

| Candidate | When |
| --- | --- |
| Direct | Existing atom/molecule or simple assembly sufficient |
| Reuse/strengthen | Same effect/scope; merge residual at owner without harming other consumers |
| New | Distinct recurring/evidenced connection prevents omission/order error or repeated assembly |
| Defer | Evidence insufficient; record unresolved scope in existing receipt |

Compare trigger/exclusions, dependencies, order, authority, failure/UNKNOWN, evidence and return. Same atoms can form distinct connections. Keep scope cohesive; assess retention/change when requested or evidenced.

<a name="비교-검증--저장된-연결의-순효용"></a>

#### Comparative evaluation

- A = best existing direct/composed route without candidate; B = optional candidate. Use the strongest applicable existing baseline. Freeze task, starting state, tools/model/settings, authority, budget and rubric; fresh contexts.
- Cover intended activation, direct bypass, adjacent preset, failure/unknown and missing authority. Forced invocation ≠ natural selection.
- Grade actual effects, required order, completion/blocking, evidence and return using [skill-parity](tools/verify/SKILL_PARITY.md); require preservation of every mandatory criterion; report LOSS and GAIN separately.
- Only after behavior: actual loading/tokens/calls/rework/time; separate failed-run costs. Unobserved recurrence/maintenance stays UNKNOWN. Use [measured-improvement](presets/measured-improvement.md) and [metric-trial](tools/verify/METRIC_TRIAL.md) for supported claims.
- Retain if distinct value and obligations preserved; strengthen existing owner if sufficient; remove only with demonstrated consumer preservation and better route. Equal supported results favor direct/reuse; insufficient evidence → defer redundancy judgment. [Admission/migration](INTEGRATION.md#capability-admission-and-lifecycle-experimental) remains binding; admit usability only with required independent routing/cost evidence.

<a name="6-범위-및-다음-단계"></a>

## 6. Status

P3 semantic candidate; actual independent composition and agent comparisons pending. P4/P5/P6 contracts and scoped experiments exist. No global graph optimizer, scheduler or new execution engine.
