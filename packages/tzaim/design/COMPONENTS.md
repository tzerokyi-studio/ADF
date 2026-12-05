# Component map — intent first, current implementation separate

This is a candidate local routing map, not a new released component catalog. The native snapshot is Tzaim main 4e0b315217bd4e48f20336e0d61ad35ce77e973d, staged under [rust/](../rust/README.md); source paths below are relative to that directory unless explicitly linked elsewhere. Existing source repository remains canonical pending relocated native and consumer gates; see [intake](INTAKE.md). Contract IDs refer to [portable design](CONTRACT.md).

| Semantic family | Reuse / source path | Contract |
| --- | --- | --- |
| Fixed settings/theme | Portable identities settings_button / theme_toggle; Rust candidate src/components/chrome_controls.rs; JS/TS and Python adapters pending | T05a: exclusive mandatory component in every language; [one common batch](../README.md#mandatory-portable-fixed-affordance-batch); no consumer fallback |
| Foundations | src/tokens.rs, src/theme.rs | T01–T06: explicit semantic scales and variants; state ink disabled first |
| Classic segmented | src/components/segmented.rs, src/motion.rs, src/materials.rs | T08: key/label/icon/enabled + selected index → changed/compact/overflow; actual measured widths; keyboard skip disabled |
| Ordinary icon command | src/components/controls.rs `icon_action` / `icon_action_at` | T05/T06: icon-only quiet circle, localized accessible name, 36pt ordinary hit, explicit native-caption geometry; reuse exact owner proof |
| Flat controls | src/components/flat.rs | T05–T09: `action` and `selection_row` share the intrinsic capsule family; fields and actual object/media tiles are content surfaces, not alternate button skins. Legacy compact icon variant is not the ordinary command default; route new commands to `controls::icon_action`. |
| Attached action dropdown (recovered branch source) | #10 pinned wrapper, nav_heading_menu.rs, feedback_theme.rs; identical blobs on #11 | T10: explicit connected width, historical first-open native test passed on #10; existing attached_popup checks measured geometry only; not main or full picker parity. [Evidence](../../../experiments/046-tzaim-source-recovery.md) |
| File target | src/components/file_target.rs | T04/T05/T09: full 144pt tall click/drop zone, quiet resting rail, focus/drop stroke, host owns picker and validation |
| Glass/optical primitives | src/materials.rs, src/materials/optical.rs | T06/T15: inset, popup, selected rail, highlight/rim and material geometry; not standalone popup widget or real blur |
| Skeuomorphic material specimens | src/materials/skeuomorphic.rs, examples/tactile.rs | T15: cached brushed metal, lathed dial face and bounded recess; [construction reference](SKEUOMORPHIC.md); candidate, native/visual gates pending. |
| Completion and tactile gestures | src/components/flat.rs, src/gestures.rs | T08/T13: staged #16 solid circular completion, fixed hit, free drag regions, ghost and insertion gap, reduced-motion rejection; legacy checkbox retained as distinct multi-selection variant |
| Motion | src/motion.rs | T08/T11/T13: local capsule bounds, tap/hold/hover and easing; old hover_lift is not general tiny icon default |
| Shared capsule progress/slider rail | src/components/progress.rs, src/components/value_slider.rs | T12: corrected fixed-diameter masked fill, exact leading edge, zero/full single shape; [portable observation check](../README.md#progress-and-slider-rail--fixed-diameter-mask); staged native fixed-diameter mask correction (paint, slider, optical rail, progress action); Rust gates pending |
| Scroll | src/scroll.rs | T12: 4+6+4pt egui reserved lane, corner inset capped on short panel; portable panel-track check; staged #16 chrome-aware vertical scroll and edge_insets helpers; actual scroll input belongs to framework |
| Rounded 3D viewport | src/components/viewport.rs at 4e0b315; ../verify/geometry.py | T12: bounded radius, conservative projected-content scissor, separate full-bleed rounded texture path; scissor observation check only |
| Ambient veil | src/ambient_veil.rs | T15: mirrored top/bottom paint-only depth |
| Native window | crates/tzaim-window/src/chrome.rs, src/glow/, shaders/ | T16: native drag/double-press, free spans, resize zones, final coverage and optional frost; platform proof separate |
| Paper and disc visuals | src/materials/paper.rs, src/visuals/disc.rs | T15: deterministic repeatable texture, optional disc paint/rotation; pixel acceptance separate |
| Elevation | src/elevation.rs | T15: joined versus floating shadow roles |
| Native reporting | src/components/progress_action.rs, ring_chart.rs | T07/T12: job lifecycle with shared flat capsule height, semantic palette and body type, plus annular mesh. Host owns real progress/cancel; no app-local control skin. |
| Navigation/list/overlay | src/components/navigation.rs, edge_navigation.rs, dense_list.rs, dismissible_overlay.rs | T04/T08/T11: route/list rendering and transient interaction |
| Flip clock and bus diagram | src/components/flip_clock.rs, bus_diagram.rs | T13/T14: native example components; later variants pending |
| Native platform services | crates/tzaim-platform, crates/tzaim-window/src/{caption,file_drop,file_drop_wayland,resize_work,resize_probe}.rs | T16: folder open, caption, file drop and resize; actual OS evidence separate |
| Native runtime observation | tools/ui_runtime_evidence.py, tools/tests/test_ui_runtime_evidence.py | T17: supplied measured feedback; no capture provenance proof |
| Gallery | examples/gallery.rs, crates/tzaim-window/examples/window.rs | T17: real native previews, not desktop acceptance |
| Static source audit | tools/ui_role_gate.py, tools/ui_role_rules.json, tools/tests/test_ui_role_gate.py | T17: 30-rule compatibility implementation (UI001–028, UI029 and UI034); no source execution, no visual proof; old schema IDs retained |
| Already extracted comparison | ../../../tools/verify/COUNTED_REGRESSION.md | Reuse existing ADF counted-regression candidate; no second extraction |
| Visible action ownership | src/action_audit.rs; ../verify/action_ownership.py | T04: actual canonical command and effective target in one composed frame; portable observations verified, native instrumentation pending |
| Structural layout roles | src/layout.rs at 4e0b315; ../verify/geometry.py | T03: structure zero-gap, controls/metrics own spacing; recursive partition observations checked locally, native layout/paint not yet admitted |
| Sidebar disclosure motion | src/motion.rs (SlideSidebar) at 4e0b315; ../verify/geometry.py | T11: reversal from sampled phase, fixed content width and sibling allocation, effective hit bounds; portable trace checker, not native motion or input proof |
| Exclusive selection motion | src/motion.rs (RailMotion), src/materials.rs (paint_rail), src/components/segmented.rs at 4e0b315; ../verify/geometry.py | T08: one semantic key, one active face, local x/width interpolation, immediate parent translation; trace checker only |
| Portable geometry | ../verify/geometry.py | T03/T08/T10/T12/T13: measured geometry only; see ../README.md |

Remaining source slices not in the staged snapshot: attached dropdown (recovered in branches #10/#11), complete disclosure/sidebar widget, diagnostics, centered empty, segmented grid, newer motion variants, native lint, experimental renderer and reference gallery-related extensions. The staged main implementations above are not yet admitted; source and actual native/consumer evidence remain distinct. Some have code in unmerged PRs; see branch census. Do not turn their absence from main into a request to reimplement blindly. prior UI reference and other reference examples are historical/conditional, not a live dependency or another implementation inventory.

## Recovered example/shared components — pending module activation

The exact #11 source files are present under `rust/src/components/`: `alert_dialog`, `card`, `composition`, `content`, `context_menu`, `data_display`, `dates`, `dropdown_menu`, `feedback_action`, `feedback_theme`, `file_input`, `forms`, `layers`, `list`, `markdown`, `media`, `more_menu`, `nav_heading_menu`, `rich_composition`, `selection`, `status`, `tab_list`, `table`, `text_layout`, `toast`, `tree_list`. `rust/src/contract_gate.rs` and `rust/tools/tzaim_lint.rs` preserve native lint. Do not treat presence as a compiled API; see [receipt](../../../experiments/053-tzaim-branch-component-recovery.md).

## Workspace and chrome helpers (#16)

- `edge_hud`: top/bottom hover chrome, keyboard reveal, centered button layout and content clearance; host owns input arbitration.
- `heading`: common vertical center for wrapped title/shortcut and symmetric month controls.
- `silhouette`: rounded horizontal chord for material rows; not a GPU clipping implementation.
- `slide_sidebar`: fully retracting 280ms left-panel variant and independent toggle; distinct from `motion::SlideSidebar` 200ms collapsed-rail variant. Outside-press helper observes, does not consume input.
- `status_bar`: bounded transient queue, shared Ambient Veil, no layout/input capture.
- `workspace_anchor`: fixed root-relative action bounds.

Source identity confirmed, module declarations added; native build/interaction unverified.

## Recovered native API registration (053)

15 recovered #10/#11 component modules are now declared in the shared Rust component root, including the attached dropdown, dialog/toast, file input, card, list/tree/table, tabs and internal feedback helpers. The workspace theme and adapter-specific geometry/typography roles are restored from #11; the original 32pt flat actions and 28pt classic/workspace variants remain distinct. Source linkage is not a native build result. Remaining #11 composition/content/date/form/layer/media/markdown/selection/status/reporting modules and native lint remain collected but unregistered pending reconciliation.

Distillations 054–055 supersede the prior unregistered-source status: all 26 recovered component modules are declared, two behind `markdown`; native lint uses optional `native-lint`. Native build and scoped parity remain deferred.

Distillation 056 adds explicit animated/stacked progress APIs and compact/stacked split-flap feedback variants; existing immediate/disabled contracts retained. Native verification pending.


## Scoped extraction from an existing consumer (candidate)

For authorized design refactoring, compare the actual component callsites, state ownership, interactions, theme/locale/size variants and tokens against Tzaim's current component map. Repetition is a discovery signal, not an extraction threshold: equal appearance can hide distinct commands, and one mandatory fixed role can already warrant reuse. Group by intended role and behavior, then classify existing shared owner, genuine missing variant or distinct local implementation. Prefer existing typed construction APIs; preserve host-owned state and the native input path.

For a justified extraction, freeze affected consumer inventory and required behavior, choose the smallest shared API/variant set, migrate only authorized callsites, verify real build/render/input and preservation at the existing owners, and retire redundant implementations only after replacement proof. Use the existing change-impact, design-alternatives and retirement owners when needed. Do not infer shared semantic tokens from coincidentally equal numbers. No compulsory three-use threshold, new component catalog, or automatic refactor. Compare against T18 and the semi-automatic frontend chain; fixed affordances remain mandatory.
