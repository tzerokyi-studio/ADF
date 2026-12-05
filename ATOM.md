# Atom — reusable effect and composition contract

Candidate semantic contract; use existing implementations.

<a name="1-본질"></a>

## 1. Units

| Key | Value |
| --- | --- |
| Mission | Intended state and boundary |
| Quark | Owner-bound, independently referenceable data unit: fact, syntax example, schema, record or evidence; no execution effect. |
| Atom | Independently meaningful, observable, reusable effect; choose command granularity by effect. |
| Molecule | Stable composition of compatible effects, exposed through the same input/entry/effect/return interface |
| Branch | Dependency-connected partial path |
| Preset | Reusable conditional execution path with applicability |
| Playbook | Actual path composed for this mission |

State includes artifacts, knowledge, measurements, evidence and external systems. A Quark retains its existing owner, scope, identity and freshness requirements; atoms, molecules, presets and Cacher reference only the needed data. Examples: [capability registration](capabilities.json), [inherited obligations](tools/verify/inherited_obligations.json), [source intake](experiments/source-intake.json), [UI tokens](packages/tzaim/design/tokens.json). Format may be JSON, database, source declarations or authoritative Markdown. Granularity: independently useful value/record or inseparable fact set, selected by its actual consumer; a storage file or inventory is not automatically one logical unit. Keep concrete syntax examples and facts; separate conditional decisions/effects and audit-only provenance. Exact references and scoped retrieval take precedence over bulk loading; reuse an existing owner and selector or a small directly addressable file. Missing selector → residual, not a new registry by default. Deterministic rules become structured inputs to their actual consumer; unresolved semantic judgment remains a narrow contract. Quark is a data category, not a storage engine, execution stage, role or permission grant. Branch = execution path; Git branch = version-control ref. Keep units at useful effect boundaries. Quark, Atom, Molecule and Preset are the reusable unit categories. Mission, Branch and Playbook describe execution context and paths, not additional reusable unit categories. A graph node is a generic graph vertex, not an ADF unit category. Storage follows the canonical owner; `atoms/` houses standalone reasoning atoms without a more specific owner, not every atom in ADF.

<a name="2-최소-의미-후보"></a>

## 2. Atom contract

| Key | Value | Example |
| --- | --- | --- |
| Input | Required subject/state/arguments | Label, 14px |
| Entry | Actual prerequisites and authority | Bound target, allowed edit |
| Effect | Intended change or observation | Set size |
| Return | Actual output/error/state/evidence | Diff or error |

Record intended effect and observed result separately; evaluate mission acceptance from all required conditions. Apply [mission permission](MISSION.md#권한의-부여차용반납-p6-실험) before direct/indirect effects; authority comes from applicable owner grants and host policy.

```mermaid
flowchart LR
    A[Git change observer] -->|Immutable typed observation| B[Rust obligation gate]
    B --> C[Scoped verdict]
```

Real composition example: [typed AOS handoff](tools/verify/GIT_DELTA.md#typed-in-process-handoff-aos-bus-candidate). Use existing types/functions rather than LLM rewriting fixed transfers. Preserve external JSON, permission, policy and evidence ownership. AOS bus ≠ scheduler/shared board. Generalize only demonstrated duplicate work or gap; no separate approval atom.

<a name="분자-molecule--합성-노드의-비유"></a>

### Molecule

| Key | Value |
| --- | --- |
| Entry | Two or more compatible atoms or molecules with stable input/output handoffs |
| Interface | Shared effect interface: input, entry, effect, return |
| Ownership | Common effect stays with its canonical owner |
| Connection | Use existing types/functions for settled handoffs |
| Boundary | Preserve authority, required evidence, partial results and failures; reuse valid evidence |
| Variable decisions | Existing Preset |
| Registration | Stable molecule identity and role; optional composition |
| Evaluation | Existing preservation and comparison contracts |

```mermaid
flowchart LR
    I[Input] --> A[Atom A]
    A -->|Typed result| B[Atom B]
    B --> O[Composite return]
```

The typed AOS handoff above is a concrete precedent. Evaluate benefit through existing [composition](COMPOSITION.md) and [verification](VERIFICATION.md) contracts.

<a name="3-실행의-기능적-분류-후보"></a>

## 3. Effect roles

| Key | Value | Example |
| --- | --- | --- |
| 水 Explore | Locate information/state | Find label |
| 金 Analyze | Infer relation/cause | Diagnose build error |
| 火 Transform | Change state | Set property |
| 土 Verify | Judge condition from evidence | Observe render |
| 木 Preset | Reusable conditional connection | Scoped repair |

Select effect roles independently as needed. Measurement/reproduction/report may compose roles; split only when distinct effect warrants it.

<a name="4-branch-preset-木"></a>

## 4. Preset (木)

- Trigger + applicable obligations → reuse; otherwise compose missing effects.
- Known inputs and valid evidence → skip redundant effects; preserve required gates.
- Choose a linear or conditional branch when applicable.
- Examples (illustrative): locate → change → render; failure evidence → cause → repair → verify; baseline → change → compare.
- First named preset: [Skill Taster](presets/skill-taster.md). Registration/evidence: [CAPABILITIES](CAPABILITIES.md).

<a name="시각-표현-합의된-방향-구체-색상은-후보"></a>

### Visual notation

| Role | Symbol | Color candidate |
| --- | --- | --- |
| Explore | 水 | #3987CC |
| Analyze | 金 | #9298A1 |
| Transform | 火 | #D96645 |
| Verify | 土 | #B58B39 |
| Preset | 木 | #45966B |

Use role color for effect type and explicit status labels for verdicts; visual notation is optional. Five-element analogy supplies role symbols.

<a name="feature-map과-실행-경로의-분리-합의"></a>

### Feature Map versus execution

| Key | Value |
| --- | --- |
| Map | Derived registrations + confirmed relationships |
| Use | Architecture, duplication/gap audit, migration |
| Execution | Known atom or molecule directly; unknown → narrow lookup |
| Exclusion | Derive optional map from canonical registrations; establish proof and authority at their owners |

Generate only on demonstrated need.

<a name="5-실패-및-조립의-경계"></a>

## 5. Connection and failure

Actual upstream return must satisfy downstream input/entry. Reuse [valid evidence](VERIFICATION.md). Failure/unknown → actual state and evidence to [Feedback](FEEDBACK.md); parent decides retry, repair, recompose or stop.

<a name="6-지금-확정하지-않을-것"></a>

## 6. Open decisions

Graph format, engine, ID format, scheduler, cache, tool protocol, error taxonomy, model/language remain open. Actual minimality, routing and composition cost require evaluation.
