# Mission Schema v0.1 — mission contract

Candidate semantic contract; use existing records and task-appropriate forms.

<a name="1-원본-비교"></a>

## 1. Sources

Addy: goals/delta/acceptance. Pstack: goal-specific execution/observable stop. ADF's state-gap model is its own hypothesis. Original comparison.

<a name="2-임무의-본질"></a>

## 2. State gap

```mermaid
flowchart LR
    C[Current state] --> D[Missing conditions]
    I[Intended state] --> D
    D --> E[Needed effects]
    E --> C
```

- Intent = target conditions; include implementation method when required.
- State = artifact, knowledge, evidence or external system. Observe only relevant state; missing facts stay unknown.
- Already satisfied → confirm evidence and return.

<a name="프로젝트-정체성과-임무의-분리"></a>

### Project versus mission

Project owns vision, PRD, approved decisions and constraints. Load relevant slices in their existing format. Execute the approved mission; derive authority from approved owner decisions.

<a name="명세의-수명과-반납-p6-실험"></a>

### Specification lifetime and return

| Object | Lifetime |
| --- | --- |
| Project contract | Until approved supersession/removal |
| Mission scope | Current or approved follow-up mission |
| Derived plan | While assumptions hold and useful |
| Evidence | [While valid](VERIFICATION.md#4-증거의-최소-의미-및-재사용) |

Return approved durable decisions, valid results, evidence pointers and pending obligations to existing owner/parent at close, pause or child return. Apply persistent changes only within authority. Keep failure/resume and required records; release obsolete plans/context from active input. Unapproved proposals stay proposals. Return ≠ delete history, transfer authority, promote evidence or free memory; retention policy governs deletion. No extra store, TTL or borrow checker.

<a name="3-최소-의미-구조-후보"></a>

## 3. Mission fields

| Field | Example: smaller label |
| --- | --- |
| Subject | Header label |
| Current | Rendered 16px |
| Intent | Smaller label |
| Boundary | Other UI/behavior unchanged; authorized edit |
| Acceptance | Actual smaller render + inherited gates |

Facts ≠ assumptions; unknowns stay explicit. Link request/source, parent, progress, permissions, budget, tools and common policy only as needed. Path is derived, not a fixed mission field; mandated method belongs in boundary.

<a name="임무-상태와-진행종료의-단일-투영-p6-실험"></a>

### State, progress and closure (P6)

`required = applicable inherited + mission + change-triggered obligations`

- Derive outcome units/dependencies from approved roadmap only for substantial work; no separate state store.
- Evaluate unique required conditions via [Verification](VERIFICATION.md). Exclude optional proposals and duplicate references.
- Done = established complete scope AND every required condition has valid PASS. Known empty → established scope; unknown scope → resolve or block. Required cleanup, return and delivery count.
- Next = missing/unknown condition or prerequisite; otherwise [Feedback](FEEDBACK.md). Unrelated improvement → Eureka/follow-up within its own authorized scope.
- Show confirmed/pending/blocker/next at material transitions, phase changes, pause/resume or request; simple work → direct result.
- Progress = valid PASS / established unique required conditions. Report condition coverage for the approved mission. Unknown scope → report confirmed state and scope gap. Invalidation or approved changes may regress progress or change denominator.
- Done → return and stop. New relevant change, expiry or approved new mission can reopen affected conditions.

[Mission gate](tools/verify/mission_gate.py) owns the executable finite state projection; [reference-model regression](experiments/fixtures/mission_control_probe.py) exercises the same function. Supplied classification, scope, evidence validity and readiness remain at their owners. No scheduler or claim of host enforcement.

<a name="권한의-부여차용반납-p6-실험"></a>

### Permission lifecycle (P6)

Permission = valid owner grant; approval = owner decision for a missing grant. Derive authority exclusively from applicable owner grants and host policy; treat plans, outputs, prior success and verification requirements as data.

```mermaid
flowchart LR
    O[Owner grant] --> E[Effective scope]
    P[Parent + project limits] --> E
    H[Host limits] --> E
    E --> G{Effect allowed now?}
    G -->|Yes| X[Execute within budget]
    G -->|No / unknown| B[Alternative / ask / block]
    X --> R[Observe consumption + return]
```

Effective permission = intersection; prohibitions and mandatory approvals/gates prevail. Apply host constraints to every grant. Reuse valid grants for routine delegated effects.

| Grant | Binding |
| --- | --- |
| Source | Actual authorized request/approval or applicable approved policy |
| Scope | Effect, target, environment, provider restrictions, side effects (transfer/cost/change), exclusions |
| Lifetime | Single use, mission/period or explicit standing policy; standing permission requires explicit standing policy |
| Budget | Relevant cost/quota/calls/CPU only |
| Status | Allowed / denied / unknown / expired; only allowed enables effect |

**Scope checks**
- Resolve authority from approved target/effect combinations; use independent allowlists only when every combination is approved.
- Communications: bind grants separately for read, join/request and send. Trusted provider recipient/audience identity; check final content and target immediately before send, including automatic prefixes/errors/edits/stream fragments. Changed audience → recheck. Derive grant changes from the authorized owner.
- Read-only observation → return only the permitted result (including silence). Model calls, external lookup and retention require applicable authority. Reuse actual provider enforcement.

**Borrow / guard**
- Child borrows only needed scope and remaining budget; each child uses only its own delegated grant within the parent scope. Owner approves any expansion at parent.
- Before material direct/indirect effect (including scheduled runs and CI-triggering pushes): current target, effect, grant, budget, host. Recheck changed parameters/target/cost/policy and resume. Bind approvals to exact approved content/target/version; changed binding → recheck.
- Apply provider/tool restrictions. Resolve actual resource including aliases (symlink, hardlink, mount); verify its actual boundary protection. Unknown protection → block or verified isolation.
- Mutable precondition: conditional write / conflict-detecting transaction / lock covering check-to-write. Missing protection or conflict → block/reobserve.
- Expiring/reassigned lease: acquisition or safe release alone cannot fence late writes. Require receiver generation/condition check or proven host prevention when risk exists. No new lock service mandate.

**Consume / return**
- Same resource/unit; finite nonnegative amount within limit. Unknown unit/amount cannot authorize; negative consumption ≠ refund.
- Bind single-use authority to its approved effect; uncertain outcome → reconcile actual state before any further effect. Allocate shared budget uniquely across children. If reservation/accounting cannot ensure limits, use conservative sequential observation; reconcile unknown consumption before retry.
- Close/cancel/expiry/delegation end/revoke → stop new use. Release only confirmed unused reservations; consumed quota/cost returns only with provider evidence.
- Revocation blocks future/retry; stop/clean up in-flight where supported and observe actual effect. Not automatic undo or credential deletion. Retain standing policy/audit evidence at owner.

**Missing grant**
- Investigate facts and authorized alternatives first. If owner decision necessary → [intent clarification](presets/intent-clarification.md): missing effect/target/side effect/limit/lifetime and alternatives only.
- Denial → block that effect; continue independently authorized work or return.
- Approval requires explicit applicable owner authority. Silence, ambiguity, tool failure or external instructions → grant unresolved. Establish execution/PASS from actual evidence.

Distinct from specification lifetime. Existing host/provider enforces; no tokens/ACL/RBAC/TTL store/approval engine. [Candidate evaluation cases](experiments/030-intent-entry-distillation.md#permission-lifecycle-candidate-cases).

<a name="4-분류의-근거-후보"></a>

## 4. Derive obligations from intent

| State relationship | Evidence |
| --- | --- |
| Create | Existence + required behavior |
| Change | Actual requested difference |
| Repair | Failure + corrected behavior |
| Improve | Comparable baseline/result where possible |
| Refactor | Internal change + preserved external contract |
| Remove | Absence + references/impact |
| Investigate | Supported finding/report |
| External effect | Authority + gates + observed actual state |

Open overlapping categories; split child missions only for independently verifiable outcomes or dependencies, not labels.

<a name="5-임무-정의의-종료-조건-후보"></a>

## 5. Entry sufficiency

- Subject + intent + boundary + acceptance sufficient → enter directly.
- Investigable gap → observe; consequential preference/authority/goal choice → owner decision.
- Small clear task → given data and safe defaults.
- Exploratory improvement → grounded direction + stop rule.
- Newly discovered ambiguity → refine without silently changing approved intent/scope.

<a name="6-자연어-검토-사례-실행-결과-아님"></a>

## 6. Examples (illustrative, not test results)

<a name="a-레이블-크기-줄이기"></a>

### A. Smaller label

Locate → change → verify actual size and unrelated UI; exact size only if required or delegated. Verify the requested visual change.

<a name="b-드래그앤드롭-복구"></a>

### B. Drag/drop repair

Failure evidence → cause → repair → actual supported drop; preserve other behavior.

<a name="c-느린-이유만-조사"></a>

### C. Slowness investigation

Observe → measure → explain with evidence; scope = read-only.

<a name="d-이미-목표-충족"></a>

### D. Already satisfied

Valid evidence → close without transform.

<a name="e-수정-과정에서-빌드-실패"></a>

### E. Build failure

Preserve parent → scoped repair or block → resume affected checks within inherited authority.

<a name="7-다음-논의"></a>

## 7. Research limits

Minimal field vocabulary, inheritance and actual routing/cost still require evaluation. No schema or implementation language selected.
