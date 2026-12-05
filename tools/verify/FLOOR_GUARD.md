# verify.floor-guard — heuristic quality-floor review

```sh
python3 tools/verify/floor_guard.py --repo /trusted/checkout --base <approved-ancestor-sha>
```

Consumes [Git worktree observation](GIT_DELTA.md#text-worktree-mode) in process. Detects newly added suppression patterns, skipped tests, unfinished stubs, deleted test files, removed assertions, new exception rows, removed constraint rules, and numeric threshold weakening/removal/change. Rust-specific patterns cover common `#[allow(...)]`, `#[ignore]`, `todo!`, `unimplemented!`, and assert macros in recognized test paths.

Outputs rule, path, line and side, not matched source text. Exit 0 PASS (no supported heuristic finding), 2 FAIL (review candidates), 3 UNKNOWN (observation failed). Does not change files, install tools, authorize exceptions, or establish semantic correctness. Treat findings as review candidates; legitimate refactors, TODO comments, waived lint and tests may be flagged. Constraint matching is shallow Markdown/English numeric-direction heuristics, not an authoritative policy parser. It does not prove units, semantic equivalence, all test weakening, arbitrary natural-language changes or inline Rust test removal. Existing project CI and owner policy remain authoritative.

Adapted from the pinned [Addy Floor Guard reference](https://github.com/addyosmani/agent-skills/blob/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/skills/constraint-driven-development/references/floor-guard.md), MIT ([notice](licenses/addy-agent-skills-MIT.txt)). Exact base commit, worktree scope, text limits, output and exit mapping are deliberate differences. See [test evidence](../../experiments/004-floor-guard-distillation.md).

```sh
python3 -m unittest discover -s tools/verify -p test_floor_guard.py -v
```
