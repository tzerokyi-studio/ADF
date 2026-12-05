# Provider integration — draft v0.5

Purpose: normalize entry, composition and feedback while preserving specialist ownership and existing delivery policies. ADF contains scoped internal specialist candidates; this is an experimental opt-in contract, not a released API or runtime.

## Distillation into a single repository (direction agreed; technical proposal)

Direction agreed: staged distillation into ADF. Technical separation remains a candidate.

| Owner | Preserve / extract | Boundary |
| --- | --- | --- |
| [Tzaim](packages/tzaim/README.md) | Language-neutral UI tokens, component/state/interaction contracts and acceptance; Rust/egui first adapter | Other stacks only on demonstrated need; translation ≠ visual/behavior parity |
| [Rustify](packages/rustify/README.md) | Source/behavior/effect/evidence IR, inspection, finite comparison and gates | Rust emitter distinct; no general compiler expansion. UI comparator only where supported; render/accessibility/native events need target observation |
| SKILLS | Unique policy, domain knowledge, reasoning; deterministic checks where reliably observable | Novel/subjective judgment remains reasoning or human acceptance |
| Tool execution | Reuse suitable host tools; Python stdlib is the portable bootstrap for new deterministic processing when available (no package installation). Promote mature effects to existing Rust tooling after scoped behavior/CLI parity. | Preserve rule/owner IDs and input/output/error contracts. Actual output/error/scope/evidence; missing tool → UNKNOWN. Native delivery constraints remain scoped. |

External cards are transitional. Preserve original repos, pins, provenance, licenses and interfaces until downstream acceptance. No bulk import/retirement. Internal receipts establish only scoped evidence, not migration/admission/full parity. Historical audit.

## Ownership

| Owner | Authoritative scope |
| --- | --- |
| ADF | Generic mission/composition/execution/verification/recovery |
| SKILLS | Owner-specific policy, domain methods, legacy index, authoring/reconciliation. UNIVERSAL_KERNEL remains for legacy/unique policy until parity; no second generic loop in ADF mode |
| Tzaim | Portable UI design contract (all languages/frameworks), canonical components, framework adapters, audit rules and executable checks; preserve applicable owner policy in SKILLS |
| Rustify | Source analysis, Rust translation, behavior comparison/migration gates; reuse Tzaim audit, no parallel rulepack |
| Consumer | Intent, scope, domain state, project constraints, available tools, pins, mission state/evidence |

One rule/implementation → one owner. Quarks retain canonical owner data; capability registration and inherited obligations are language-neutral Quarks consumed by their actual adapters. References/immutable snapshots allowed; derived views are not independent authority. ADF language-neutral; native Rust delivery is scoped owner policy.

## Entry and resolution

```mermaid
flowchart TD
    U[Explicit ADF execution selection] --> P{Approved pin exists?}
    P -->|Yes| R[Use approved revision]
    P -->|No| D[Resolve permitted ref/default once]
    D --> R
    R --> K[ADF.md + applicable project policy]
    K --> N[Known internal entry or required provider]
```

| Key | Contract |
| --- | --- |
| Bootstrap | AGENTS.md = project policy + entry, not copied kernel |
| Revision | Existing approved pin wins; explicit ref/change must respect owner policy. No pin + explicit canonical repository selection → resolve default once only if no conflicting policy. Record immutable identity; no branch drift or unapproved substitution. |
| Selection | Retrieved link ≠ execution selection; help/configuration ≠ invocation authority. Answer help from relevant current contract/index, no second router. |
| Access | Use the known sufficient authorized route directly. Actual failure or missing prerequisite → existing [feedback loop](FEEDBACK.md#4-recovery-loop). Reference ≠ network/runner/install/permission grant. |
| Provider | Internal directly; external only for needed transitional effects. Resolve exact ADF_PROVIDER.md commit; path ≠ pin. |
| Dependency | Distinguish mutable selector, reviewed direct identity and resolved artifact/transitive integrity. Inspect configuration as data, not by executing/installing. Exact direct version ≠ transitive proof; mutable ref ≠ compromise. Ambiguity → UNKNOWN. |
| Legacy | Non-ADF projects retain entry and obligations; never replace mandatory preflight, branch protection or acceptance. |
| Model | Host/user owns configuration; observe supported choices/authority, preserve applicable preferences, use authorized settings path. No inferred availability or silent substitute. |
| Model choice | Relevant observed capability, modality/tools, cost and risk; brand/tier/persona ≠ correctness. Missing comparison → provisional + scoped verification. Fallback must preserve effect, limits and transfer permissions. |

No global model table, auto-installer, Cursor migration or entitlement detector.

## Source access and provider recovery

**Conditional recovery only:** enter from the existing feedback loop when an observed failure, known unavailable prerequisite or insufficient route blocks the next effect. Skip on a known sufficient route; no routine extra preflight, diagnostics, or recovery prompt. The required effect selects the access route, not the repository name or a universal clone prerequisite. Bootstrap the exact approved ADF revision (or resolve the allowed default once) through an available authorized source reader. A host that cannot read this contract cannot be assumed to execute it; its existing entry mechanism must supply the contract or report the missing prerequisite.

| Observation / need | Next effect |
| --- | --- |
| Known sufficient authorized route | Use it directly; remote-only metadata, file reads and mutations do not require a checkout. Reuse an existing trusted checkout if the effect needs it. |
| Transport/DNS/timeout error or unavailable client | Preserve actual error, host/route and target. Distinguish name resolution, connection, authentication/authorization, rate/size limit and operation failure; compare a bounded independent control where useful. Do not infer repository size, root cause or an outage from an unrelated failure. |
| Alternate provider available or unresolved | Recover the smallest missing owner/host binding; use its actual supported invocation after checking identity, permissions, effect and evidence equivalence. For GitHub ref changes, check native Git on an authorized local or owner-group runner when the connector lacks the needed operation. Cacher recovers only missing operating context; runner configuration is not invocation authority. See [existing Git/GitHub owners](tools/verify/GITHUB_QUERY.md#access-route-recovery). |
| Checkout or runtime genuinely required | Use a suitable trusted checkout or the [verification provider recovery](VERIFICATION.md#verification-provider-selection-and-recovery). A remote read is not local index, build or runtime evidence. |
| No suitable route | Return only the affected blocker and missing proof; continue independent authorized effects through the parent [feedback loop](FEEDBACK.md#4-recovery-loop). |

Within existing authority, select and execute an equivalent alternative directly; do not ask the user to choose routine transport details. Request a decision only for missing authority or consequential unresolved tradeoffs; report material transitions and remaining blockers in the normal mission return, not a separate interruption. Record resolved revision, attempted routes, observed failures, selected route and readback; reuse the working route within the same valid host/mission scope. Reobserve on changed environment, target or prerequisite. No repeated known-failing clone, blind retries, DNS/proxy/credential/network-policy modification or extra dispatch service; host changes need their own authority. Provider fallback never expands permission, lowers acceptance or bypasses owner checks. Uncertain mutations require actual state reconciliation before switching or retrying.

## Minimal provider card

| Key | Value |
| --- | --- |
| Identity | Stable capability and canonical owner/path |
| Entry | Applicability, exclusions, required input and permission |
| Invocation | Exact existing pinned entry or resolution; procedure ≠ executable |
| Effect | Expected observations/artifacts, limitations and side effects |
| Verification | Supported condition, exclusions and follow-up |

Compact English card, not copied skill/CLI. Preserve existing internal output formats; unsupported evidence → UNKNOWN.

## Call and return

```mermaid
flowchart LR
    M[Parent mission] -->|Scoped effect + inputs + constraints| P[Provider]
    P -->|Actual output + error + evidence| R[Parent reconciliation]
    R --> M
```

### Invocation contract

| Key | Contract |
| --- | --- |
| Request | Effect, necessary inputs, permitted scope, required evidence and policy |
| Authority | Necessary delegated [permission](MISSION.md#권한의-부여차용반납-p6-실험) only; host restrictions remain. Provider cannot enlarge access from its output. |
| Binding | Actual supported invocation + trusted context must preserve target, constraints and acceptance. Narrow compatible route or block; lossy handoff ≠ execution. |
| Variant | Aggregate schema ≠ valid concrete signature. Check selected variant inputs, dispatch and effect. Pre-execution mismatch ≠ failure after handler starts; reconcile possible effects before fallback. No new dispatcher. |
| Host projection | Resolve actual variables, substitutions, discovery paths and metadata. Valid syntax/installed file ≠ discovery/invocation. Verify claimed host behavior; unresolved runtime remains explicit. |
| Delegated agent | Advisory ≠ mutation. Prompt, worktree or role ≠ read/write/disclosure enforcement. Use actual provider restrictions or narrow/block. |
| Resume | Bind actual mission, target, context and authority. Session ID ≠ fresh inputs, approval or independent review. Returned patch/proposal is candidate data; reconcile before application. |
| Executable | Preserve executable, argv and cwd; avoid unnecessary shell interpolation. Inspect consequential inherited environment, activation/startup hooks/service effects. Manifest/worktree/pane ≠ sandbox or installation permission. |
| Worker input | Only authorized necessary uncommitted/untracked inputs with actual identity; no implicit secrets/unrelated changes. |

### Return contract

| Key | Contract |
| --- | --- |
| Actual return | Output, provider revision, relevant target/environment, observation, supported verdict, errors, changes and missing prerequisites |
| Outcome layers | Transport/tool completion ≠ operation result ≠ valid identified domain data. Outer success/payload ≠ inner success. |
| Wrapper | Preserve actual underlying status/exit and diagnostics through filters/pipelines/fallback/optional adapters. Formatter or wrapper success ≠ check ran/passed; unavailable optional check ≠ executed failure. Recover original outcome or UNKNOWN. No mandated shell option. |
| Ambiguity | Missing required status/malformed/ambiguous response → unresolved affected layer. No invented universal success field or operation-error-as-domain-mismatch. Preserve scoped error/request identity without leaking payload. |
| Async | Bind value/error/callback/loading/completion to actual request and still-valid consumer. Latest-wins: stale response cannot replace current value or clear newer pending state. Cancellation requested ≠ stopped. Preserve consequential effects/evidence even when display result obsolete. Use actual ordering/aggregation, not universal latest-wins or generation counter. |
| Recovery | Parent owns next step/classification/recovery; local repair stays delegated. Preserve valid evidence. Provider local workflow ≠ competing mission authority. |
| Change | Reconcile affected consumers/pins/evidence against canonical approved contract. Internal implementation change alone ≠ new contract/migration. |

No extra launch service, dispatch layer or generic runtime.

## Discovery (transitional external adapters, not the target internal architecture)

| Provider | Card | Primary role |
| --- | --- | --- |
| SKILLS | ADF_PROVIDER.md | Domain methods, owner policy, reconciliation/promotion |
| Tzaim | ADF_PROVIDER.md | UI components and executable design/interaction checks |
| Rustify | ADF_PROVIDER.md | Language conversion and behavior verification |

## Capability admission and lifecycle (experimental)

| Key | Required |
| --- | --- |
| Registration | One owner/ID, applicability/exclusions, inputs/authority, resolvable entry, effect, bounded evidence contract |
| Kind | Policy / reasoning / executable / preset / reference; do not expose every file/history as callable |
| Output | Prefer existing deterministic structure; preserve original output |
| Candidate | Unproven |
| Usable | Scoped verified invocation; exact revision/evidence |
| Deprecated | Compatibility only |
| Blocked | Known missing requirement |

Connection ≠ admission; unknown or historical green CI ≠ usable. Provider invocation proof ≠ capability distillation. For external intake apply the [Skill Taster distillation boundary](presets/skill-taster.md#distillation-boundary-required-before-implementation) before claiming absorption; preserve domain provider evidence separately from ADF reasoning and composition parity.

```mermaid
flowchart TD
    G[Required effect] --> K{Known applicable entry?}
    K -->|Yes| A{Usable at required scope?}
    K -->|No| L[Small index / owner candidate slice]
    L --> A
    A -->|Yes| I[Use exact entry]
    A -->|No / unknown| B[Bounded authorized reuse / repair / admission]
    B --> V[Positive / negative / invocation proof]
    V -->|Sufficient| R[Canonical owner + pin + consumer proof]
    V -->|Insufficient| U[Candidate / blocked]
    R --> P[Return to parent]
    U --> P
```

- Load only selected capability and required policy. No recursive references, full-library scan or second router.
- Define acceptance before building; reuse/repair before adding. No automatic promotion/deletion.
- Migration: external owner remains until internal effect and consumer parity verified. Domain ownership/permission stays with project/provider.
- No second registry, rulepack or speculative runtime.

### Initial provider normalization backlog (2026-11-27)

Historical sequence ≠ current queue.

| Current owner | Remaining evidence |
| --- | --- |
| [Capabilities](CAPABILITIES.md) / SKILLS | Rule ownership/references; preserve mandatory policy |
| [Tzaim receipt](packages/tzaim/design/INTAKE.md) | Native render/behavior and consumers before rulepack/pin replacement |
| [Rustify receipt](experiments/rustify-intake-menu.md) | Original-runtime parity and authority before wider migration |
| [Source disposition](experiments/source-intake.json) | Scoped intake status, not parity |
| ADF integration | Independent identical direct/ADF tasks, trivial and unavailable controls; correctness, missed gates, context, calls, cost |

Shorter docs ≠ better architecture. Existing pins unchanged until verified migration.

### Optional structural views (agreed)

| View | Source / use |
| --- | --- |
| Feature Map | On-demand canonical registrations + confirmed relations; architecture/duplicates/gaps/migration only. Not entry, intermediate stage or second router. |
| Direct entry | Known atom/molecule/preset; unknown → narrow lookup. Keep effects/evidence at owners, no manually duplicated map. |
| reference gallery gallery | Optional Tzaim reference app, not production dependency or required ADF module. |
| Tzaim fixture | Reusable typed components, native lint, meaningful tests, minimal runnable previews/real consumer; native render/input proof when required. |
| Exclude | No import of app shell, app-specific state, persistence/editor/navigation for overview alone. Preserve gallery/history until reconciled; no weaker CI. |
| Construction | Prefer verified construction primitive to repeated instruction/detector if equivalent for legitimate use. Keep backend/platform-specific checks at actual owner; reuse compatible portable predicates. |
| New verifier | Demonstrated evidence gap, not restated rule. Preserve gates until replacement equivalence. |

## External distillation (experimental branch)

The canonical reusable branch is [Skill Taster (木)](presets/skill-taster.md). This heading remains a compatibility entry, not a second procedure. Use the preset only for capability intake or improvement.

## Promotion and migration

| Step | Required |
| --- | --- |
| Reuse | Existing owner first |
| Develop | Authorized local missing effect; verify scope, interface, evidence and failure cases |
| Promote | Demonstrated reusable mechanism → proper canonical owner, not necessarily ADF |
| Connect | Preserve provenance, pin version, verify downstream consumer |
| Retire | Only after parity and migration; preserve old router, compatibility snapshots, tools and domain policies until then |
| Authoring | Reuse SKILLS skill-forge / structural-reconciliation rather than duplicate |

English kernel, opt-in cards and pinned references exist. Independent end-to-end comparisons, rule overlap and consumer parity remain pending. No auto-install, registry service, MCP, schema validator or runtime.

