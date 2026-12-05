# Source intake coverage — historical receipt

Current source disposition is [source-intake.json](source-intake.json), consumed directly by [Skill Taster](../presets/skill-taster.md#source-preflight-水--金). The former mutable Markdown index is retired in place; no duplicate state to synchronize. Addy/Pstack counts below describe the pinned initial intake only. Tzaim's source collection evidence remains in its [intake ledger](../packages/tzaim/design/INTAKE.md); Spec Kit's five-slice review remains in its [receipt](spec-kit-selective-distillation.md).

## Historical skill inventory (distillation 035)

On-demand derived view, not a capability catalog. Inventories are directory names with a direct SKILL.md in Addy [e997ac5](https://github.com/addyosmani/agent-skills/tree/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74/skills) and Pstack [b7b93c3](https://github.com/cursor/plugins/tree/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills). Review records 002–037, including plain-path references and nested playbooks, were mapped to their owning skill. Design-only mentions and incidental reads without intake receipts are excluded. Auxiliary files outside skill directories are tracked in their existing batch receipts, not counted as extra skills.

| Source | Inventory | Touched | Unmapped |
| --- | ---: | ---: | ---: |
| Addy | 26 | 26 | 0 |
| Pstack | 59 | 59 | 0 |
| Total | 85 | 85 | 0 |

Touched = a source slice has a traceable intake disposition (absorbed in part, reused, reviewed/deferred, or rejected); it does **not** certify the whole skill. Unmapped = no explicit matching intake receipt in this snapshot; it does not prove unread or absent from earlier ADF design. No full-skill parity certification counted. Effect-level disposition, actual tests and residuals live in each numbered experiment; this snapshot is only a navigation aid. The numbers in the last column are experiment filename prefixes, not distillation batch IDs. This is a fixed historical receipt; current intake disposition is stored in source-intake.json. Do not synchronize or regenerate this table on each intake.

## Addy

| Skill | Intake contact | Experiment prefixes |
| --- | --- | --- |
| accessibility-engineering | Touched | 024 |
| api-and-interface-design | Touched | 010, 011 |
| browser-testing-with-devtools | Touched | 029 |
| ci-cd-and-automation | Touched | 020 |
| code-review-and-quality | Touched | 016 |
| code-simplification | Touched | 010 |
| constraint-driven-development | Touched | 003, 004 |
| context-engineering | Touched | 023 |
| debugging-and-error-recovery | Touched | 008, 017 |
| deprecation-and-migration | Touched | 009 |
| documentation-and-adrs | Touched | 027 |
| doubt-driven-development | Touched | 008, 022 |
| frontend-ui-engineering | Touched | 029 |
| git-workflow-and-versioning | Touched | 017, 019 |
| idea-refine | Touched | 022 |
| incremental-implementation | Touched | 005, 016 |
| interview-me | Touched | 030 |
| observability-and-instrumentation | Touched | 025 |
| performance-optimization | Touched | 007 |
| planning-and-task-breakdown | Touched | 005 |
| security-and-hardening | Touched | 015, 019 |
| shipping-and-launch | Touched | 026 |
| source-driven-development | Touched | 013 |
| spec-driven-development | Touched | 028 |
| test-driven-development | Touched | 014 |
| using-agent-skills | Touched | 030 |

## Pstack

| Skill | Intake contact | Experiment prefixes |
| --- | --- | --- |
| architect | Touched | 032 |
| arena | Touched | 018 |
| automate-me | Touched | 035 |
| benchmark-checklist | Touched | 007 |
| blast-radius | Touched | 009, 016 |
| bro | Touched | 036 |
| correct | Touched | 035 |
| create-formal-verification-skill | Touched | 018 |
| create-verification-skill | Touched | 031 |
| figure-it-out | Touched | 033 |
| how | Touched | 013, 036 |
| in-your-own-words | Touched | 030 |
| interrogate | Touched | 028 |
| ketchup | Touched | 034 |
| ketchup-video | Touched | 037 |
| maintain-formal-verification-skill | Touched | 003, 014 |
| maintain-verification-skill | Touched | 002, 014 |
| make-bot-ui | Touched | 029 |
| no-comments | Touched | 036 |
| poteto-help | Touched | 037 |
| poteto-mode | Touched | 002, 005, 006, 007, 008, 010, 018, 020 |
| principle-attack-the-premise | Touched | 006, 008, 022 |
| principle-boundary-discipline | Touched | 009, 010, 015 |
| principle-build-the-lever | Touched | 007 |
| principle-encode-lessons-in-structure | Touched | 022, 035 |
| principle-exhaust-the-design-space | Touched | 032 |
| principle-experience-first | Touched | 024 |
| principle-explain-the-number | Touched | 021 |
| principle-fix-root-causes | Touched | 017 |
| principle-foundational-thinking | Touched | 032 |
| principle-guard-the-context-window | Touched | 005, 023 |
| principle-laziness-protocol | Touched | 007, 022 |
| principle-make-operations-idempotent | Touched | 003, 006, 008, 011 |
| principle-migrate-callers-then-delete-legacy-apis | Touched | 009 |
| principle-minimize-reader-load | Touched | 023 |
| principle-model-the-domain | Touched | 010 |
| principle-never-block-on-the-human | Touched | 030 |
| principle-outcome-oriented-execution | Touched | 026 |
| principle-prove-it-works | Touched | 007, 013, 019, 025 |
| principle-redesign-from-first-principles | Touched | 032 |
| principle-separate-before-serializing-shared-state | Touched | 005, 011 |
| principle-sequence-verifiable-units | Touched | 003, 005 |
| principle-subtract-before-you-add | Touched | 010 |
| principle-test-behavior-not-implementation | Touched | 002, 014, 018, 019 |
| principle-type-system-discipline | Touched | 015 |
| recall | Touched | 034 |
| reflect | Touched | 022 |
| reframe | Touched | 022 |
| setup-pstack | Touched | 037 |
| sharpen | Touched | 028 |
| show-me-your-work | Touched | 025, 027 |
| statechart | Touched | 018 |
| swarm | Touched | 033 |
| tdd | Touched | 031 |
| teach | Touched | 036 |
| technical-writing | Touched | 027 |
| typescript-best-practices | Touched | 037 |
| unslop | Touched | 036 |
| why | Touched | 013, 036 |

Initial source-name intake is complete for these two pinned inventories. Next prioritize consequential unresolved effects, fresh regression and independent source/candidate comparisons, not another name-count target. Before retiring original authority, follow the existing scoped evidence/admission rules and preserve residuals.
