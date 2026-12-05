# Spec scope (木) — preset.spec-scope

**Trigger:** an authorized specification request bundles several independently verifiable capabilities with distinct responsibilities, data, reviewers or consumers, or the owner requires a module map before approving scope. Skip for an already clear single-capability mission. **Inputs:** actual brief, approved scope and existing project conventions. **Return:** a reviewable proposed capability map, direct dependencies, independent acceptance conditions, unresolved decisions and approval boundary; or the already sufficient existing scope.

| Role | Connection |
| --- | --- |
| 水 | Read the relevant brief, existing specs and project rules. Distinguish required outcomes, proposed ideas, implementation constraints and owner decisions. |
| 金 | Separate independently testable capabilities only where useful. Give stable module identities, responsibilities, owner/reviewer if established, acceptance conditions and direct dependency edges. Keep interface contracts at their owner. Surface unresolved requirements rather than guessing. |
| 金/土 | Compare the map against each material requirement and dependency in the source brief. A topological order proves neither that every dependency is present nor that the modules are the right semantic cuts. [Batch planning](../tools/analyze/BATCH_PLAN.md) checks ordering on already declared units when needed. Do not invent estimates or complete resource footprints. A valid graph does not establish runtime independence or authorization. If a cycle exists, investigate a misplaced boundary or dependency direction before assuming two capabilities must merge. |
| 火/土 | Produce only the authorized proposal using the existing specification format. If the owner or request requires map/spec approval, stop at that boundary and request the relevant decision; do not advance to implementation on a successful graph check or an unapproved proposal. No additional approval gate when already authorized and unnecessary. |
| 木 | Once approved, use the existing mission definition and dependency-ordered implementation/verification paths. Preserve the approved version boundary, defer unapproved scope growth and return to the parent. A proposed map is not a capability registry. |

Reuse ADF mission, composition, acceptance and authorization rules. No second planner, universal approval workflow, new document format, runtime or mandatory preliminary stage. A claim that a map covers all requirements needs semantic evidence; an independently correct graph shape is insufficient.

**Scoped proof:** [distillation 026](../experiments/028-spec-scope-distillation.md). Run `python3 experiments/fixtures/spec_scope_probe.py`; supply ADF_ADDY_PORTAL_BRIEF pointing at the exact reviewed upstream fixture to reproduce the opt-in manual map case. Existing batch-plan CLI is invoked. No independent agent trial or semantic requirement extraction engine.
