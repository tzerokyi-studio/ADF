# Git and GitHub MCP — bounded intake, phase 1

Base ADF: e2fc7aab7171c9a30684f890bc6ccbd2796bed14. User requests ingestion of common Git operations for
low-capability agents and Cacher. Existing source registry had no matching
Git/GitHub MCP source entry. Both reviewed upstream license files are MIT;
no upstream implementation copied. Native Git remains the tool owner.

Pinned sources:
- [Git MCP server](https://github.com/modelcontextprotocol/servers/blob/b502fd9fc711de7285977396db3b8a732d1c9f64/src/git/src/mcp_server_git/server.py),
  [14-tool schema snapshot](https://github.com/modelcontextprotocol/servers/blob/b502fd9fc711de7285977396db3b8a732d1c9f64/src/git/tests/snapshots/list_tools.json),
  [license](https://github.com/modelcontextprotocol/servers/blob/b502fd9fc711de7285977396db3b8a732d1c9f64/src/git/LICENSE).
- [GitHub MCP repository tools](https://github.com/github/github-mcp-server/blob/1a3b6a7a9151343200f3566ac24ea5db29f7319e/pkg/github/repositories.go),
  [tree](https://github.com/github/github-mcp-server/blob/1a3b6a7a9151343200f3566ac24ea5db29f7319e/pkg/github/git.go),
  [PR](https://github.com/github/github-mcp-server/blob/1a3b6a7a9151343200f3566ac24ea5db29f7319e/pkg/github/pullrequests.go),
  [Actions](https://github.com/github/github-mcp-server/blob/1a3b6a7a9151343200f3566ac24ea5db29f7319e/pkg/github/actions.go),
  [license](https://github.com/github/github-mcp-server/blob/1a3b6a7a9151343200f3566ac24ea5db29f7319e/LICENSE).

## Frozen local tool inventory (14)

| Effect ID / source | Disposition and acceptance |
| --- | --- |
| G01 git_log | New observe.git-history candidate: exact commit identities, bounded order/count, message/dates, empty and invalid scope; native Git oracle. Explicit timezone only; relative dates excluded. |
| G02 git_status | New observe.git-status candidate: separate index/worktree/untracked, hidden index unknown, no mutation. Native oracle. |
| G03 git_branch | New observe.git-branches candidate: local/tracking, contains/not-contains, bounded results, no mutation. |
| G04 git_diff_unstaged | Existing worktree delta overlaps net change only; individual patch scope residual; native direct route. |
| G05 git_diff_staged | Index-only diff residual; native direct route. |
| G06 git_diff | Existing observe.git-delta covers committed path delta, not full patch or all range semantics; residual. |
| G07 git_show | Native Git pinned commit/blob/tree route; source text/patch parity not tested. |
| G08 git_remote | Credential redaction and remote config boundary residual; no raw credential output. |
| G09 git_add | Mutation residual: explicit paths, index ownership, no broad stage. |
| G10 git_reset | Mutation residual: unstage semantics, preserve working content; no destructive reset implied. |
| G11 git_commit | Mutation residual: expected parent/index scope, observed commit, no hooks execution without trusted scope. |
| G12 git_create_branch | Mutation residual: exact starting identity and no clobber. |
| G13 git_checkout | Mutation residual: clean/owned state, preserve user changes. |
| G14 git_merge | Existing transform.advance-ref covers local bare FF only; working-tree merge/abort/conflicts residual. |

The upstream server's confinement, Git config hardening, prompt handlers,
relative-date handling, non-UTF8 behavior and credential redaction are
not claimed as preserved. ADF candidates restrict trusted local use.
Native comparison tests exercise scope, invalid input, no mutation,
pagination/truncation and hidden index/partial clone limitations.
Whole source admission remains PARTIAL; no fabricated distilled entry.

## Remote source slice

Reviewed schemas/selected implementations for list_commits, get_commit,
list_branches, get_file_contents, get_repository_tree, pull_request_read,
list_pull_requests, actions_list, actions_get, get_job_logs, create_branch,
push_files, merge_pull_request, update_pull_request_branch. The GitHub
source is larger than this slice. Preserve field filtering, pagination,
SHA binding, and distinction between observation and mutation in
[provider routes](../tools/verify/GITHUB_QUERY.md). Reuse an actual
authorized connector instead of duplicating transport or installing MCP.
No runtime parity for the official GitHub server, no remote mutation
test, no broader catalog absorption claim. Remaining scope is open.

## Verification

Run existing source admission + native query regression in the existing
workflow. Native Git tests prove selected local observations, not full
MCP source parity or independent agent invocation. No new history
registry, scheduler, backend or Cacher-specific tool.

## Phase 1 observed / phase 2 candidate

Phase 1 run 46249139431,
head 54366c46b690bbe5bae0a62705ee077392ee1ba4: six native query tests, seven existing delta and five handoff
tests passed. The real workflow also ran the new CLI on ADF's checkout
and returned pinned commit history. This is actual native behavior, not
runtime MCP parity or independent agent discovery proof.

Continue G04–G14 together. G04–G06 share one native patch atom with
explicit modes. G07 uses pinned native object inspection. G08 returns
remote names only (URL redaction behavior deliberately excluded).
G09–G14 use existing Git operations with exact expected branch/HEAD,
explicit paths or commit identity, readback and conservative scope:
no whole-index unstage without explicit path inventory, no empty
commit, no detached/dirty switch, no divergent merge or automatic
rollback. These are narrower candidates, not claims of whole upstream
preservation. Keep wider source effects and confinement/hook bypass
semantics as residual. Actual GitHub operations in this mission
establish connector use, not a newly installed official server.

Cacher merged at 803da475f356adfd5dc263602bca1a5bb9efd64b; select raw query atoms directly and compose
only for recovery. New tests use disposable repos and retain existing
regressions. Phase 2 verification pending.

## Phase 3 — registered surface inventory and scoped residual candidates

Prior integrated head 2ef02f621bf6b99fce0a926eb334fdd4c6f83080: run 46271443424 passed (8 query, 4 mutation and 9 advance-ref tests; canonical 127 capabilities, preserved 115 baseline owners; inherited 864 combinations). Native scope, not MCP parity.

Pinned [AllTools](https://github.com/github/github-mcp-server/blob/1a3b6a7a9151343200f3566ac24ea5db29f7319e/pkg/github/tools.go): 151 registration calls in 24 groups, including granular variants and duplicate label registration. Inventory and selected schema/implementation slices reviewed, not every method/runtime branch. Remote-only documented Copilot coding-agent PR, Spaces read/list and support docs search are optional provider references. Consolidated method variants remain a separate inventory boundary.

| Group | Count | Source symbols | Candidate disposition |
| --- | ---: | --- | --- |
| Context tools | 3 | `GetMe`, `GetTeams`, `GetTeamMembers` | Native identity/permission; on-demand only. |
| Repository tools | 24 | `SearchRepositories`, `GetFileContents`, `ListCommits`, `SearchCode`, `SearchCommits`, `GetCommit`, `GetFileBlame`, `ListBranches`, `ListTags`, `GetTag`, `ListReleases`, `GetLatestRelease`, `GetReleaseByTag`, `CreateOrUpdateFile`, `CreateRepository`, `DeleteRepository`, `ForkRepository`, `CreateBranch`, `PushFiles`, `DeleteFile`, `ListStarredRepositories`, `StarRepository`, `UnstarRepository`, `ListRepositoryCollaborators` | Reuse Git query/change; remote release/tag/blame/lifecycle provider. |
| Git tools | 1 | `GetRepositoryTree` | Reuse pinned tree observation. |
| Issue tools | 14 | `IssueRead`, `SearchIssues`, `ListIssues`, `ListIssueTypes`, `ListIssueFields`, `IssueWrite`, `AddIssueComment`, `UpdateIssueComment`, `SubIssueWrite`, `IssueDependencyRead`, `IssueDependencyWrite`, `IssueArtifactRead`, `IssueArtifactWrite`, `FindDuplicate` | Issue lifecycle candidate; native field/dependency/artifact/comment operations. |
| User tools | 1 | `SearchUsers` | Native search reference. |
| Organization tools | 1 | `SearchOrgs` | Native search reference. |
| Governance tools | 4 | `RepositoryRulesetRead`, `CreateRepositoryRuleset`, `CustomPropertiesRead`, `CustomPropertiesWrite` | Native rule/property policy identity; no admin engine. |
| Pull request tools | 12 | `PullRequestRead`, `ListPullRequests`, `SearchPullRequests`, `MergePullRequest`, `UpdatePullRequestBranch`, `CreatePullRequest`, `UpdatePullRequest`, `PullRequestArtifactRead`, `PullRequestArtifactWrite`, `PullRequestReviewWrite`, `AddCommentToPendingReview`, `AddReplyToPullRequestComment` | Review/delivery candidates; raw reads native. |
| Copilot tools | 13 | `AssignCopilotToIssue`, `RequestCopilotReview`, `ListAutomations`, `GetAutomation`, `ListAutomationRevisions`, `GetAutomationRevision`, `ListAvailableAutomationTools`, `ListAvailableAutomationTriggers`, `GetAutomationsConfigurationForRepository`, `CreateAutomation`, `UpdateAutomation`, `DeleteAutomation`, `RunAutomation` | Host-specific optional provider; no scheduler. |
| Copilot issue intents (non-default, opt-in) | 1 | `AssignCopilotToIssueWithIntent` | Host-specific optional assignment. |
| Code quality tools | 2 | `GetCodeQualityFinding`, `ListCodeQualityFindings` | Existing scanner/evidence boundary; native finding observation. |
| Code security tools | 3 | `GetCodeScanningAlert`, `ListCodeScanningAlerts`, `UpdateCodeScanningAlert` | Native alert lifecycle; no scanner duplication. |
| Secret protection tools | 3 | `GetSecretScanningAlert`, `ListSecretScanningAlerts`, `UpdateSecretScanningAlert` | Native alert metadata; no secret output. |
| Dependabot tools | 3 | `GetDependabotAlert`, `ListDependabotAlerts`, `UpdateDependabotAlert` | Native dependency alert lifecycle. |
| Notification tools | 6 | `ListNotifications`, `GetNotificationDetails`, `DismissNotification`, `MarkAllNotificationsRead`, `ManageNotificationSubscription`, `ManageRepositoryNotificationSubscription` | Reuse notification-consolidation; native read/write. |
| Discussion tools | 5 | `ListDiscussions`, `GetDiscussion`, `GetDiscussionComments`, `DiscussionCommentWrite`, `ListDiscussionCategories` | Native category/discussion/comment operations. |
| Actions tools | 4 | `ActionsList`, `ActionsGet`, `ActionsRunTrigger`, `ActionsGetJobLogs` | Reuse actual job verification and provider routes. |
| Security advisories tools | 4 | `ListGlobalSecurityAdvisories`, `GetGlobalSecurityAdvisory`, `ListRepositorySecurityAdvisories`, `ListOrgRepositorySecurityAdvisories` | Native advisory observations, reuse evidence boundary. |
| Gist tools | 4 | `ListGists`, `GetGist`, `CreateGist`, `UpdateGist` | Native gist lifecycle reference. |
| Project tools | 3 | `ProjectsList`, `ProjectsGet`, `ProjectsWrite` | Field-aware pagination and batch reconciliation candidates. |
| Label tools | 4 | `GetLabel`, `GetLabelForLabelsToolset`, `ListLabels`, `LabelWrite` | Native label operations; duplicate lookup registration. |
| UI tools (insiders only) | 1 | `UIGet` | Host-specific UI; exclude core. |
| Granular issue tools (feature-flagged, replace consolidated issue_write/sub_issue_write) | 18 | `GranularCreateIssue`, `GranularUpdateIssueTitle`, `GranularUpdateIssueBody`, `GranularUpdateIssueAssignees`, `GranularUpdateIssueLabels`, `GranularUpdateIssueMilestone`, `GranularUpdateIssueType`, `GranularUpdateIssueState`, `GranularAddSubIssue`, `GranularRemoveSubIssue`, `GranularReprioritizeSubIssue`, `GranularSetIssueFields`, `GranularAddIssueReaction`, `GranularRemoveIssueReaction`, `GranularAddIssueCommentReaction`, `GranularRemoveIssueCommentReaction`, `GranularHideIssueComment`, `GranularUnhideIssueComment` | Variants of issue effects; no duplicate atoms. |
| Granular pull request tools (feature-flagged, replace consolidated update_pull_request/pull_request_review_write) | 17 | `GranularUpdatePullRequestTitle`, `GranularUpdatePullRequestBody`, `GranularUpdatePullRequestState`, `GranularUpdatePullRequestDraftState`, `GranularRequestPullRequestReviewers`, `GranularCreatePullRequestReview`, `GranularSubmitPendingPullRequestReview`, `GranularDeletePendingPullRequestReview`, `GranularAddPullRequestReviewComment`, `GranularResolveReviewThread`, `GranularUnresolveReviewThread`, `GranularAddPullRequestReviewCommentReaction`, `GranularRemovePullRequestReviewCommentReaction`, `GranularHidePullRequestReviewComment`, `GranularUnhidePullRequestReviewComment`, `GranularHidePullRequestReview`, `GranularUnhidePullRequestReview` | Variants of PR effects; no duplicate atoms. |

Selected source rules: [toolset instructions](https://github.com/github/github-mcp-server/blob/1a3b6a7a9151343200f3566ac24ea5db29f7319e/pkg/github/toolset_instructions.go), projects.go/projects_types.go, issues.go, pullrequests.go, repositories.go and local server.py merge/prompt functions. Frozen candidate acceptance: already-contained merge no-op; FF overrides squash/no-commit config; divergence stays blocked. Forward project page preserves scope/fields/query, uses actual cursor, rejects malformed/cyclic continuation and terminates only on explicit terminal page. Existing page-trace owns independent population comparison. Review separates pending/submitted and current/original coordinates; issue closure requires reason/duplicate target; delivery reuses head/check/permission and readback. No new provider transport, scheduler, cache or generic engine. Prompt effects reuse existing observation atoms. Names-only remote output deliberately narrower; untrusted-repo hardening, relative dates, all-index reset without explicit paths and divergent merge/rollback are residual. No new absorbed-history claim until evidence; formal current source preflight and applicable provider/agent proofs remain open. Full effect denominator UNKNOWN.

## Phase 4 — local divergent merge residual and consolidated method review

Phase 3 run 46282640869 PASS at 2a32b5dedeee2db07d524538762ae622a2489057; native FF behavior, three project-page fixture tests, registry and inherited gates. Provider/agent parity not claimed.

The local pinned server's git_merge explicitly supports fast-forward, already-contained, and separately opted-in divergent merges; on conflict it aborts under its hardened repository boundary. git_commit can conclude a resolved merge with all MERGE_HEAD parents. Missing ADF effect: safe divergent integration and explicit single-parent resolved merge commit. Existing Git change owner reused; no new merge engine. Candidate acceptance: two diverged exact commits, native preview tree, actual two parents/tree and clean state; conflict preview gives paths and leaves ref/index/worktree unchanged, ignored files block, wrong MERGE_HEAD rejects without change. Preview may write objects; narrower trusted integration checkout excludes any ignored files, submodules, octopus, untrusted provider hardening and automatic post-failure rollback. Native source semantics beyond this boundary remain residual/reference. Existing commit receives optional exact merge target, rather than duplicate commit atom. No new absorbed-history claim before evidence.

Consolidated method slices reviewed in the pinned implementations (registration count is not effect count):
- Actions: workflow/run/job/artifact lists; workflow/run/job/usage/log URL/artifact gets; dispatch/rerun/failed-rerun/cancel/delete logs. Existing CI/evidence/provider owner, distinguish destructive logs and explicit run authority.
- Issues: get/comments/subissues/parent/labels; create/update; subissue add/remove/reprioritize; dependency get-blocked-by/get-blocking/add/remove; artifact create/update/delete/get/list. Existing issue lifecycle plus exact relationship/provider references.
- PR: get/diff/status/files/commits/review comments/reviews/comments/check runs; review create/submit/delete pending/resolve/unresolve; artifacts upsert/delete. Existing PR review and delivery plus native artifact owner.
- Projects: list projects/fields/items/views/status updates, get project/field/item/view/status update, add/update/batch-update/delete item, create project/iteration/view/status update, update/delete view. Existing project field/cursor and mutation candidates; lifecycle and presentation native references.
- Rulesets: get/list/rules-for-branch/rule suites; custom properties at repo/org/enterprise. Existing policy and authority boundary; native provider.
- Discussion comment add/reply/update/delete/mark/unmark answer; notification done/read; labels create/update/delete. Existing collection/delivery/notification boundaries, native provider.

Formal source-intake route observation uses previous committed index (not reconstructed memory); source review is separate from proof of absorption. Exact registered surface and these selected method slices are not a complete implementation-branch inventory.

## Phase 5 — provider wire boundary, discoverable remote owners

Phase 4 exact head cefdc5a07ccb092a634e6c0d563e67b7f6be2bff, run 46283070933, PASS. Actual logs confirm prior source lookup Git SKIP / GitHub tools.go DELTA, 134 capabilities, conflict preview, divergent two-parent merge, explicit resolved merge and ignored-file refusal tests passed. No source runtime parity inferred.

Source slices: [projects_batch.go](https://github.com/github/github-mcp-server/blob/1a3b6a7a9151343200f3566ac24ea5db29f7319e/pkg/github/projects_batch.go), projects_batch_mutation.go, projects_types.go, projects_resolver.go and typed_projects_outputs_test.go; repository_path.go, repositories.go, search.go, pullrequests.go, rulesets.go. Distinct source behaviors: typed method envelope vs legacy payload, per-item batch alias results with separate unknown, duplicate-target handling, non-force remote update, workflow path scope, identity/expiry-bound deletion confirmation, incomplete search, accepted asynchronous branch update, exact review thread IDs. Reuse provider implementations and existing authority/verification; no transport, token store, confirmation runtime or duplicate generic gate.

Frozen residual acceptance: project page accepts both observed source response shapes, wrong method rejects; batch consumes legacy or typed response, exactly one result per approved pre-resolved node ID with matching index/ref/returned identity, consistent counts, preserves failed and unknown, rejects ambiguous/missing/mismatched results, lost response is unknown. No automatic retry. Field resolution stays native, actual field readback uses existing keyed-row/verification owner. This is consumer-side safety, not a claim to reproduce source GraphQL engine or a real Projects provider mutation. Existing Cacher raw/continuity selection remains unchanged. Remote repository, PR-state, issue, Actions, remote change and governance owners are explicit discoverable semantic routes without fabricated local executable binding. No independent agent parity or full provider validation; keep those candidates and source history separate.


## Phase 6 — one-run proof batch

Previous exact candidate 33cf78693b519e96d429fe8b8fbbf1db9f66111f, run 46283942111 PASS: 142 registered owners, 115 frozen owners preserved, project tests and 864 finite combinations. Actual connector observations in this session: PR #81 open at that head; Git commit and branch ref agree; run 46283942111 success; prior PR #82 actually merged at d5c28ef446e72413e997007f4156fbde8c23b3d0. These establish scoped provider read/write observation, not independent parity.

Freeze the batch before execution: same trusted temporary Git fixture for direct pinned source handlers and ADF atoms, compare history/status/branch/patch/blob/remotes (names only), exact staged set, unstage, commit tree/parent, create/switch, FF and divergent two-parent merge; source-specific wider semantics remain excluded as above. Compare actual upstream Projects legacy and typed decoder output against ADF page and batch consumers; run selected original Go wire, pagination and mixed/transport-result tests. Real read-only GitHub proof pins PR, commit, file bytes/blob, branch and run identity; current in-progress run is not a successful CI gate. The previous and existing native regression checks remain in the same workflow.

One Actions run: existing local lookup job plus one hosted disposable VM for external pinned source/dependencies (no local runner exposure, no persisted credentials). All external source executions are test fixtures; the real provider lane is read-only. Failed/skipped setup or execution does not establish evidence. Independent isolated agent trials and live Projects writes remain UNKNOWN without an authorized suitable host/target; do not run destructive repository, governance, security or actual project writes for proof. No new general ADF verifier, registry, permission bypass or automatic admission. A green scoped batch cannot claim whole MCP or independent agent preservation.

Hosted run 46291587737 job 141436178895 failed before any step/log was available; actual cause unavailable. Reuse the existing group runner's REA isolation pattern instead: exact public source fetch, archive-only container build context, no persisted Git credentials or host mount, dependencies fetched only during build, test execution with --init, no network, read-only filesystem, dropped capabilities, bounded time/memory/PIDs and owned cleanup. Both source lanes and read-only provider proof are collected in the same workflow run. No host execution of upstream source; no automatic model fallback. The new run must be observed independently.

## Main reconciliation

ABFS integrated on main `20892dbf23adbed23f8cd0bc7bf4e5b39555808e` after push run 46304031397 PASS. Git MCP run 46291755269 observed the live-read and Projects source-wire lanes PASS, and the local source lane stopped after ten distinct tool checks because GitPython rejected the fixture's ISO timestamp at commit creation. Fixture-only timestamp repair `3d347f37edb467c12cfea1066d4921c7c39eae93`; no relaxed predicate. Reconcile both source registries and workflow suites; run the ABFS regression and Git MCP lanes on the combined PR. Both MCP root records remain PARTIAL, independent agent parity and live Projects mutation remain UNKNOWN. No absorption admission claimed.
