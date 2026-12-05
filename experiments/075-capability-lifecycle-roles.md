# Capability lifecycle roles — bounded design proposal

Base: 7f427324699ef1fe4556da67fda1d27862d26ecd. Owner requests Taster (intake), Cooker (composition),
Inspector (compliance) and Disher (safe cleanup). This is an authorized
candidate contract split, not a new execution architecture.

Existing owner comparison:
- Taster's source-linked composition retention overlaps Cooker; delegate
  new reusable assembly, keep source parity/disposition/admission in Taster.
- COMPOSITION, NODE, INTEGRATION already own connection and admission rules;
  Cooker references them rather than replacing or copying them.
- Inspector is the display name of existing preset.skill-compliance.
  Preserve ID/path because consumer migration is not required by a name change.
- Structural reconciliation and internal-api-retirement already cover
  overlap analysis and closed API retirement. Disher is a candidate for the
  wider capability-entry cleanup path with semantic/consumer proof and safe
  disposition. Direct existing routes bypass it. If comparative evidence
  shows no distinct benefit, reuse the existing route rather than promote it.
- No mandatory Taster → Cooker → Inspector → Disher pipeline. The parent
  invokes only the unmet effect; no preset has independent delete authority.

Design-level counterexamples: known direct owner correction (no new preset);
distinct recurring assembly (Cooker candidate); necessary failed obligation
(repair, not delete); equivalent replacement but unknown consumer (defer);
verified and authorized replacement with closed consumers (retire via owner).
Manual reasoning only; independent agent comparison, actual cleanup and
natural routing remain UNKNOWN. No existing capability deleted or admitted.

## Cacher — continuation composition

Base e2fc7aab7171c9a30684f890bc6ccbd2796bed14. Owner selects Cacher for shared task continuity. Cooker disposition: **strengthen existing preset.context-handoff**, not a new capability ID, since recall, compaction, checkpoint and live reconciliation already share the same input/return boundary. Preserve original contract and historical proof; make resume/status entry and mutable freshness explicit. Reuse Git observation, subject-map/change-impact, existing evidence and mission-path only for missing effects. No new atom, store, watcher or permission.

Manual discriminators: same HEAD with a changed CI verdict → reobserve mutable status; candidate PASS but main not delivered → keep distinct target; absent agent handoff → uncommitted work UNKNOWN; known sufficient context → direct; read-only status → no job or edit; unknown scope → no fabricated percentage. Existing [recall fixture](fixtures/current_context_probe.py) covers historical revert, dirty worktree, divergent branch and missing ref; its historical proof is not a new independent Cacher trial. Independent routing, actual cost and scheduled monitoring remain unverified.
