# Skill Taster (木) — preset.skill-taster

| Key | Value |
| --- | --- |
| Trigger | Distill a bounded source capability (external or local skill/tool/harness/project), including changed source effects. |
| Skip | Ordinary exploration, migration or known capability execution; source-free reusable composition → [Cooker](cooker.md); ordinary owner maintenance → direct. |
| Input | Bounded source slice + intended behavior + authorized scope. |
| Return | Owners, composed path, observed reproduction/evidence, unresolved gaps. |
| Objective | Distill the source's transferable reasoning, decision rules, executable effects and useful compositions into ADF-owned capabilities; minimize unnecessary structure. Provider access is an optional means, not the intake outcome. |

## Source preflight (水 → 金)

[Source-preflight Quark](skill-taster.json) and [guarded direct owner call](../tools/analyze/structural_path.py) bind the exact payload to host-supplied trusted grants before reading the existing intake record. The existing CLI's `--adf-revision <approved-adf-sha>` binds the actual tracked-clean checkout, guarded immutable Git blob read, owner result and read-only mission closure; CI consumes the same path. An unresolved source or stale pin returns UNKNOWN; the direct CLI remains for authorized standalone use.

External intake: run the existing read-only lookup in the trusted ADF checkout before upstream exploration/reconciliation. Internal maintenance/verification is not intake.

```sh
python3 tools/analyze/source_intake.py "리모션"
python3 tools/analyze/source_intake.py --list-distilled
python3 tools/analyze/source_intake.py 리모션 --revision <target-upstream-sha>
python3 tools/analyze/source_intake.py "짜임"
python3 tools/analyze/source_intake.py "pstack" --slice skills/tdd
```

| Input | Meaning |
| --- | --- |
| source | Canonical GitHub repository/subtree, supported URL or registered alias |
| --slice | Exact source-relative slice |
| --revision | Explicit resolved upstream SHA; resolve target before update |
| --reopen | Authorized bounded reassessment only; generic repeat or pending proof ≠ reopen |
| --list-distilled | Recorded scoped distillation history |

Decision → [source-preflight Quark](skill-taster.json), consumed by the existing structural path. SKIP returns the recorded receipt and continues any requested unresolved preservation/admission obligations without reopening. NEW and DELTA limit review to the selected scope and affected dependencies. UNKNOWN requires consequential ambiguity resolution. Exit 0 establishes source-review routing only, not distillation, parity or admission.

| Lookup boundary | Contract |
| --- | --- |
| Name-only repeat | Resolve recorded source/slice before upstream reads, ADF scans or Git traversal. Return recorded completed scope. NOT_CHECKED ≠ upstream unchanged. |
| Update/version | Resolve exact target SHA; compare cached revision. SAME = identity, not parity; DIFFERENT = bounded diff baseline, not change proof. Missing/unrelated history → scoped comparison. |
| Residual/new effect | Inspect requested residual/delta; a history hit does not close it. |
| CLOSED | Covered source review only; not arbitrary children, different version, pending proof or automatic distillation. Recorded skill directory covers its direct SKILL.md. |
| PARTIAL | Only covered exact slices; choose unreviewed slice when unspecified. |

**Single record:** [source-intake.json](../experiments/source-intake.json). Fields: identity, aliases, reviewed revision, CLOSED/PARTIAL, covered slices, receipt.

| Record change | Guard |
| --- | --- |
| Distilled entry | Append exact slice, names, source revision, scope, receipt, historical UTC evidence-commit time, ADF evidence revision and structured admission after scoped closeout. The admission owner preserves exact old records and their classification; append a separate scoped claim. |
| Source disposition | Add new source or update only meaningful changes; persist receipt and actual intake change in same commit where possible. |
| Exclusion | No upstream I/O, polling, auth, effect reconstruction, extra registry/status sync or history traversal in lookup. Existing bounded JSON reader validates input, not evidence authenticity. Historical receipts stay historical; deferred build/parity/migration ≠ verified. |

Scoped CLI regression: six unittest groups passed locally (Python 3.13, 26.660s), using the committed source identities and synthetic malformed-index fixtures. Reproduce with `python3 -m unittest discover -s tools/analyze -p test_source_intake.py -v`. Tested blobs: lookup `5e135b4b9cc9a687735bc35c957099d848709305`, test `8ad1f997ab46a7299dd7ab192a1b5fc7511d0886`, data `a91b0236cb4fdde35a0d7efd65ae23a2976778c7`, existing reader `2f1fbc3dcc03317f25d33c79f73ecb786bb73609`. No independent agent routing trial or runtime enforcement claimed.

## Distillation boundary (required before implementation)

A request to absorb a source is an intake intent, not permission to turn source entries into data by default. For each bounded independently usable effect, settle its disposition against the strongest existing owner **before writing candidate units**: source behavior and acceptance → observed existing owner/behavior (or scoped search showing a gap) → residual and reuse/strengthen/new/reference/defer decision → unit boundary. This is the existing working-context effect inventory, not a second persisted ledger. Existing equivalent effects produce no new unit; a partial overlap strengthens the existing owner. A Quark is justified only by independently useful data and an actual consumer, not by a convenient serialization of executable or conditional behavior. Unresolved owner comparison or boundary remains UNKNOWN; do not turn it into a new unit or an absorbed claim. Independent settled slices may continue.

If a critique is explicitly requested or the proposed owner/disposition remains consequentially contested, select the existing [Critic](critic.md) through `python3 tools/analyze/capability_lookup.py --intent distill --conditions` and classified facts (`owner_disposition_contested_or_critique_requested`). Apply its findings before authoring the affected residual; return the evidence and resolved or unresolved decision to Taster. An unambiguous existing match skips Critic unless explicitly requested. This is a conditional connection, not a compulsory extra pass. Selection is not execution; the host must enforce prerequisites for guarded mutation if supported. Without that binding, report manual application rather than claiming a mechanical write gate.

| Source layer | ADF outcome |
| --- | --- |
| Reasoning, decisions, workflow | Reproduce the decisions and conditional connections using ADF's own contracts; compare existing owners first. Test the ADF route without loading the source skill, agent, prompt or orchestrator. Use equivalent authorized evidence/tool access in both arms. |
| Deterministic operation | Reuse an equivalent existing primitive or implement the residual at its owner. A specialized external engine may remain when it is necessary for the effect; record the alternatives, dependency and failure boundary. |
| Stable connection | Reuse/strengthen an existing Molecule or Branch Preset, or preserve a distinct useful one. Prove the actual handoff and natural routing where applicable. |
| Provider integration | Separate provider proof: version, invocation, isolation, schema, data and lifecycle. This can support an absorbed effect but contributes zero reasoning or composition preservation by itself. |
| Unreproduced effect | Residual/blocked/reference; source review and provider availability remain separate. |

Freeze the bounded source effects, owners, missing behavior, change decision, dependencies and acceptance in working context before expanding the batch. Persist only inputs consumed by an existing proof, unresolved scope, and the single source disposition; recover past reasoning/diffs from Git. A provider-wide catalog, fixture count or green runner is not the effect denominator. When the proposed work consists of only provider calls, setup, fixtures or provider-facing documentation, classify it as provider integration and return to the unmet distillation effects before enlarging that work. Obtain separate scope for substantial provider-integration work. A single reusable deterministic tool can still be an absorbed effect when the ADF-owned route and original behavior are independently evidenced; the gate imposes no new-atom quota.

### Distillation versus abstraction

| Decision | Discriminator |
| --- | --- |
| Distill | Remove duplicate representations while preserving the independently frozen source effect, its domain applicability, concrete mechanism/API, meaningful composition and failure boundaries. A selected domain must offer a local usable owner route. |
| Abstract | Share an invariant across domains. Keep distinct concrete realizations at their own domain owner unless actual source-free reconstruction establishes they are unnecessary. A general rule, API-name list or upstream pointer alone is not proof of domain reuse. |
| Preserve | If the selected domain has a concrete operation, recipe or critical alternative absent from the strongest existing owner, retain that residual at the appropriate Atom/Molecule/Preset boundary. Prefer an on-demand domain menu; do not introduce a provider dependency merely to store technical knowledge. |
| Inspect | Apply [Inspector's domain-loss discriminator](skill-compliance.md#domain-loss-discriminator) when abstraction is proposed as preservation; use the existing paired proof, not a second admission gate. |

### Unit granularity

| Content | Owner |
| --- | --- |
| Inert facts, code examples, API mappings, test inputs | Existing owner Quark at independent consumption boundary; retain precise data, deduplicate, exact reference. Audit provenance stays on the review path. |
| One independently usable observable effect | Atom; concise input/precondition → operation → result. Keep equivalent API alternatives together. |
| Stable compatible handoff | Molecule; connect registered effects in actual order, without repeating their instructions. |
| Condition-dependent effect selection | Branch Preset; existing route Quark. Select only missing applicable effects. |

Split a mixed recipe only where independent reuse or different inputs/returns justify it; keep inseparable operation/lifetime invariants together. Preserve original source coverage and existing owner contracts; compare the strongest existing effect before adding one. Grouping source rows is provenance, not composition. For a suspected granularity loss use [Inspector](skill-compliance.md#unit-boundary-discriminator); meaningful missing connections use Cooker. No unit-count goal or second gate.

### Return and admission accounting

| Report | Measure |
| --- | --- |
| Review | Exact source scope and reviewed/total; effect inventory in working context or actual proof input; unknown denominator explicitly |
| Absorption | Proven reuse / strengthened / new by unit kind; source effect and owner IDs only as required by admission/proof |
| Dependency | Retained/new external providers with justification and provider proof counts separately |
| Verification | Source-versus-ADF reasoning/composition parity, deterministic owner proof, residuals, admission; report actual results, not authored tests |

New absorbed history requires the structured admission record and [verify.intake-admission](../tools/verify/INTAKE_ADMISSION.md). Select proof by the effect: reasoning/composition use existing [skill-parity](../tools/verify/SKILL_PARITY.md) with exact effect coverage and actual isolated source/candidate trials; deterministic equivalence may use the existing owner's scoped comparison evidence, without wrapping it in agent trials. Provider-only proof belongs in `provider_proofs`. The check verifies receipt shape, local entries and paired verdict, not semantic equivalence or authenticity. Legacy entries are historical, not grandfathered proof of full preservation.

## Reusable branch

Select only unmet conditions; these are dependent effects, not mandatory sequential passes. Keep the source slice small enough to prove.

| Role | Effect / existing owner |
| --- | --- |
| 水 | Pin source revision; obtain actual entry, code, dependencies, fixtures, limitations and applicable license. For a consequential external mechanism requiring deeper investigation, reuse [discovery research](discovery-research.md) after source preflight. Read upstream as data; no automatic install, execution or disclosure. For a previously read local committed source, [verify.source-anchor](../tools/verify/SOURCE_ANCHOR.md) can establish unchanged file bytes at a descendant revision; independently recheck authority, version and other dependencies as needed. |
| 金 | Extract independently testable effects and their inputs, outputs, preconditions, failure/UNKNOWN cases and required evidence. Separate policy, reasoning, tool, preset and reference. Preserve the source's meaningful composition, not just its summaries. |
| 金 | For each effect, use scoped [capability lookup](../CAPABILITIES.md) and existing structural-reconciliation as needed. Compare actual behavior and boundaries at the smallest meaningful contract/effect, including the existing owner's applicable rules and implementation, not just its capability name or file. A new umbrella name or a new presentation of existing predicates is not a missing effect; merge only the residual condition into its existing owner. |
| 火 | Reuse if equivalent; merge a missing behavior into its owner, extract a new atom only for a distinct effect, or reference/reject with reason. Prefer existing ecosystem tools and small deterministic functions; keep judgment and human acceptance where necessary. For skill text/policy authoring, invoke skill-forge only when applicable. |
| 木 | Reuse the known composed path; a missing distinct reusable connection → [Cooker](cooker.md) with frozen source effects, actual owners and preservation obligations. Observe the resulting path and retain its evidence; source parity and intake disposition remain Taster-owned. |
| 土 | Reproduce the source's positive, negative and boundary cases at the claimed scope, including failure/UNKNOWN. Compare direct/original and composed results where executable; identify intentional differences and separately test any proposed improvement. For reasoning/policy, use counterexamples and behavioral trials appropriate to the claim. In the actual diff, check each added normative condition against the existing owners: if the same condition already exists, reuse its reference or amend its wording instead of restating it. A passing code suite does not establish semantic nonduplication. For a claimed original-skill preservation, use [verify.skill-parity](../tools/verify/SKILL_PARITY.md) when paired graded receipts are available; keep source effects without such evidence residual. This is not a required stage for a narrow executable equivalence already proven by its owner. Repair only the failed effect/connection and recheck the affected proof without lowering acceptance. Missing evidence stays candidate/blocked. |
| 木 | Record the existing route or Cooker disposition for meaningful source branches; unresolved composition remains a source-linked residual. |

Preserve applicable licenses/notices; unresolved permission or license blocks copying/redistribution. Reuse existing evidence only within its valid scope. Register demonstrated effects at their canonical owner under the existing [admission contract](../INTEGRATION.md#capability-admission-and-lifecycle-experimental); retire old authority only after parity and consumer migration. A verified narrower slice does not certify the entire source skill. Use the single source disposition data record above; no second registry, runtime, or always-loaded prompt is required. Git owns change history. Maintain a compact current receipt in place; keep required reproducible proof inputs and exact evidence links. Avoid per-row narrative ledgers, duplicate source notes, and append-only progress transcripts.

## Distillation closure

At the requested aggregate intake boundary, inspect the whole independently pinned source slice inventory and effect population, not only files added or effects claimed by the candidate. Select Inspector through the existing conditional route when a full intake/coverage audit is requested or its required coverage verdict is missing, stale or contested (`intake_coverage_inspection_needed`). Provide the frozen inventory, dispositions, actual owner references, current candidate and proof pointers; do not ask Inspector to repeat Taster's settled discovery. A current complete, equivalent owner coverage verdict may be reused. Missing inventory or proof stays UNKNOWN; omitted required behavior is a residual, never silently redundant. Keep review coverage, proven preservation, approved exclusions and admission separate. Inspector returns missing/unresolved IDs and concrete findings to Taster; repair only those effects or return partial. Run aggregate inspection once at the chosen boundary, not for every source row. No new role or universal gate.

| Gate | Required |
| --- | --- |
| Baseline | Freeze applicable source-linked effects, exclusions and dependencies/meaningful branches independently of candidate, in existing receipt. |
| Reuse | Best direct/composed route first; construct residual only if required effect missing or distinct composition benefit evidenced. Compare [composition alternatives](../COMPOSITION.md#프리셋-보존-판단--조합-자체의-가치) and existing structural-reconciliation. User hypothesis ≠ need evidence; direct calculation/provider when sufficient. |
| Preservation | Every applicable effect, composed behavior and exclusion has valid scoped evidence; grounded nonduplication/reuse decision. Justify intentional changes separately. |
| Paired proof | Frozen `required_effects` → [skill-parity](../tools/verify/SKILL_PARITY.md); coverage PASS AND parity PASS for reasoning/composition, with actual independent ADF-owned route. Deterministic scoped equivalence may satisfy only its own executable obligation without duplicate agent run. |
| Limitation | Interpreter cannot discover missing effects or certify structural value; retain source review/comparison rationale. Missing proof → UNKNOWN; observed loss → FAIL; gain separate. |
| Admission | Reference/defer/reject may close review, not reproduction. Unproven need → unadmitted candidate; retain/withdraw under existing lifecycle. For a new recorded absorption claim invoke verify.intake-admission on the selected registry evidence; non-PASS blocks recording it as absorbed. |

No global completion engine, extra registry or atom/preset quota.

## Bounded consecutive intake

| State | Next effect |
| --- | --- |
| Before first change | Establish authorized slices, checkable exit and resource boundary. |
| Scope too broad | Missing [Project Entry](project-entry.md) effects only. |
| Coverage | Pinned inventory + exact-slice dispositions → [subject-map](../atoms/subject-observation.md#analyzesubject-map-金). Reviewed ≠ parity. Report review coverage separately from preservation, failures, residuals and admission; no fake completion %. |
| Revision changed | Reassess affected slices/evidence; no silent carryover or second map. |
| PARTIAL, slice unspecified | Choose concrete unreviewed inventory entry. |
| Source/scope chosen | Preflight once per distinct request or deliberate reopen, not per internal effect. |
| Before next unit | Name unresolved source-linked effect, owner, disposition and discriminating acceptance; include meaningful peripheral effects. Provider-only expansion returns to the distillation boundary above. |
| Distinct effect unverified | Preserve candidate/blocked contract + missing proof, not redundant. |
| Repair candidate | Only to discharge named proof; unrelated derivative improvement → separate mission. |
| Unit returned | Verify/checkpoint supported scope; continue reversible in-scope work without new user turn. Defer blocked slice; independent work may continue. Safe repair/reuse/discard via Feedback. No weaker predicate. |
| All effects dispositioned | Stop source exploration. Return unresolved proof/admission separately. |
| Exit | Agreed predicate, exhausted budget, genuine dead end or consequential decision/authority boundary → closeout checkpoint below (landed, regressions, discarded/deferred, pending). |

Host limits apply. No wake loop, scheduler, persistent agent, mandatory ledger or new tool. [Bounded trial](../experiments/045-tzaim-bounded-intake-run.md): coordinator-driven run, not independent selection or automatic orchestration.

## Closeout checkpoint (conditional Cacher handoff)

At a material intake return, pause, or handoff, classify `intake_closeout_checkpoint_needed` in the existing [conditional route](skill-taster-route.json): yes when new/changed review, candidate, admission or pending state needs durable continuity and its current owner receipt is missing or stale; no for an unchanged, already current receipt or a read-only lookup with no new state; unknown when receipt identity or write outcome is unobserved. Select [Cacher](context-handoff.md) automatically on yes, without a separate user request, before reporting closeout complete. Classify the Critic condition independently; a settled owner decision does not suppress the checkpoint. Batch at the material boundary, not for every effect. Unknown → reobserve or return partial with checkpoint pending, not silent closure.

Taster remains the source-intake index/admission owner; pass the already prepared exact source/slice, disposition, current revision, receipt/index target, proof/pending pointers and authorized update to Cacher's direct record path at that owner. Do not trigger project discovery or context reconstruction merely to save known results. Apply the aggregate inspection verdict before forming a final complete receipt; a pending verdict may be checkpointed explicitly as pending. For newly reviewed exact scope, update the existing source disposition without implying admission; append distilled history only after its existing proof passes. For unfinished work retain exact pending scope, target/revision, run ID and next effect. Read back the authorized existing record and report actual persistence or the blocker. If already current, reuse it without another write. No second catalog, extra commit requirement, automatic push, or blanket Cacher invocation on other tasks. The selector connects candidate effects; host execution and observed persistence remain separate.

## Minimal receipt

In the existing intake evidence record (not a second catalog), keep source revision/slice, each meaningful effect mapped to its owner and disposition, the actual composed invocation, comparison results, intentional differences, unresolved effects and exact evidence pointers, and the canonical preset link or reason no preset is warranted. For substantial improvements record cost observations when available; do not claim token savings from shorter prose alone. A useful discovery changes the existing owner through a bounded verified delta, not a parallel workflow.

## First reuse case

[Scanner report distillation](../experiments/003-scanner-report-distillation.md): existing report normalization, severity predicate, approved-scope check and CLI compose the source report gate; the upstream oracle and port fixtures establish scoped parity. No additional atomic capability was needed on re-entry. This is a tested concrete tool path, not evidence of autonomous preset selection or general skill-generation quality.
