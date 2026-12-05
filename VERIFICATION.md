# Verification v0.1 — evidence contract

Candidate contract; use applicable owner verifiers and existing host enforcement.

<a name="1-레퍼런스-재검토"></a>

## 1. Sources

Addy: acceptance/common gates/cost. Pstack: actual scoped behavior and independent observation. Separate the condition from its observation method. Original comparison.

<a name="2-검증은-조건에-대한-증거-기반-판정이다"></a>

## 2. Condition, evidence, verdict

```mermaid
flowchart LR
    C[Condition] --> V{Valid sufficient evidence?}
    E[Actual observation] --> V
    V -->|Supports| P[PASS]
    V -->|Contradicts| F[FAIL]
    V -->|Missing / conflicting| U[UNKNOWN]
```

- Condition: what must be true.
- Evidence: actual observation tied to condition and subject.
- Verdict: supported judgment; command success supports its scoped condition; mission acceptance requires all mandatory conditions.
- Keep mission conditions, inherited constraints and prerequisites at their respective scope. Verify before dependent effects; all mandatory conditions need valid evidence at closure. Select tests by required evidence.

<a name="3-판정-의미-후보"></a>

## 3. Verdicts

| Verdict | Meaning | Effect |
| --- | --- | --- |
| PASS | Valid sufficient evidence supports condition | Record fulfilled |
| FAIL | Valid sufficient evidence contradicts condition | Feedback |
| UNKNOWN | Missing/conflicting evidence | Observe or block |

Prefer binary conditions where practical. Tool error is separate; without other sufficient evidence → UNKNOWN. Required UNKNOWN blocks closure. Separate optional/nonapplicable conditions. Human acceptance may be evidence for subjective requirements; label it as human judgment.

<a name="4-증거의-최소-의미-및-재사용"></a>

## 4. Evidence identity and reuse

`condition + observation + method/source + subject/version + environment/input/scope`

Reuse existing evidence references.

| Guard | Rule |
| --- | --- |
| Independence | Count independently established observations. Shared inputs or unresolved dependence → independence unproven. Use source counts appropriate to the condition and existing records. |
| Lossy transform | Observe the required pre-transform distinction before clipping/coercion/filtering/normalization, or prove equivalent observation. Establish input validity with evidence preserving the required distinction. Lost distinction → UNKNOWN. Capture only the required evidence within authority; use verifier-sensitivity when consequential. |
| Snapshot | Measurements and identity/digest must bind same stable artifact or evidenced equivalent snapshot. Establish byte/snapshot identity independently of mutable path/name/size. Reuse consistent capture; invalidate/reobserve if unclear. Choose identity proof by condition. |

**Reuse gate:** same condition + unaffected relevant dependencies/environment/inputs + sufficient method/scope.

- All established → reuse. Changed/unknown impact → affected UNKNOWN and recheck.
- Invalidate by affected dependencies; establish external state from current applicable observations. Policy-required rechecks and actual merge target/authority remain binding.
- Child PASS + conflict-free merge → assess integrated conditions. Reconcile actual targets/changes/common invariants; verify affected or uncertain conditions on integrated target. Reuse only proven independent evidence.
- Required integration unresolved → block dependent work. Return unintegrated candidates to authorized integration path. Use existing authorized integration and execution routes.

<a name="검증-방법의-드리프트"></a>

### Verifier drift

Changed code/contract/harness/environment → verify relevant checker still observes intended promise; re-evaluate current evidence. Re-evaluate changed obligations; repair only affected checker. Contract relaxation requires separate justification and authority; check the affected verifier at the relevant scope.

[Git delta](tools/verify/GIT_DELTA.md) observes file changes; establish semantic impact and CI result separately. Compare actual coverage and environment.

**Source-verifier formatting invariance (Rust).** When the condition is a semantic source binding rather than source formatting itself, do not compare raw lines, indentation, or exact source substrings. Prefer typed compiler/AST or executable contract tests; for bounded lexical checks, reuse [Rust source view](tools/verify/rust_source_view.py) and match tokens or whitespace-tolerant grammar, preserving literal values and excluding comments as evidence. Do not globally strip whitespace or punctuation (that can erase real distinctions). Preserve original offsets for diagnostics. For every changed source checker, demonstrate equivalent single-line and multiline/formatter-wrapped inputs produce the same verdict, and real omission, wrong binding/order or literal change still fails. Check the actual formatted revision and retain separate fmt, compiler, runtime and visual gates. A checker crash or presentation-only mismatch is verifier drift, not evidence of a product failure. Repair the observation method, not the intended condition.

Observed motivating case: media application's board role binding gate falsely rejected a rustfmt-wrapped `set_project_style(project, ...)` call. media application candidate `381c86a226688cfd423bf7012652ca2386e241de` uses the pinned ADF lexical source view, token-sequence checks and positive/negative controls; runner evidence. This is a scoped example, not a proof for every existing verifier.

<a name="5-검증의-경제성-조건별-충분한-증거"></a>

## 5. Evidence economy

Choose sufficient evidence by condition/risk, then cost. Match direct behavior, static checks, human judgment or measurement to the property each can establish.

| Condition | Sufficient candidate | Insufficient alone |
| --- | --- | --- |
| Build | Matching build exit + logs | Old log |
| Smaller label | Comparable actual render/measurement | Compile |
| Faster execution | Comparable baseline/result | Optimization claim |
| Behavior preserved | Relevant regression evidence | Fewer lines |
| Merge | Observed remote target/state | Local report |

Compose verification by needed evidence; comparative efficacy remains unproven.

<a name="verification-provider-selection-and-recovery"></a>

### Verification provider selection and recovery

Missing executable/checkout/runner → recover route; product verdict remains UNKNOWN absent sufficient evidence. Reuse a known compatible route; otherwise observe → analyze → actual provider → verify.

| Route decision | Required boundary |
| --- | --- |
| Discover | Owner instructions, exact target/scope, actual commands/workflows, event/ref/path/job filters, labels/group constraints and recent runs; observe current readiness/permission. Use history as a route hint; confirm readiness through available provider observations. |
| Select | Local, authorized owner/org self-hosted or approved equivalent. Reuse matching pending run/current evidence. Match source, toolchain, target, features, resources and isolation. Match the required runtime/platform proof. |
| Authorize | Before dispatch or indirect CI trigger, check permission, side effects, quota/cost. Paid/quota/unknown-cost hosted lane requires explicit applicable approval; continue authorized unmetered work. Shared runner requires owner/group grant and trusted code. Establish quota/host authority from applicable owner grants. |
| Execute | Respect CPU/RAM/disk/concurrent user headroom and owner policy. Reuse compatible trusted caches and stable work/target dirs; avoid needless clean/install/rebuild. Cache accelerates execution; establish exact revision/gates. Purge/install/system changes require applicable approval. |
| Observe | Actual dispatch, run/attempt/job, commands, scope, outcome. Pending → bounded observation; keep mission open while supported observation remains possible. Poll existing provider at bounded reasonable cadence; reuse same run. Terminal logs missing → bounded retry. Inspect failing steps and recover with original verifier/remaining gates. Bind evidence to exact revision/attempt. |
| Stop | Only no authorized suitable route within budget, genuine external blocker or missing owner decision. Return checked routes, run/job ID, last step/status, reason, missing evidence and resume point. Queue/timeout/access error → UNKNOWN. Report active authorized monitoring only when established; recover compatible provider routes first. |

**Coverage guards**
- Map actual tests to affected behavior; identify mocks, simulated time/scheduling and emulated environment.
- Use mocks to prove modeled caller effects and simulations for modeled behavior; establish receiver/concurrency/layout through required real observations. Observe real boundary if required, else narrow claim + UNKNOWN.
- Time-indexed effects: bind input clock, local/global basis, output sampling. Equal intermediates/lengths may hide drops/resampling; compare actual output identities and boundaries to independent expectation.
- Unexpected fixture escape invalidating isolation/evidence → fail or surface. Select live-service proof by required condition.
- Establish newly affected behavior from relevant executed tests or sufficient direct evidence; zero/skipped/filtered/unrelated tests and build/lint support only their observed scope.
- Missing owner verifier → [verification-provider-proof](presets/verification-provider-proof.md); consequential detection gap → [verifier-sensitivity](presets/verifier-sensitivity.md). Bounded positive, negative and edge cases; no test quota/new runner/scheduler/mutation framework.

<a name="변경-효과에-결합된-필수-검증-합의"></a>

## Inherited verification gates

`required = mission conditions ∪ applicable change-triggered obligations`

Canonical conditional routes: [inherited_obligations.json](tools/verify/inherited_obligations.json). [Mission gate](tools/verify/mission_gate.py) combines explicitly classified applicability and existing mission conditions; absent/unknown classification blocks closure, as do missing, stale, conflicting or non-PASS required observations. Query the exact routes with `python3 tools/verify/mission_gate.py --contract`. Feed a trusted scoped `adf/mission-gate@1` record to evaluate closure. One applicability fact can activate multiple distinct owner conditions. A rule's optional `mutation_requires` names earlier conditions under the same fact; `structural_path.advance` combines them with the existing offer dependencies for mutations bound to that gate. Valid evidence skips the prerequisite; independent effects and read-only observations are not delayed. Design-only work supplies the applicable owner condition explicitly in mission scope; no additional global fact. These are trusted scoped bindings, not semantic classification or host interception. UI effects require both the portable UI umbrella and the mandatory fixed-role batch condition. Each active condition requires the linked existing owner's applicable result, not merely invocation. Self-application/link integrity is manual/static evidence; independent claims require independent runs. The adapter does not classify semantic changes, authenticate evidence, run the owner gates or enforce host actions. Current callers must explicitly connect it; old paths remain applicable until proved migrated.

<a name="명세-자체의-정합성-p6-실험"></a>

### Specification consistency (P6)

Only consequential ambiguity/conflict/change or missing obligation affecting next action → scoped Analyze/Verify.

- Clear compatible conditions? Required behavior/boundaries/failures/observation missing?
- Every mandatory condition connected to an effect or valid evidence? Derive obligations from approved scope and inherited policy.
- Judge spec consistency, plan coverage and implementation proof separately. Return read-only findings to parent; clear tasks → direct execution.
- Existing verdict/reuse contracts apply; establish semantics with scoped behavioral evidence.

<a name="6-검증-규칙의-독립성-및-피드백"></a>

## 6. Independent verification and feedback

Keep approved criteria and applicable tests active. Justified requirement/checker change → separate authority and evidence re-evaluation. Independent reviewer/CI enforcement only as risk/policy requires. FAIL/UNKNOWN/error → [Feedback](FEEDBACK.md).

P4 candidate semantics; scoped Rust verifier exists. Independent verdict accuracy, agent trials and general enforcement remain unproven.
