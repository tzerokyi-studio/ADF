# Presentation production (木) — preset.presentation-production

**Trigger:** create or re-author a bounded presentation as an interactive HTML deck or static PDF; not ordinary UI, video, general document editing or faithful arbitrary PPTX round-trip. **Input:** intended message, slide content/count, requested format, authorized assets, available providers and optional style. **Return:** exact deck artifact, selected style, content/interaction/fit/export evidence and unresolved fidelity.

The [conditional route Quark](presentation-production.json) selects existing content extraction, HTML composition and browser observation only for explicitly classified needs; actual assets, style, export and delivery remain at their owners.

| Role | Connection |
| --- | --- |
| 水 | Use supplied content directly; for a trusted bounded PPTX use [presentation.extract-content](../packages/presentation/README.md#presentationextract-content). Preserve ordering, notes and assets within authorized scope; do not silently substitute re-authoring for faithful conversion. |
| 金 | Use existing intent clarification only for consequential unknowns, existing design-alternatives for unresolved style choice, and Tzaim visual hierarchy/interaction guidance. A known style bypasses exploration. Choose or adapt a [theme resource](../packages/presentation/themes.py); keep requested slide count and meaning. |
| 火 | [presentation.compose-html](../packages/presentation/README.md#presentationcompose-html) builds the standalone deck. For unsupported content or intended formatting use an adequate existing provider or leave residual. |
| 土 | Reuse [browser-runtime-proof](browser-runtime-proof.md) for actual slide bounds, no hidden overflow, readable content, navigation, accessibility/motion conditions and local delivery as applicable. Repair layout or split with permission while retaining source meaning; rerun affected checks. |
| 火/土 | When PDF requested, reuse Chromium print on the verified generated deck, then observe actual page count, layout, content and static-export scope. No PDF step for HTML-only work. Deliver exact artifacts and disclose unresolved behavior. |

The content-only or single-provider task bypasses the full preset. Preserve this distinct recurring composition as candidate; direct creation/verification/export alone can be done without it, but saved handoff connects content/notes, style resources, presentation-specific fit and conditional export. Independent assembly-cost and routing advantage not established. Reproduce the bounded real path using [proof.py](../packages/presentation/proof.py). No new global router or mandatory policy.
