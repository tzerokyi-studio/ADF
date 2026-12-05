# Distillation 010 — idempotent state transition (Skill Taster)

Revisited three already inspected upstream sources for their still-unimplemented state-changing effects:

| Source at immutable revision | Effect / disposition |
| --- | --- |
| [Addy API/interface design](https://github.com/addyosmani/agent-skills/blob/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/skills/api-and-interface-design/SKILL.md) (ce58d72ed0ee6568400f36564c94becfaeede717), idempotency section | Stable operation intent, atomic conditional claim, lost-response distinction. Apply to the exact existing Git ref target. General request-key/payload ledger, retained replay responses, external transaction reconciliation and retention policy remain pending. |
| [Pstack idempotent operations](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/principle-make-operations-idempotent/SKILL.md) (7c61fe4b203bfae1de7db570af4c57fd0ba0a3d3) | Observe actual state before effect, avoid reapplying target, reobserve after errors. Test repeat, lost response and lock conflict. Generic durable file publication and arbitrary crash recovery remain separate effects. |
| [Pstack separate before serializing](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/principle-separate-before-serializing-shared-state/SKILL.md) (6a4c3b876b694097a12003996588f557d2b55d0e) | A single branch is an actual shared-state invariant. Reuse Git's native atomic compare-and-swap instead of inventing a lock or shared history database. Independent branches remain separate. |

Existing read-only batch resume is not a state-changing retry protocol. Existing Git observer owns exact commit/ancestry validation; reuse validate_range unchanged. New bounded transform node uses native Git ref storage rather than creating another datastore. The existing remote GitHub update mechanism is not replaced or connected to this local CLI. No kernel or preset instructions added.

## Evidence

Python 3.13.5, Git 2.47.3. Initial eight unittest methods passed. Refined concurrent tests to permit an observation UNKNOWN during native lock contention and added a real lock-conflict case. Final nine methods passed in 3.872 seconds in temporary local bare repositories: apply and repeat, simulated lost response (native ref already updated), stale intent conflict, non-fast-forward and invalid-ref rejection, four concurrent same-target subprocesses with exactly one observed successful CAS, two concurrent competing candidates with one winner and subsequent loser conflict, actual preexisting lock preserved, missing/symbolic ref rejection, nonbare and linked-worktree rejection. The lock case deliberately creates and removes only the fixture's own lock. No actual process crash or power-loss injection. No full-suite rerun or live production/remote branch mutation by this tool.

Exact tested blobs: advance_ref.py 6f11ca388511fc7d378195d7884dc4caff876e6c; test_advance_ref.py 1c99484e573f4d6eb4034cf997d518b1ec676220; reused git_delta.py 648ab02c6748c320ca0ae118aa2e3f392f158869. The test is a bounded composition, not full API idempotency or autonomous recovery. Caller must preserve authorization and avoid concurrent topology or symbolic-ref changes. No attempt to prove exactly-once external effects.
