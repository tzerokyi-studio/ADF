# Authorized local Git changes (火) — candidate

Use only in an exclusive, trusted worktree at its actual root, with project
policy, effect authority and exact approved current branch/HEAD. The
caller must establish exclusive mutation access (including other
worktrees/refs), valid current evidence and trusted Git configuration.
Actual hooks, filters and signing remain owner-controlled; no sandbox,
remote mutation or global write authority. Submodule, hidden/unmerged index and partial clone scopes are excluded. An active operation is excluded except a separately authorized resolved single-parent MERGE_HEAD matching the explicit merge target for commit.

Common prefix: `python3 tools/transform/git_change.py --repo /trusted/checkout --branch refs/heads/work --expected EXACT_HEAD`

| Atom | Subcommand | Boundary |
| --- | --- | --- |
| transform.git-stage | stage --paths FILE ... | Stage selected exact files only; inspect index changes. |
| transform.git-unstage | unstage --paths FILE ... | Restore only selected staged index paths from HEAD; no worktree reset. |
| transform.git-commit | commit --paths FILE ... --message MESSAGE | Entire staged change must equal approved paths; optional --merge-target EXACT_SHA for an explicitly authorized resolved merge; read back parents and tree. |
| transform.git-create-branch | create-branch --new-branch refs/heads/new --target EXACT_SHA | Native create-only ref update, no overwrite. |
| transform.git-switch | switch --new-branch refs/heads/new --target EXACT_SHA | Clean worktree, pinned existing local branch, no overwrite of ignored files. |
| transform.git-merge-commit | merge-commit --target EXACT_SHA | Explicit divergent merge, clean exclusive integration worktree including no ignored files; native conflict preview, then verify exact two parents and tree. |
| transform.git-merge-ff | merge-ff --target EXACT_SHA | Clean worktree; already-contained target returns unchanged HEAD; otherwise verified forward ancestry. Explicit FF/commit/non-squash flags override branch merge options. |

Exit 0 reports observed scoped result, not project acceptance. Exit 3
means reobserve actual state before any retry: a native command or hook
may have changed it before failure. No automatic destructive rollback,
force, reset-hard, broad stage-all or dirty checkout. Divergent merge uses its separately scoped owner above.
Use existing [advance-ref](ADVANCE_REF.md) for its bare-repository scope.
Use the actual owner/native Git path for separately authorized complex
merges, conflicts and other mutations. A readback is not an atomic
exclusive-worktree lease; create-only ref update uses Git's atomic old
zero check. All read/write effects remain subject to
[mission permission](../../MISSION.md#permission-lifecycle-p6).
Source scope and evidence: [intake](../../experiments/git-mcp-intake.md).

Divergent merge preview uses native `git merge-tree --write-tree` (Git must support the option; objects may be written under the authorized Git scope). A conflict returns observed paths without changing branch/index/worktree; it is not successful integration. Actual clean merge checks the native preview tree and both parents. No ignored files are allowed in this narrower integration checkout; existing ignored files and complex source rollback remain native-owner boundaries. Unexpected post-write failure requires actual observation, no automatic reset. An already-resolved merge can be committed only with exact MERGE_HEAD, exact staged paths and no pending autostash; octopus merges excluded.
