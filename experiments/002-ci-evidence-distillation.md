# Distillation 001 — executable CI evidence (2026-11-27)

Scope: eight source files, not eight new capabilities. References reviewed at fixed revisions, no upstream code executed or copied. This research record is not loaded during routine work. The existing kernel and Rust obligation entry are unchanged as routing authorities; no new kernel stage, policy engine, or agent runtime.

Addy source revision: `e997ac5b9a74eab332d5e9793bb38a38c8cfdd74`. Pstack source revision: `b7b93c36be9bcc36a74db438e0fd385d660bc559` in cursor/plugins.

| Source file | Disposition / owner |
| --- | --- |
| [Addy execution-status.js](https://github.com/addyosmani/agent-skills/blob/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/scripts/lib/execution-status.js) | Fuse terminal/observation completeness into existing Rust gate CI path. Do not import host-specific trace parser. |
| [Addy quality-gate-test.js](https://github.com/addyosmani/agent-skills/blob/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/scripts/quality-gate-test.js) | Fuse CLI negative/incomplete-report cases into executable tests; no separate skill. |
| [Addy sdd-cache-pre.sh](https://github.com/addyosmani/agent-skills/blob/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/hooks/sdd-cache-pre.sh) | Defer network cache. Conditional validation is useful, but a URL-only prompt-shaped cache is not sufficient as a general evidence store. |
| [Addy sdd-cache-post.sh](https://github.com/addyosmani/agent-skills/blob/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/hooks/sdd-cache-post.sh) | Do not import this implementation. A later HEAD can race the original response; bind validation metadata to the observed response if a raw-resource cache is later needed. |
| [Pstack watch-pr/github.ts](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/poteto-mode/scripts/watch-pr/github.ts) | Targeted inspection of status normalization, reader and pagination paths. Fuse identity/status/completeness checks into a narrow deterministic adapter; no duplicated PR watcher, polling or GraphQL client. |
| [Pstack maintain-verification-skill](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/maintain-verification-skill/SKILL.md) | Partial fusion: pinned workflow blob and executed-script digest refuse stale CI contract evidence. General verifier-to-product drift and live coverage audit remain separate, not implemented here. |
| [Pstack test-behavior-not-implementation](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/principle-test-behavior-not-implementation/SKILL.md) | Apply to tests of public CLI outcome, gate obligations, exact-source evidence, and blocked closure; no new instruction. |
| [Pstack eval playbook](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/poteto-mode/playbooks/eval.md) | Retain as reference for future controlled independent agent experiments. No model-specific delegation or eval harness added; no agent-cost measurement. |

## Actual delta

- `tools/verify/github_job.py`: reusable deterministic observer interpreter.
- `tools/verify/rust_gate.py`: existing entry optionally consumes the observed CI bundle rather than claimed PASS for the covered gates. Mission-specific requirements remain additive.
- `packages/tzaim/verify/native-ci.json`: data-only approved-lane candidate, pinned to the existing verified workflow at Tzaim `4e0b315217bd4e48f20336e0d61ad35ce77e973d`. Workflow changes require review rather than silently expanding scope.
- `tools/verify/test_github_job.py`: negative, boundary and CLI tests.

No always-loaded kernel text added. No network collector, daemon, new Cargo lane, or duplicated verifier. The contract is approved externally; the interpreter cannot authenticate a supplied bundle or force its own invocation. Evidence interpretation is the bounded mechanism, not an agent OS implementation.

## Evidence

Local Python 3.13.5: 36/36 tests across tools/verify, including nine new unittest methods. The historical API and log observations below were fetched again and their relevant fields/header/markers projected into local replay records. No new native CI execution; no claim about the full real mission.

| Tzaim historical run | Observed lane | CLI exit / outcome |
| --- | --- | --- |
| 45951584040 | Complete native success | 0, six scoped gates PASS |
| 45951435407 | Format-only success | 3, no positive gate evidence |
| 45951493226 | Failed verification | 3, run failed, individual gate proofs unavailable |

Exact tested Git blobs: github_job.py `9bd7bca895701f441960c82b4417c84be2e724c6`; test_github_job.py `cfa340febddeeed96153d44c00b952692f064f9e`; rust_gate.py `d3b7c6ea2678aa07012dfae383bd1dc3bf240bac`; native-ci.json `c6cf68a676e25c7e6dd0bb59cce899f0b822f54b`.

Remaining: actual host-side trusted collection and required invocation, general evidence impact/verification drift, and comparative agent eval. Do not claim reduced token usage until measured.
