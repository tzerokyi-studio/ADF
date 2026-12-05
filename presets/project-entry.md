# Project entry (木) — preset.project-entry

| Key | Value |
| --- | --- |
| Trigger | Unfamiliar/broad subject blocks next effect; dependent children need coordination; read-only structure/coverage question. |
| Skip | Known effect/map → direct atom/molecule; one missing effect → that effect only. |
| Input | Parent mission, subject, valid evidence, permitted scope. |
| Return | Missing scoped observations/map; proposed next path if needed/requested; unresolved conditions. |
| Authority | Read-only observations and planning; route edits, approvals and intake decisions to the parent mission. |

Conditional routes: [project-entry.json](project-entry.json) → [structural path](../tools/analyze/structural_path.py). Explicit missing conditions select existing capability IDs; unresolved classification stays UNKNOWN. Selection is not authority.

Example: "Which component owns this behavior?" → execution-path → return answer when path evidence suffices.

| Intent | Route |
| --- | --- |
| Missing observations only | Select missing rows above; return once sufficient. |
| A prior decision, tool or environment is missing and materially affects the next effect | `continuity_needed` → existing Cacher; sufficient current context or an isolated raw lookup → direct. |
| Reusable capability intake, composition, compliance or cleanup | Select the matching [lifecycle entry](../ADF.md#reusable-capability-work); known local owner/direct route first. |
| Long planning effort has unresolved decision scope | Keep the parent destination fixed; distinguish in-scope questions not yet specifiable, sharp questions with unmet prerequisites, settled decisions and exclusions. Link existing decision owners rather than copying them; refine only newly clarified or invalidated branches. A decision map is not an execution grant or delivery plan. Stop at the agreed planning deliverable; skip mapping when the path is clear. |
| Closed internal API retirement | [Retirement branch](internal-api-retirement.md), if entry conditions hold. |

Parent owns execution/acceptance. Route ordinary migration/architecture audits by their needed observation effects.

Reuse existing atoms and molecules, host tools, mission state and permissions; enter only when a missing effect matches. [Manual cross-mission application](../experiments/061-ecc-macro-entry-distillation.md#cross-mission-ownership-correction); opt-in candidate pending independent routing trial.
