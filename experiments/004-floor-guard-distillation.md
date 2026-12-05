# Distillation 003 — Floor Guard (Skill Taster)

Source: Addy `e997ac5b9a74eab332d5e9793bb38a38c8cfdd74`, floor-guard.md blob `431bd6e848ced077336801d1bd954f32447ef59b` and floor-guard-reference-test.js blob `9868294dfe07637c7ee5109e40bf5716479163b5`. MIT notice already retained.

| Effect | Owner / disposition |
| --- | --- |
| Rooted Git access, exact base and head, index safety, path delta | Reuse and fuse in git_delta.py; no second Git observer |
| Net working tree including tracked, staged and nonignored untracked text, deletion and line positions | Missing effect; extend git_delta.py with worktree_delta, separate from clean commit observation |
| Suppression, stub, skip and test removal detection | New heuristic floor_guard.inspect; preserve source behavior, extend common Rust forms |
| Rule and numeric threshold weakening, new exceptions | Same floor guard, threshold_change and thresholds are independently callable predicates |
| Verdict and redacted locations | Compose through floor_guard CLI; no new router or kernel text |

The source guard concerns a weakening heuristic; it is not equivalent to counted migration findings or the absolute severity report gate. Existing verification remains unchanged. No source runtime dependency is imported. Output and ADF exit mapping intentionally differ, and the base must be an exact approved ancestor.

Actual composed path: `floor_guard.py --repo <checkout> --base <commit>` calls worktree_delta, inspect and threshold_change. Local Python 3.13.5/Git 2.47.3: eight new unittest methods passed, including 32 upstream expected cases (8 code, 17 constraints, 5 hunk/subdirectory, 2 unavailable Git cases), adapted to real temporary Git repositories; added Rust, redaction, repeatability, unsupported inputs, clean commit versus dirty-worktree boundaries and CLI checks. Upstream JS was not independently executed in this batch: this is expected-fixture reproduction, not a direct differential oracle or full semantic equivalence. All 42 pre-existing methods passed in suite slices (7 Git, 10 counted regression, 9 GitHub job, 6 scanner report, 10 Rust gate). The single full-suite attempt exceeded the command timeout; subsequent per-suite runs completed. Total 50/50 methods across completed runs. No live consumer wiring, token-cost comparison or automatic approval.

Tested blobs: git_delta.py `648ab02c6748c320ca0ae118aa2e3f392f158869`, floor_guard.py `4482d4b25e05d9263f71bc0d43d2a622cb2eeea6`, test_floor_guard.py `2372ec8ddde3177665dbd52316dd76de66a72752`.

Limitations: text-only net worktree observation, not index-only evidence, atomic snapshot or full semantic policy verification. Heuristic matching can produce false positives and miss real weakening. Unsupported observations block; never substitute this for existing committed checks. Further structured quality-policy ratchets and broader formal-verifier maintenance remain distinct possible intake slices.
