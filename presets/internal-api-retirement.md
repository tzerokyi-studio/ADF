# Internal API Retirement (木) — preset.internal-api-retirement

**Trigger:** retire a selected old internal API after a working replacement, with a closed and independently established consumer boundary. Not for public/external APIs, unknown callers, schema/data destruction or independent authorization to delete. **Inputs:** approved base, retirement identity/literals, actual caller inventory and behavior contract, replacement and permitted migration scope. **Return:** remaining references, caller behavior evidence and required gate verdicts.

| Condition / role | Connection |
| --- | --- |
| Baseline and callers not established (水/金) | Use the [conditional route Quark](internal-api-retirement.json) for missing consumer observations or meaningful old-literal checks; establish actual coverage before treating it as closed. Identify actual consumers (including generated/dynamic paths and protocols as relevant), pin the known behavior, and use [verify.legacy-literal](../tools/verify/LEGACY_REFS.md) at base=revision=approved baseline to anchor textual references. Baseline FAIL means the literal is present, not a failed migration. |
| Replacement/callers incomplete (火) | Implement or reuse replacement, migrate callers within scope, then retire the old interface. Keep the behavioral contract; no test deletion to obtain green. |
| Candidate (土) | Run real affected caller behavior checks at the exact candidate; inspect old literal against both pinned Git trees. Preserve unsupported coverage as UNKNOWN and separately check nonliteral consumers. |
| Acceptance (土) | Only the independently established caller boundary, actual replacement parity, required project gates and retirement conditions together support closure. A zero textual count alone does not. |

```sh
python3 tools/verify/legacy_refs.py --repo "$repo" --base "$base" --revision "$candidate" --literal "$retired_literal"
```

Repeat the literal observation only for meaningful distinct literals, not every symbol automatically. FAIL is remaining text; intentional historical references require explicit review rather than hidden exclusions. UNKNOWN means missing baseline or unsupported observation. Public/external migration requires separate adoption evidence and compatibility policy; this recipe cannot close it. For an intentional retirement likely to be accidentally reversed, retain the approved reason, replacement or non-goal, evidence pointer and material reopening condition in the existing decision/maintenance owner. A missing old symbol is not itself a gap to fill; check the applicable retirement decision before reintroducing it. No separate tombstone registry or permanent prohibition on an authorized revised decision.

**Proof / reproduction:** [migration distillation](../experiments/009-legacy-migration-distillation.md); test_actual_migrate_before_delete in test_legacy_refs.py demonstrates real broken and corrected callers plus pinned literal inspection. [Fresh replay](../experiments/012-preset-restoration.md). Candidate; no universal semantic inventory or automatic migration.
