# transform.advance-ref — bounded idempotent Git ref advance

Opt-in candidate for an already authorized change to one existing branch in an isolated local bare repository. This is a state-changing operation, not a verification gate. Run from ADF root:

```sh
python3 -m tools.transform.advance_ref --repo /trusted/isolated.git --ref refs/heads/intake --expected <old-commit> --desired <new-commit>
```

The stable intent is the repository, exact branch, expected commit and desired commit, not a new retry ID. Reuse the same tuple after a lost response. Reuse git_delta.validate_range to require exact existing commits and a fast-forward relationship. Git's native update-ref with expected old value performs atomic compare-and-swap; no separate claim store. Observe the ref before and after an attempted write.

- AT_TARGET (0): desired commit observed, either already present or after the attempted change. This is a state observation, not proof of who applied it.
- CONFLICT (2): a different current state is observed; never overwrite it or automatically rebase/retry.
- UNKNOWN (3): supported state or completion cannot be established; reobserve before deciding what to do. A lock error must not authorize deleting someone else's lock.

Only existing direct branch refs, local bare repositories without linked worktrees, trusted Git configuration/environment, and cooperative fast-forward writers are supported. No create/delete, forced updates, checkout modification, remote push, merge, hook side-effect deduplication, or authorization bypass. Caller owns actual permission, checks, exclusive repository topology (no simultaneous worktree or symbolic-ref changes), and all consumer gates; observing a ref is not a permanent lease or a product PASS. This narrow reconciliation has no durable request ledger, key-retention/response cache, external-effect exactly-once guarantee or power-loss/crash-at-every-point proof. If an operation has external side effects beyond the ref itself, use its actual owner's transactional or reconciliation protocol.

Test: `python3 -m unittest discover -s tools/transform -p test_advance_ref.py -v`. See [distillation 010](../../experiments/011-idempotent-ref-distillation.md).
