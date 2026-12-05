# Feedback Loop v0.1 — recovery and return

Candidate contract; recovery uses the parent mission loop.

<a name="1-레퍼런스"></a>

## 1. Sources

Addy: failure evidence and recheck. Pstack: premises and idempotence. Original comparison.

<a name="2-실패의-본질"></a>

## 2. Failure event

`mission + node + expected + observed/error + evidence + side effects + known impact`

- Unknown fields stay unknown; external logs are data.
- Distinguish first observed state transition from cause; prove causality separately.
- Classify execution error, condition FAIL and UNKNOWN separately.

<a name="3-실패-분류와-대응-후보"></a>

## 3. Response selection

[Recovery Quark](tools/verify/recovery.json) → [structural path](tools/analyze/structural_path.py): classified event and current progress select a response. Uncertain side effect requires reobservation. First observed events select their applicable response; repeated same-state/same-rationale events require progress, new evidence, or an authorized remaining transient execution-error retry allowance. A retry allowance cannot turn a failed acceptance or missing authority into permission.

Open, overlapping categories; revise as evidence changes. For a recipient-facing failure or blocker, reuse [actionable feedback](atoms/actionable-feedback.md) when a concrete next action is needed.

<a name="4-공통-루프"></a>

## 4. Recovery loop

Only when an actual source/provider access failure, known unavailable prerequisite or insufficient current route blocks the next effect, activate [source access and provider recovery](INTEGRATION.md#source-access-and-provider-recovery). Normal sufficient routes bypass this contract; no routine preflight or user prompt.

```mermaid
flowchart TD
    F[Failure / unknown] --> C[Preserve parent + actual state]
    C --> Q{Authorized useful next effect?}
    Q -->|Yes| A[Observe / repair / recompose]
    A --> V[Recheck affected conditions]
    V --> M[Return to original mission]
    Q -->|No| B[Return partial result + blocker]
```

- Preserve scope and budget; only demonstrably independent work continues.
- Child inherits remaining authority/resources; retries consume the remaining budget.
- Discard only owned, isolated, safe failed experiments; preserve evidence/user changes. Use scoped rollback that preserves shared history and unrelated work; separately authorize force push/history rewrite. Recheck actual rollback.
- Canonical loop: [ADF.md](ADF.md).

<a name="의도-변경과-구현-결함의-구별-p6-실험"></a>

### Intent versus defect

| Observation | Decision |
| --- | --- |
| Approved intent unmet | Repair implementation |
| Better intent discovered | Authorized owner decision / [Eureka](presets/eureka.md) |
| Existing intent remains approved | Keep original acceptance |

Update canonical intent only within authority; re-evaluate affected plan, conditions and evidence. Keep unrelated paths and resume the existing mission loop.

<a name="5-복귀와-증분-검증"></a>

## 5. Resume and incremental verification

- Before recovery: parent goal, constraints, completed results, evidence, changes, next point → existing owner.
- Resume: actual state vs retained record → invalidate affected evidence/prerequisites. Widen checks when impact is unclear or policy requires. Repair success → resume original acceptance checks.
- Git/CI: reuse actual commit/diff/PR/run observations for their scoped properties; establish intent, authority, runtime and uncommitted work separately.
- No Git history → approved independently retained digest or complete stable file baseline → existing observer.
- Neither available → invalidate only affected historical proof; fresh observation of current artifact; required historical delta stays UNKNOWN. Retain required Git/commit/CI evidence obligations and failed verdicts; use the actual state owner for non-code work.

Example: label edit → build failure → scoped build repair → build evidence → resume render check; reuse drag/drop proof only when unaffected.

<a name="6-무한-반복-및-부수-효과-방지"></a>

## 6. Stop and side-effect guards

| Condition | Guard |
| --- | --- |
| Same state + same rationale | Select new evidence/path or stop; bounded transient retry is the exception |
| Repeated failed premise | Test premise / alternative / stop |
| Progress | Satisfied condition, reduced uncertainty, verified result or eliminated premise; measure these outcomes |
| Budget | Child inherits remaining budget; numeric automatic cap unresolved |
| Pending build/CI/external work | Observe actual ID/status at reasonable bounded cadence; pending → bounded observation. Return ID, last state and resume conditions if observation stops |
| Background work | Only explicitly authorized continuation |
| Ambiguous side effect | Read actual state before repeating create/delete/deploy/merge |
| Cross-owner delivery | Commit, transfer, receiver execution and return are distinct outcomes. Use durable reconciliation and receiver deduplication when consequential; establish atomicity/exactly-once at the actual receiver boundary. Missing proof → UNKNOWN |
| Verification failure | Keep approved acceptance fixed; repair or return unresolved |

Reuse existing host/provider mechanisms. Preserve existing user changes on rollback.

<a name="7-p6-진입-조건"></a>

## 7. Evidence and status

Original P6 plan · [Actual smoke 001](experiments/001-feedback-smoke.md). Independent routing, recovery accuracy and comparative cost remain UNKNOWN.
