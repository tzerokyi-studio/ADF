# GitHub query provider routes — scoped reference

These routes use a host's already-authorized GitHub API/connector, or
its installed GitHub MCP provider. No required server installation,
token store, API wrapper, new tool identity or automatic authority.
Pin the repository, selected ref/SHA, and scope. Return the actual
provider fields, observation time and coverage boundary; unavailable
provider or missing pages remain UNKNOWN.

| Required effect | Existing provider operation |
| --- | --- |
| Commit history | Resolve selected ref, list_commits by exact SHA; bounded page, fields sha/parents/author/commit dates/message; fetch individual commit metadata only when changed files requested |
| Branch inventory | list_branches (page/perPage); distinguish moving refs from pinned commits |
| Commit detail | get_commit with stats by default; full_patch only when necessary, respect pagination |
| Repository files/tree | get_file_contents by SHA; get_repository_tree, inspect truncation |
| PR state | list_pull_requests / pull_request_read get state, head/base, checks, review or files for the exact PR |
| CI state | actions_list / actions_get exact run and head SHA, get_job_logs only for relevant failure |
| Mutation | Existing provider operations under mission permission, expected-head/lease when supported, exact scope and independent readback. Never infer success from a submitted request or bypass host policy. |

A simple raw lookup does not require Cacher. Cacher uses the existing
continuity contract for semantic progress; GitHub observations alone do
not establish uncommitted work, active agents or task acceptance. This
is a provider mapping, not absorption of the upstream server or proof
that every host has these operations. Source boundaries:
[Git MCP intake](../../experiments/git-mcp-intake.md).

## Access route recovery

Use [source access and provider recovery](../../INTEGRATION.md#source-access-and-provider-recovery); these are mappings to existing capability IDs, not a new provider, atom, preset or dispatcher.

| Required effect | Existing route |
| --- | --- |
| Remote repo/ref/file/tree/history | `observe.github-repository` via authorized connector/API; resolve selected ref to exact commit, read only needed paths/pages, inspect truncation. No clone prerequisite. |
| Remote files/tree/commit/branch | `transform.github-remote-change` with pinned parent, exact approved paths, existing expected-head guarantees and remote readback; ambiguous writes must be reconciled. Preserve local uncommitted changes separately. |
| PR or CI state/delivery | `observe.github-pr-state`, `transform.github-pr-delivery`, `observe.github-actions` and applicable existing gates; retain current checks, authority and actual target evidence. |
| Actual index/worktree, native build/test or runtime | Existing local Git owner or authorized compatible runner under the verification contract; API metadata alone cannot supply these effects. If checkout needed and available, use least sufficient history/scope; shallow or sparse checkout only when required ancestry/files and gates remain available. |
| Neither route adequate | Existing feedback owner; scoped UNKNOWN/blocker, no fabricated result. |

A local Git DNS error does not imply the connector has the same network path. Test its actual authorized read; successful read proves only that route and scope. If a provider has size/rate/page limits, narrow or paginate with complete required coverage, not silent omission. Authentication or policy denial is not a reason to circumvent access restrictions.

## Pull request review

| Condition | Existing provider route |
| --- | --- |
| Conversation / review decision / inline thread | pull_request_read:get_comments / get_reviews / get_review_comments respectively; get_files and get_diff for actual diff. Pin PR and observed head. |
| Inline target | Actual path, LEFT/RIGHT side, line/range and subject type. Outdated current coordinates may be absent; original coordinates are distinct. Thread node ID differs from comment ID. |
| Simple review | Existing authorized review operation at exact reviewed commit; approval requires explicit decision. |
| Complex inline review | Observe requester-owned pending review. If absent, create with pull_request_review_write:create omitting event. Add scoped comments with add_comment_to_pending_review. Reobserve head and intended pending review, then submit_pending after intended additions are confirmed. Equivalent atomic provider operation is valid. |
| Partial write / thread resolution | Reobserve actual review/comment identity before retry; pending differs from submitted. Resolve/unresolve exact observed thread ID under authority. |

## Issue lifecycle

| Condition | Existing provider route |
| --- | --- |
| New issue | Search scoped repository for duplicates; inspect plausible matches. Use existing issue where appropriate. Observe actual supported issue type when relevant. |
| Update | Pin repo and issue number, observe relevant fields; preserve unspecified fields. For issue fields choose exactly one value, option name or deletion. |
| Close | Supply explicit state reason; duplicate requires actual duplicate issue number. Closure does not establish task acceptance. |
| Hierarchy/dependency | Observe parent/sub-issue/dependency identities; change only specified relation and verify both sides where available. Comments, reactions, labels and artifacts use native operations. |

## Project items

Use actual project owner/type and project number. Observe field IDs/types or use provider's exact field-name resolution; fields and field_names are mutually exclusive, neither means title-only. [Next-page owner](../analyze/github_project.py) preserves query, field projection and perPage, consumes actual pageInfo.nextCursor when hasNextPage is true, rejects cursor cycles. Count items, not nested fields; [page-trace](PAGE_TRACE.md) owns comparison to an independent population. Terminal traversal is not a stable live snapshot.

Mutation: resolve exact project item by node ID, numeric ID or repository/issue identity; resolve field and option ID or supported name. Null clears only specified field. Batch at most 50 items for one field/value; reconcile per-item outcomes before retry. Views, iteration fields and status updates use corresponding native methods with returned identities; omission and explicit clear differ.

## Pull request delivery

Create: observe exact head/base and intended diff; inspect PR template (root or .github template locations) when available, use applicable template. Return actual PR identity. Update branch: distinct mutation; reobserve changed head and invalidate affected checks. Merge: current head/base, draft state, actual required checks/reviews and owner policy; use expected-head SHA when supported, then reobserve merged state and target ref. Reuse [rebase-evidence](../../presets/rebase-evidence.md) and [mission permission](../../MISSION.md#permission-lifecycle-p6). Unknown authority, incomplete coverage or stale head blocks affected write.

## MergeShot molecule

**Applicability:** an ordinary authorized GitHub PR merge request selects this
whole lifecycle under the project/owner's normal merge-and-cleanup policy,
not the raw merge atom. Cleanup explicitly excluded or outside owner policy
selects the direct owner. A merge-only request
with cleanup excluded, read-only lookup, PR creation, review, local-only Git
or a different provider uses its existing direct owner. This is a named
composition of the existing PR delivery owner, not a new role or preset.

**Discovery:** ADF.md → known PR delivery owner directly, or canonical
capability lookup, domain `git-github`, role Transform. Select the existing
`transform.github-pr-delivery` and its exact
`transform.github-pr-delivery:merge-shot` adapter. Any caller can use it.
Cacher retains the same continuity ownership; Cooker authors reusable
compositions; neither has a private copy of Git operations.

**Input:** owner-approved same-repository PR, base/source refs, exact reviewed
head and base SHAs, cleanup authority and actual current provider observations.
The calling host supplies normalized evidence from the existing owners; no
GitHub credential, server, command executor or automatic permission here.

| Gate | Existing owner / effect |
| --- | --- |
| Current CI | observe.github-pr-state and observe.github-actions; independent complete required policy/check population, exact head/base and authentic evidence; verify.github-job for applicable job contract. Running is not PASS. Failed checks return to the actual repair owner; changed head/base invalidates affected evidence. |
| Merged | transform.github-pr-delivery; exact reviewed head, actual current base policy/reviews, non-draft and mergeable, expected-head merge and actual readback. Lost response → reobserve before any retry. |
| Target contains merge | observe.github-pr-state and observe.github-repository; merged PR identity, actual merge-commit parents matching the reviewed base (squash) or base/head (merge commit), and actual merge commit reachable from current target. Rebase landing needs separate evidence and is not supported by this adapter. Squash/rebase may change commit identity; no source-head ancestry assumption. |
| Source retired | transform.github-remote-change; exact same-repository source ref, reviewed SHA, separately bound authority, default/protected/active/open-PR guards, complete dependency observation and atomic expected-head deletion. Reobserve actual absence. |

`tools/analyze/merge_shot.py:advance` is the direct owner entry. Bound hosts
pass their trusted `perform(decision, mission, observed)` callback and explicit
step budget (`max_steps`) to follow the selected existing owner until closure
or a bounded partial return. Without a callable binding, use the same exact
one-step adapter (JSON `{mission, observed}` on stdin) or its contract with
actual tools; return to it after each observation. Preserve the mission and
fresh evidence; head/base rebind requires explicit retained authority. No
invocation acknowledgment, pending run, or exhausted route is PASS. Use the existing mission projection to close
only with all four gates PASS. Failed CI returns REPAIR with the existing `observe.github-actions` effect and exact parent identity. Missing or pending CI returns the same observation owner with `recovery_event=unknown`. Resolve actual job/log evidence (including absent triggers), use the existing [Recovery loop](../../FEEDBACK.md#4-recovery-loop) and authorized repair/trigger owner, then rebind changed head and resume this same PR. Do not treat REPAIR as terminal while a useful authorized effect remains; no automatic rerun/write authority follows from the recovery event. Do not substitute a retry or another PR without observing current state. If a head/base changes, rebind
the affected scope under authority and reverify. A merged PR whose source
branch has advanced is not cleanup permission. Cross-repo and extra branches
are excluded from this molecule; use separately scoped owner operations.

For cleanup, read complete open PR head/base refs and other active-work
constraints plus default/protected branch policy. Missing observations return
to their owners. If the current route lacks an atomic lease or coordination,
MergeShot selects the first unresolved compatible route: connector, local Git,
then owner runner (Cacher recovers the existing owner policy and current
runner/group binding; no separate profile). Route observations are exact
repository/PR/ref/head/evidence records with READY, UNAVAILABLE or ROUTE_DENIED;
READY requires actual authority, coordination and atomic lease. An unavailable
connector is not terminal. Check the actual runner invocation mechanism and
credentials/grants; runner presence alone is not a writable execution route.
Use the existing GitHub Actions owner for an authorized scoped dispatch when
supported, or trusted native Git. A connector with push but no dispatch can
reuse an authorized exact one-time push-triggered runner effect (existing
remote-change owner): bind repository/ref, before revision, reviewed targets,
leases and readback, not a standing write workflow. Recover comparable owner
evidence before composing it; actual ADF precedent.
A failed or missing response requires affected readback before retry. No generic
workflow, credential, or permission escalation is implied. Require an authorized
native operation with atomic expected-head protection, e.g. Git push
`--force-with-lease=refs/heads/BRANCH:REVIEWED_SHA origin :refs/heads/BRANCH`.
The host must enforce mutation authority and applicable coordination/locking
against concurrent PR/active-work changes; if it cannot establish that
boundary, block deletion. Do not use a name-only delete, force-delete local
work or overwrite refs. Already absent source is valid observed cleanup only
after confirmed merge and target readback.

**Boundary:** normalized observations are supplied by the trusted host, not
authenticated by this adapter. It does not execute CI, perform GitHub API
calls, enforce external authority or provide a background scheduler. The
scoped fixture tests closure, failure and actual disposable local Git
squash/lease behavior; natural agent selection and live remote provider
execution remain separate evidence.

## Other provider families

| Effect | Owner boundary |
| --- | --- |
| Discovery, file/blame, tags/releases, collaborators | Native scoped search, pinned content/tree/blame, exact tag/release/collaborator query. Search is not exhaustive inventory. |
| Remote file/branch mutations | Scoped create/update file with expected blob when supported; tree/commit/ref update with exact expected head and independent readback. Repository deletion requires separate explicit confirmation. |
| CI/artifacts | Native Actions operations; exact run, attempt, job and revision; existing github_job.py and verification owner. Dispatch is not completion. |
| Governance/security | Native rule, property, quality/scanning/dependency/advisory observations; exact identity and separately authorized changes. No secret values in model output. |
| Collaboration | Native labels, discussions, gists, notifications; exact target and pagination. Reuse notification-consolidation and collection/delivery boundaries. |
| Host-specific | Current actor/permission when necessary; Copilot assignment, automations, UI, Spaces, support search are optional provider-specific effects, not core runtime. |

These semantic routes are candidates, not independent agent or provider parity proof.


## Repository observation

| Effect | Existing provider route |
| --- | --- |
| Search | search_repositories / search_code / search_commits; preserve total_count and incomplete_results where returned, and explicit page boundary. Search matches are not exhaustive tree coverage. Fetch only relevant full source after locating it. |
| Immutable read | get_file_contents with sha (takes precedence over ref), get_repository_tree at resolved commit/tree and check truncation; directory projections retain identity, name/type/path as required. Do not treat a download URL or binary metadata as read bytes. |
| History | list_commits at exact SHA, get_commit for details; get_file_blame for requested file/range and revision. Do not infer author's intent from blame. |
| References and releases | list_branches / list_tags / get_tag; annotated tag target may require resolution to a commit. list_releases / get_latest_release / get_release_by_tag, distinguish tag, release, draft and prerelease. |

Prefer local Git atoms for actual local checkout state; provider observation cannot see its index or untracked work.

## Remote changes

Use actual repository identity and exact approved ref/head. create_or_update_file uses the existing file blob SHA when required; push_files forms a tree/commit and a non-force ref update. A provider without an expected-head/lease guarantee cannot claim atomic exact-head protection; use an authorized host with that guarantee or block the affected change. For workflow files require the provider's actual workflow-write grant as well as contents permission. Reuse strict literal repository-relative paths from [Git query](GIT_QUERY.md); no parent traversal or normalization into an unapproved path. Inspect actual resulting tree/parent/ref; lost response requires readback before retry.

Repository deletion: source binds confirmation to exact repository identity and expiration, not just a typed name. Keep this with the actual authorized host deletion flow; changed target, expired confirmation, absent authority or unsupported confirmation blocks deletion. No local fallback that bypasses confirmation.

## Actions

| Effect | Native provider route |
| --- | --- |
| Read workflow/run/job | actions_list and actions_get; exact workflow ID/path, run ID, attempt, head SHA, job ID. Reuse [github_job.py](github_job.py) for supported gate verification, not a second CI interpreter. |
| Artifacts/logs | list_workflow_run_artifacts, download_workflow_run_artifact, get_job_logs, get_workflow_run_logs_url, get_workflow_run_usage; bound requested job/attempt and actual bytes. Link alone is not content. |
| Trigger | actions_run_trigger: run_workflow requires workflow and ref, inputs scoped by workflow; accepted request is not success. |
| Retry/cancel | rerun_workflow_run / rerun_failed_jobs / cancel_workflow_run require exact run and separate authority. Observe prior/current attempts and status. Delete logs requires separate destructive authority. |

Do not replace an in-progress run with a duplicate just to obtain evidence. Required checks, skipped jobs, failed jobs and absent observations remain distinct.

## Governance

Use native repository_ruleset_read methods get/list/get_rules_for_branch/list_rule_suites/get_rule_suite. Record exact branch, effective rule identity and observed permissions; list of rules is not proof a mutation will pass. Custom properties scope may be repository, organization or enterprise; distinguish omitted, cleared and changed values. Code scanning, code quality, secret scanning, Dependabot and advisory observations retain provider identity and alert state. Remediation/dismissal is separate from discovery; do not expose secret contents. Ruleset creation and policy/alert mutation remain owner-authorized native effects, with readback. Use existing scanner, permission and verification owners when applicable.

## Project response boundary

Pinned source has legacy flat JSON and typed method envelopes: list_project_items -> items object containing items/pageInfo; update_project_items -> batch object containing total/succeeded/failed/unknown/results. [github_project.py](../analyze/github_project.py) consumes either exact shape. For batch reconciliation use pre-resolved unique node IDs and per-item index, echoed ref and returned node identity; aggregate counts must agree. Partial acknowledgment is not all-success. Missing receipt -> all unknown; malformed/ambiguous receipt -> UNKNOWN at owner. No retry list grants permission; reread field values before retrying a changed/unknown item. The source permits numeric/issue-reference forms; resolve them through the actual provider before invoking this narrower owner. Reuse [keyed rows](KEYED_ROWS.md) only for independent actual field readback. Provider acknowledgment alone does not prove current field value.
