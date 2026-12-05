# Tzaim design audit ownership

Owner decision 2026-11-24: Tzaim owns executable UI rules, role inventory, source diagnostics, component geometry/state/contrast tests and gallery acceptance. SKILLS owns natural-language design policy. Rustify owns language migration and semantic equivalence, and consumes Tzaim audit only when a conversion has UI. prior UI reference remains read-only. reference gallery is the living Tzaim example and gallery.

## Intake and transition

The 25-rule inventory, exact counted owner manifest, baseline/zero-debt mode and negative fixtures were moved verbatim from Rustify revision `df33196959419d0f8b72b2fe334273fce0901107`:
- `tools/ui_role_gate.py`
- `tools/ui_role_rules.json`
- `tools/tests/test_ui_role_gate.py`

The Python helper is a dev-only compatibility bridge, not a runtime dependency or new second source of design policy. Preserve existing JSON schema IDs (rustify/ui-role-*) and UI001–UI025 for current consumers until a versioned migration. The existing native Rust `tzaim-lint` on reference gallery PR #10 (`81acc829`, `src/contract_gate.rs`, `tools/tzaim_lint.rs`) is the target implementation. Reconcile rule overlap, add exact owner/count/JSON/ratchet/zero-debt semantics and negative fixtures to native lint before retiring this compatibility helper. Keep typed i18n, native eframe feature checks and geometry tests already verified in reference gallery. Do not replace those with regexes. No dual independently edited rule packs.

## Consumer contract

Pin a Tzaim revision. Consumer owns target paths, its semantic exceptions and its product-specific state, not the common rules. Existing mirrored copies remain pinned compatibility snapshots only; update them from Tzaim, never Rustify. Source gate and actual native visual/interaction proof are separate.

```sh
python3 -m unittest discover -s /path/to/tzaim/tools/tests -p test_ui_role_gate.py
python3 /path/to/tzaim/tools/ui_role_gate.py --root . --targets src/ui.rs src/ui src/main.rs --owners design/ui_role_owners.json --zero-debt --report ui-role-report.json
```

The main intake is source-only. Existing reference gallery native gate verified at 81acc829 in run 44730896791; combined tool and consumers not yet verified. Merge compatible branch changes only after exact CI and owner visual review.

## Content-first compact controls (owner feedback)
UI026 forbids redundant display-size route/page/window labels (24pt display role or comparable literal size). Use ordinary compact labels for meaningful sections, never duplicate navigation in the body. Exact owner sites may document meaningful data/visualization display values. UI027 rejects file-path/drop instructional labels: the file target itself must support native click-to-select and direct drop; import and validation happen on selection. UI028 inventories sentence-like commands for review; errors, warnings, and necessary help are legitimate. Static heuristics cannot infer UX intent or prove drop behavior; validate actual interaction separately. The new shared file_target owns surface, icon, hover/focus and filename geometry; the host owns platform dialog and typed path routing.

### Import surface and compact actions
Reference: prior desktop app reference @ 7412613b885e8171de0a6494a36bc115808de0ba, src/app.rs drop_panel (large dotted surface and central folder), and desktop utility app @ 9b76f4ef9fb178e70b05d3cf112a8d92b1f0ab04 (native file-drop routing). Shared file_target now has a 144pt full-area hitbox, centered icon, dashed perimeter, separate filename, hover/focus/drop feedback. No instructional sentences. Flat icon actions expose accessible names and compact hover hints, including disabled state; application-specific operations remain host-owned. Geometry test is not OS drop proof.

### Quiet drop targets
Owner feedback supersedes dotted import perimeter: resting drop targets are borderless, use the shared rail surface and muted icon/label/filename ink, and brighten on hover. Only keyboard focus and active file drag get a solid focus stroke. Host chooses the semantic icon for each file kind, not a universal folder. Explicit help/tutorial content is separate from redundant instructional labels on controls. Preserve normal contrast and disabled priority; verify both themes.

## Disclosure motion (owner 2026-11-26)
UI034 inventories conditional sidebar/panel/menu/disclosure visibility for mandatory human review. Review both directions, normalized duration/easing, clipping, current-position reversal, no hidden hit targets, fixed icon hit geometry, synchronized sibling allocation, and explicit CPU/reduced-motion behavior. Static source patterns cannot prove animation is present or missing; do not convert review findings into fabricated visual defects. The shared `motion::SlideSidebar` is a 200ms smoothstep preset; use its logical reveal fraction and visible width rather than animating viewport coordinates. Its tests cover endpoints, reversal, finite settling, widths and snap. Real narrow/wide DPI and pointer acceptance remain separate.

## Quiet icon and inline numeric controls (owner feedback 2026-11-26)

- Standard icon actions have a transparent resting surface, independent hit target, theme-resolved ink and localized accessible name. Hover, focus or press may reveal a subtle circle; disabled never paints interaction feedback. Persistent solid circles are reserved for explicitly semantic primary/emphasis or status controls, not a default icon-button variant.
- An inline slider value is native editable/drag-adjustable numeric text, not a permanent gray input box. Both inactive background channels are transparent; hover and active editing reveal the theme's interaction surface. Standalone text fields and explicit primary actions retain their own roles.
- Shared executable invariant: `components::controls::quiet_surface_tests` covers idle, hover, focus, disabled and both themes; both legacy settings and flat controls use the same resolver/style. Visual screenshot acceptance remains separate. Consumers must use these owners rather than draw their own resting plates.
