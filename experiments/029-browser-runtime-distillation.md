# Distillation 027 — browser runtime evidence boundaries

Base ADF: f331664404e2fa85f7c85d18053c20e84a264901. Pinned sources inspected.

| Source | Effect / disposition |
| --- | --- |
| [Addy browser-testing-with-devtools](https://github.com/addyosmani/agent-skills/blob/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/skills/browser-testing-with-devtools/SKILL.md) (ca0044e859e5637c33250dbba1fc1a24540b7ad3) | Candidate composition: isolated authorized profile, runtime scenario, console/network/DOM evidence, observation versus inference, replay. DevTools MCP setup, actual browser execution and all broader browser workflows remain unverified. |
| [Addy browser eval](https://github.com/addyosmani/agent-skills/blob/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/evals/cases/browser-testing-with-devtools.json) (3e35e55944b45bb6816cbb011f14bc0bfaf1b5fb) | Attempt the original signup scenario. Browser-level acceptance cannot be met under current host policy. Do not count narrower probes as original eval passage. |
| [Addy frontend-ui-engineering](https://github.com/addyosmani/agent-skills/blob/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/skills/frontend-ui-engineering/SKILL.md) (cdb6a19a02b75761dc535a16b3b741fb4bd2d1fb) | Partial error-state slice only: test a status-message hypothesis in a Node simulation. Design references, tokens, component composition, responsiveness, actual keyboard/focus/visual behavior and framework integration remain residual. Native component ownership stays with Tzaim and its consumers. |
| [Pstack make-bot-ui](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/make-bot-ui/SKILL.md) (446342ca35a46af771271e0cd901354a61997589) | Reviewed and deferred: provider-specific webhook routine, credential handling, hosting and tailnet integration require their own authorization and environment. No installation, credential access, webhook, network exposure or provider-specific absorption. |

## Actual evidence

Reconstructed the pinned [signup fixture](https://github.com/addyosmani/agent-skills/tree/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/evals/fixtures/browser-testing-with-devtools) in an isolated temporary directory and matched Git blobs index.html 29c88cfb280529c771c4c150b0b6edcb2488b891 and server.js 53c271786155b7f29ad4e51e3b063c1471e8ad52. Python 3.13.5, Node 22.16.0, Chromium 144.0.7559.96, Playwright 1.57.0.

The original server was started on its declared loopback port. The initial Playwright Chromium launch succeeded but navigation failed with ERR_BLOCKED_BY_ADMINISTRATOR. The managed browser policy has a wildcard URL blocklist. No access-policy modification or browser workaround was attempted. The required real browser DOM, console and network observations are UNKNOWN. The initial browser method ran to the navigation error and failed in 1.280s. It is now explicit opt-in for an authorized environment, not a green browser test.

An independently scoped direct HTTP server test executed the pinned server and observed POST /api/signup returning 500, text/html, and the literal database-unavailable error response. The actual inline JS from the pinned HTML was then executed in Node VM with synthetic document, submit event and Response matching that observed shape. The original handler rejected with SyntaxError and the simulated status remained empty. Adding a response.ok check before JSON parsing produced the intended simulated error message without a thrown error. The server remains unavailable; no successful signup claim. The source files remained unchanged.

Final local run: one HTTP/Node simulation test passed, one real-browser method skipped (0.136s). Exact tested fixture blob 4e7a1ef8a75c7fb66b8907399d92ec0b785fcd0d. Reproduce the narrow nonbrowser test from an authorized local environment with Node and Python and the reviewed pinned files:

```sh
ADF_ADDY_BROWSER_FIXTURE=/trusted/pinned/fixture python3 experiments/fixtures/browser_runtime_probe.py
```

The optional browser test additionally requires an authorized browser environment with Playwright and Chromium, and explicit ADF_REAL_BROWSER=1. This is not a request to change host restrictions. Browser harness success, frontend visual/interaction quality, original agent eval and general source parity are not established. No full-suite regression executed.

## Reassembly and disposition

Reuse existing scoped observation and verification, telemetry-proof and product-owned visual checks. The candidate recipe adds no atomic node, browser runtime, dependencies to the kernel, provider installation or mandatory stage. Preserve blocked browser evidence as UNKNOWN, not PASS. Source coverage counts reviewed/deferred sources as intake contact, not certified absorption. New candidate preset browser-runtime-proof; 61/85 source skills have intake contact, 24 unmapped.
