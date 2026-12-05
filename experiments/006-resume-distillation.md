# Distillation 005 — resume remaining verified units (Skill Taster)

Source: cursor/plugins, pinned revision b7b93c36be9bcc36a74db438e0fd385d660bc559.

| Source file under pstack/ | Effect / disposition |
| --- | --- |
| skills/poteto-mode/playbooks/session-pickup.md (fcde2b226265e3597b9ca8681864aa7e0868e464) | Fuse done-vs-pending selection into existing batch-plan. Reuse current ADF continuity, Git observation and evidence policies. Transcript recovery and agent routing are not implemented here. |
| skills/poteto-mode/playbooks/pause-safely.md (9d1c5f8303976fff40de099f7f28185909430c11) | Preserve actual resume evidence in existing mission state. No automatic WIP commit, push, cancellation, or new storage mechanism; authorization and safe stopping stay with the parent. |
| skills/poteto-mode/playbooks/autonomous-run.md (853f9ecad2531610c4df1d8caf3621cb29240d6d) | Reuse fixed acceptance and existing feedback loop; implement only filtering of fulfilled read-only units. No watcher or unattended execution. |
| skills/poteto-mode/playbooks/hillclimb.md (dbcff8f923eab39976bb2e34b89b328d4385e825) | Separate measurable experiment acceptance from resume; retain for subsequent metric/regression distillation. No implementation in this batch. |
| skills/principle-attack-the-premise/SKILL.md (5ee25b02e701ca3e304122248a412d2372ab097c) | Existing feedback policy covers repeated failed assumptions; direct premise test and repeated-failure grouping remain pending executable extraction. |
| skills/principle-make-operations-idempotent/SKILL.md (7c61fe4b203bfae1de7db570af4c57fd0ba0a3d3) | Apply read-only repeatability; test same input and no mutation. Crash-safe state-changing operations and durable atomic writes not implemented. |

Six source files reviewed, one existing analysis node extended, no new active capability or kernel instruction. Semantic plan digest deliberately binds the complete ordered plan, so any semantic plan change conservatively invalidates all associated receipts; time budget/estimates do not change it. This is narrower than ADF's potential dependency-specific evidence reuse and does not bypass Rust or other mandatory fresh gates. Do not treat it as complete source-playbook parity.

## Evidence

Python 3.13.5: eight existing batch tests plus six new resume tests, 14/14 passed in 4.070s. New cases cover partially finished plan with UNKNOWN, all complete, changed scope/snapshot/acceptance, time estimate changes, conflicting receipts, unmet dependencies, mandatory reruns, rejected write or incomplete footprint, malformed evidence, repeatability and real CLI exit.

Practical replay: twelve Python verification files from the base tree matched their Git blob hashes. The existing report suite ran once (6/6, 3.504s), its actual success was recorded by the coordinator in the local receipt, and a fresh CLI invocation returned only the pending Rust suite. The latter then ran once (10/10, 4.120s); a final plan returned NO_PENDING. The source-set digest was recomputed and matched. This was a controlled local fixture, not an actual process crash, a full environment fingerprint, a new CI run or proof of cross-session host integration. Source authenticity and scope were supplied by the coordinator. No actual timeout was induced; UNKNOWN timeout handling is a unit test.

Exact tested blobs: batch_plan.py ac7267cd2774fc072466d1593e94b68a07a077a4; test_batch_plan.py a0c7e6320aa00fe5cd37f7e8ecf83f4daa6c5173. No new dependency, scheduler, storage, or always-loaded natural language. Remaining: authentic host collection and required invocation, dependency-level cross-revision evidence reuse, state-changing reconciliation and controlled agent experiments.
