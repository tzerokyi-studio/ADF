# Native feedback regression contract — host application, 2026-11-24

Owner feedback is a regression specification, not a screenshot-only patch. Tzaim is the sole shared implementation and audit authority. host application consumes a verified pin; reference gallery is an optional reference gallery only; do not maintain app-specific copies of these rules. prior UI reference is archived and untouched. reference gallery's current implementation is on PR #10 (81acc829), not main.

| ID | Canonical component / measurable rule |
| --- | --- |
| NAV | components/navigation.rs: 36pt row, 18pt icon, 12pt left/right capsule inset, 8pt gap, label clipping, one local-coordinate moving capsule. Measure actual SVG ink; no reliance on Button image alignment. |
| SLIDER | components/value_slider.rs: 4pt rail, 7×14pt vertical thumb, 1pt radius, 0.85 held scale, native hit/keyboard/numeric semantics, visible proportional accent fill even without hover, no circle. Both flat and settings variants use this owner. |
| VIEWPORT | components/viewport.rs: 12pt radius clamped to dimensions; safe scissor for arbitrary overlays, rounded mesh for a GPU texture; pointer right means projected scene right; reverse legacy host application yaw sign, apply incremental not accumulated delta. Backend-specific projection sign must be checked with a visible point. |
| CHROME | tzaim-window/chrome.rs: rightmost close slot exactly 10pt from top/right; 36pt hit squares extend left at 4pt gaps. Outer frame and titlebar use the same surface; actual seam pixels measured. First primary press sends StartDrag/BeginResize, handoff clears stale pointer; free drag region excludes caption controls. |
| PERF | tzaim-window/resize_work.rs: cheap geometry and compositing follow each frame, heavy scene texture/mesh/blur rebuild at most every 33ms, pending final size wakes without further pointer motion. Do not throttle simulation state or actual native geometry. |

Slider provenance: desktop host app src/video_hud.rs at 4e82b6b706f44c509f9005d58476e0bd093f4180, paint_slider_handle and progress/volume callsites; actual aspect 1:2, pressed compression. HUD thumb visibility differs from editable value slider: value slider keeps thumb visible at rest. Existing settings circle and flat default circle replaced.

## Validation levels

1. Static Tzaim UI role gate UI001–UI029; UI026 rejects circles and UI027 rejects threshold-triggered native grabs. Other new candidates remain review findings. Exact owner sites only.
2. Rust geometry/interaction tests cover nav bounds, fill/handle motion, camera sign/corners, caption spacing, initial input press and coalescing final size.
3. Native measurement gate: `python3 tools/ui_role_gate.py --root APP --targets src --runtime-evidence measured.json --report report.json`. The evidence schema and executable assertions live in tools/ui_runtime_evidence.py; tests use deliberately synthetic fixtures, never as desktop proof.
4. reference gallery is a reference gallery, not an integration target or mandatory acceptance gate. No reference gallery modification is required for shared component changes. Actual native measurements come from the consuming application or the Tzaim test fixture.
5. Desktop resize acceptance initial engineering budget: >=120 measured frame intervals per trace, p95 <=33.34ms, max <=100ms, exact final size settled <=100ms, bounded heavy rebuilds. Record renderer/platform, revision, raw frame samples; test an empty scene and a representative loaded scene, 1×/2× DPI, Wayland and X11 as supported. Diagnose GPU synchronization/readback and allocation churn separately. A pure scheduler unit test is not measured FPS or verified improvement.

Native evidence must come from actual rendering/input instrumentation: actual capsule and SVG ink bounds, slider paint/contrast and fixed hit rectangle, corner pixels and projected displacement, frame seam pixels, 10 first-press native movement trials, release and excluded controls, timed resize trace. The gate validates data supplied by the host; it does not generate or independently authenticate native captures. Without native evidence, source/geometry checks alone are not visual acceptance.

host application still uses egui 0.31; Tzaim uses 0.37. Adopt a versioned compatibility adapter or deliberate egui upgrade rather than falsely claiming the types can be mixed. No host application source was changed in this batch. GPU full-bleed rounded mesh currently approximates the arc with 8 segments per quadrant; renderer AA and actual edge pixels need desktop verification.

## Blank-navigation regression
The row pitch is 36pt, but the actual painted/hit capsule is 32pt (4pt separation). Both selection and row use the same CAPSULE_HEIGHT. Geometry must accept the actual rectangle and the headless render test must emit label text and invoke the icon painter. Geometry-only tests of the larger pitch missed the regression.

## Right-edge navigation and bus diagrams
Primary vertical app tabs live at the far right, before allocating other right-hand panels. Do not duplicate the title/tagline inside the rail. Group headings use GROUP_HEIGHT and an inset rule capped at 48pt, one physical pixel. UI030 rejects common left-primary-nav IDs; host geometry must confirm the actual outermost placement. The orthogonal bus layout owns control-node boundary ports, a reserved routing gutter, row-level branch lanes, and junctions. Test every wire against every node interior, including narrow and multi-row layouts. Actual screen review remains required.

## Resize follow-up: whole-window rendering
The previous resize scheduler only bounds application offscreen target recreation. eframe 0.31.1 WGPU still calls Painter::on_window_resized -> Surface::configure synchronously for every nonzero native size event, even on ordinary text-only pages. Do not claim the offscreen scheduler fixes the compositor. The shared resize_probe records actual update interval and CPU UI work separately, with bounded storage, settle and final size. Compare native Glow (hardware-accelerated GL) and WGPU on the same window/page and hardware; WGPU low-latency queue depth is a mitigation, not a measured fix. This probe is not a presentation timestamp trace. Keep the desktop acceptance gate independent. 
