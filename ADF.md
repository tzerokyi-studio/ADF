# ADF — Agent execution kernel v0.6 (experimental)

## Entry — read this first

Resolve [approved pin](INTEGRATION.md#entry-and-resolution) once + applicable project AGENTS.md. **The links below are conditional references, not startup reads.** Keep the mission and resolved owner across turns; reenter only for changed scope, policy, revision or missing effect.

## Mission and state

[Mission](MISSION.md#3-mission-fields): subject · current · intent · boundary · acceptance. Clear request → use current context; no extra records, plan or interview required.

## Advance unmet conditions

1. Known sufficient outcome → direct owner (whole required lifecycle).
2. Perform authorized next effect; observe result and applicable obligations.
3. Continue only unmet conditions; accepted → return. Real blocker → recover smallest missing effect or return affected partial.

No routine discovery, classification survey, Critic, Inspector, Cacher or recovery. Never load a full registry, index or unrelated owner/history into model context. Reuse valid evidence; no repeat checks while evidence remains valid (mandatory rechecks still apply). Mandatory authority, mutation prerequisites and closure gates remain binding. Required UNKNOWN cannot pass; inapplicable is no. Use existing adapters or scoped equivalent actual tools; report material transitions only.

| Only when needed | Owner |
| --- | --- |
| Missing path | [Composition](COMPOSITION.md#state-centered-composition-v06) · [Project Entry](presets/project-entry.md) |
| Applicable gates | [Obligations](tools/verify/inherited_obligations.json) · [mission gate](tools/verify/mission_gate.py) · [connections](tools/analyze/structural_path.py) |
| Authority unresolved | [Permission](MISSION.md#permission-lifecycle-p6) |
| Evidence uncertain | [Validity](VERIFICATION.md#4-evidence-identity-and-reuse) |
| Actual blocker | [Feedback](FEEDBACK.md#4-recovery-loop) · [provider recovery](VERIFICATION.md#verification-provider-selection-and-recovery) |
| Scope/stop unresolved | [State](MISSION.md#state-progress-and-closure-p6) |

## Reusable capability work

Known effect → direct link; only unknown effect needs lookup.

| Need | Owner / selector |
| --- | --- |
| PR merge / 머지해 | [MergeShot](tools/verify/GITHUB_QUERY.md#mergeshot-molecule) · `--id transform.github-pr-delivery:merge-shot` (CI → merge → target readback → source retirement; explicit cleanup exclusion or read/create only → direct atom) |
| Missing context / record | [Cacher](presets/context-handoff.md) · `--intent resume` (known record + payload → direct record; sufficient context → skip) |
| Intake | [Taster](presets/skill-taster.md) · `--intent distill` |
| Critique | [Critic](presets/critic.md) · `--intent critique` |
| Reusable assembly | [Cooker](presets/cooker.md) · `--intent compose-reusable` |
| Compliance / retirement | [Inspector](presets/skill-compliance.md) · `--intent inspect-compliance` / [Disher](presets/disher.md) · `--intent retire` |
| Interview / unresolved intent | [Bartender](presets/intent-clarification.md) · `--id preset.intent-clarification` |
| Missing structure | Project Entry · `--intent discover-structure` |

`python3 tools/analyze/capability_lookup.py`: known ID → `--id <id>`; otherwise `--browse` → domain → role → effect (role-first if domain unclear). Unresolved conditional preset → `--conditions` / `--facts <facts.json>`. Load only selected owner/section. Known sufficient path bypasses lookup. [Quark manifest](capabilities.json) is domain navigation only; load a selected domain or exact ID, never the machine locator or all shards into model context; [map](CAPABILITIES.md) / `--kernel` are inspection only. [Admission](INTEGRATION.md#capability-admission-and-lifecycle-experimental) / optional [Eureka](presets/eureka.md) only on their triggers.

## Continuity

[Return](MISSION.md#specification-lifetime-and-return) · [Resume](FEEDBACK.md#5-resume-and-incremental-verification). Retain settled decisions; do not reload them.

## Reusable units

[Units](ATOM.md#1-units) · [Provider](INTEGRATION.md#call-and-return). Only for relevant design/invocation questions. Independent activation and cost comparison remain open.
