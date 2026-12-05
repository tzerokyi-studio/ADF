# Distillation 002 — report threshold and scope (2026-11-27)

Two source files fully distilled in this batch, six additional files reviewed for the next relevant slice. File count is not capability count. This research record is loaded on demand only.

## Distilled atoms

Pinned Addy revision `e997ac5b9a74eab332d5e9793bb38a38c8cfdd74`:
- `skills/constraint-driven-development/scripts/quality-gate.mjs` (blob `33b33a728150b71a6ceccecfde09a59fc139d719`): extract scanner-specific report normalization and absolute severity predicate. Not equivalent to existing Tzaim counted regression (identity/multiplicity delta versus absolute severity).
- `scripts/quality-gate-test.js` (blob `ce193af2b61f34eb0cf9eb46ac129b911ed52381`): preserve all 36 report fixtures and four invocation-error scenarios, map exit 1/2 to ADF FAIL/UNKNOWN exit 2/3. Additional tests for target mismatch, unsuccessful scanner, invalid target list, strict HTTP(S) URL shape, redacted output and repeatability. No new JS runtime dependency.

Actual code: `tools/verify/report_gate.py`, `test_report_gate.py`, one capability entry and conditional contract. No kernel instructions added. Existing tools unchanged; no duplicate removed because their contracts differ.

## Reproduction evidence

- Existing tools/verify suite at base `921d66c53cc8f3a82a33933cc622e6736cb3d949`: 36/36 methods passed locally before this addition.
- New suite: six unittest methods passed (36 report cases, four invocation errors, added coverage cases, three real process exit checks). Python 3.13.5. First two per-case subprocess attempts exceeded container time limits; final suite tests the same CLI main with real temporary files in-process for the exhaustive cases and retains separate process tests of all three exit codes.
- The exact original JS blob was reconstructed and hash-checked, then run against all 36 report fixtures in Node 22.16.0 VM with only a fixture-backed fs import, stub process/console and bounded evaluation. 36/36 original decisions matched the port's passing expected cases. The VM oracle was a local test, not an installed runtime. Invocation cases reproduced by the port; not separately run through the upstream VM.
- Exact tested port blobs: `2d902767308ec27c3c942738afb64dadcc13f3e9`, `db59ec8b8de7017b0c0093f93a3ec126725f0b91`.

Parity is for these fixtures, not all possible JSON inputs. Real Semgrep/axe scanner execution, approved target discovery, report authenticity, and automatic consumer enforcement are not tested. Missing/extra targets deliberately block; caller remains responsible for genuine observations and the scanner/rules scope.

## Reviewed, not yet distilled

Addy same revision: `skills/constraint-driven-development/SKILL.md` (quality policy, phases, ratchet, guard), `skills/constraint-driven-development/references/floor-guard.md` (five types of quality-floor weakening, dirty/staged/untracked observation, regex-driven threshold parsing), `scripts/floor-guard-reference-test.js` (real Git fixtures). Distinct capabilities remain pending. Do not mark Floor Guard complete based on a report threshold adapter; do not bypass dirty-worktree behavior merely because the existing Git observer handles clean committed snapshots.

Pstack `b7b93c36be9bcc36a74db438e0fd385d660bc559`: `skills/maintain-formal-verification-skill/SKILL.md`, `skills/principle-sequence-verifiable-units/SKILL.md`, `skills/principle-make-operations-idempotent/SKILL.md` under `pstack/`. The formal maintenance flow remains pending; sequencing and idempotence were applied to this local test/commit unit, not admitted as separate executable capabilities. (Six reviewed/deferred source files total including all three Addy and all three Pstack files.)

Next: preserve the floor guard's concrete red/green/unknown behaviors and its committed and working-tree coverage explicitly; compare against existing Git observer and counted-regression ownership before adding code. Do not lower the bar or introduce broad always-loaded instructions.

## Skill Taster — first preset reuse replay

At ADF `9a2fcffa45ea3a090ca14af4ca81ac92866cc049`, the new named preset reuses the existing report gate path rather than adding a duplicate node. Effect mapping: report shape/severity extraction → `report_gate.normalize`; approved target and successful scan check plus threshold → `report_gate.assess`; invocation/exit mapping → `report_gate.main`; negative and boundary cases → existing `test_report_gate.py`. The independent upstream reference is the pinned quality-gate.mjs blob `33b33a728150b71a6ceccecfde09a59fc139d719`. Scope mismatch and unsuccessful scanner rejection are intentional stronger requirements. No claims about live scanner execution or other constraint-driven-development effects.

Fresh local replay: exact existing Python source/test blobs matched the base tree (10/10); six report-gate test methods and the 36/36 upstream VM fixture decisions passed. The complete existing tools/verify suite passed 42/42. Node 22.16.0 needs `--experimental-vm-modules` for the historical local comparison script; first invocation without it failed, then the corrected invocation passed. Python 3.13.5. No new executable, dependency, gate, or mandatory kernel text was introduced for preset registration. This validates the reused composition at fixture scope, not an independent autonomous agent run.
