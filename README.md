# ADF — Agentic Development Framework

State gap → required effects → observed evidence. A language-neutral, experimental framework that runs through existing agent tools.

<a name="시작"></a>

## Start

[Resolve/pin ADF](INTEGRATION.md#entry-and-resolution) → [ADF.md](ADF.md) + project policy ([AGENTS.md](AGENTS.md) for self-development).

<a name="설계"></a>

## Contract index

| Need | Owner |
| --- | --- |
| Execution loop | [ADF](ADF.md) |
| Goal, boundary, progress | [Mission](MISSION.md) |
| Effect, input, output | [Atom](ATOM.md) |
| Dependencies, path | [Composition](COMPOSITION.md) |
| Evidence, gates | [Verification](VERIFICATION.md) |
| Recovery, resume | [Feedback](FEEDBACK.md) |
| Entry, provider, admission | [Integration](INTEGRATION.md) |
| Find an ability | [Capability Quark](capabilities.json) · [on-demand map](CAPABILITIES.md) |
| Reusable capability lifecycle | [ADF entry](ADF.md#reusable-capability-work) |
| Rationale, roadmap | [Design](DESIGN.md) |

Read only applicable owners; known capabilities enter directly.

## Example

```mermaid
flowchart LR
    A[Label: 16px] --> B[Change to 14px]
    B --> C[Observe render + required gates]
    C --> D[Return when accepted]
```

Illustrative execution path.

<a name="저장소"></a>

## Repository

| Path | Purpose |
| --- | --- |
| presets/ | Reusable conditional connections |
| tools/ | Tools and tests |
| packages/ | Specialist contracts and implementations |
| experiments/ | Evidence, fixtures and intake records |

[Tzaim](packages/tzaim/README.md): UI. [Rustify](packages/rustify/README.md): translation and behavior verification. Both scoped internal candidates; existing consumer pins remain until verified migration.

<a name="상태와-증거"></a>

## Status

- Kernel v0.6 experimental; independent agent trials, planning comparisons, general runtime and complete consumer migration pending.
- Intake state: [source-intake.json](experiments/source-intake.json), read by [Skill Taster](presets/skill-taster.md).
- [Source review history](experiments/SOURCE_COVERAGE.md): 85/85 sources contacted. Behavior parity and admission require their own evidence.
