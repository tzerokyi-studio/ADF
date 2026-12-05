# observe.staged-secret-hint — private staged-diff triage (candidate)

Use for a trusted, stable local Git worktree before committing, when a lightweight keyword hint helps decide which staged changes need private review. This is not a credential detector or a security gate.

```sh
python3 tools/verify/staged_secret_hint.py --repo /trusted/checkout
python3 tools/verify/staged_secret_hint.py --repo /trusted/checkout --show-paths
```

The native Git pickaxe searches staged diff additions and removals case-insensitively for password, secret, api_key or token, matching the documented Addy command. Only staged changes are inspected, not unstaged or historical content. No new scanner, regex engine, network call, secret value extraction or commit hook. Default output is a count and REVIEW (exit 2) or NO_HINT (exit 0); neither proves presence or absence of actual credentials. With explicit --show-paths, return the matched names for private local review, using NUL-delimited Git output and JSON escaping. Never share paths unreviewed: filenames may themselves contain sensitive information. Git errors, timeout, non-worktree and unresolved index return UNKNOWN (exit 3), without raw diagnostics or content. Use a trusted Git configuration, repository and stable index; no concurrent snapshot lock. Binary content, other key patterns, ignored files, unchanged credentials, submodule internals, and arbitrary external diff/textconv drivers are outside the guarantee. The tool disables external diff/textconv rather than executing them. Thirty seconds per Git invocation is an implementation limit.

Use the existing project security policy and approved full scanner for stronger claims. If a real credential has been disclosed, follow the project's revocation/rotation response; no automatic edits or deletion. Existing scanner-report, worktree floor guard and Git observer keep their distinct contracts. Native Git remains the owner of matching; the small CLI boundary supplies structured decisions, privacy default and error handling.

Reproduce the paired observations and boundary tests with:
```sh
python3 -m unittest discover -s tools/verify -p test_staged_secret_hint.py -v
```
See [distillation 017](../../experiments/019-staged-secret-hint-distillation.md). The 24 paired cells concern a narrow command slice, not general security or independent agent routing.
