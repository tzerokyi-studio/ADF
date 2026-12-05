# Tzaim within ADF — intake candidate

Purpose: ADF's internal frontend specialization (the owner's GPU-firmware analogy), preserving language-neutral design contracts, scoped executable verification and progressively admitted native implementations. This is not actual GPU firmware. Distinguish reusable interaction/geometry invariants, the owner's aesthetic profile, and framework-specific implementation. Do not load the entire design archive.

| Need | Read/use |
| --- | --- |
| UI design or construction | [Design entry](design/CONTRACT.md#design-entry-and-obligation-disposition) → existing approved reference, tokens, locale and typed component owners; bind only missing/changed conditions |
| Contextual product/platform UX | [UX facets](design/UX_CONTEXT.md) — select applicable facet; fixed owner contracts first |
| Measured web performance bottleneck | [Web performance effects](design/domains/web-performance.md) — selected effect only; existing UI and framework owners first |
| Numeric values, theme roles, actual baseline variants | [Tokens](design/tokens.json) |
| Declarative loading role | [Loading API data](design/quarks/declarative-loading-api.json) — selected stack; T07/T14 |
| Nuxt UI control mapping | [Navigation](design/quarks/nuxt-ui-navigation-controls.json) / [data presentation](design/quarks/nuxt-ui-data-controls.json); selected semantic role only; fixed Tzaim contracts govern |
| Optional palette, font, icon, style, landing or product reference | [Scoped resource lookup](design/RESOURCES.md) — one exact record or bounded discovery; owner tokens/fixed roles win |
| Known non-native or framework-specific domain | [Stack source references](design/stack-references.json) — stack ID → candidate domain only; select effect using the canonical capability menu, then its exact Quark references (WinUI/UWP/Uno: ui-winxaml; Flutter/SwiftUI/Jetpack Compose: ui-declarative; React family: ui-react; Vue/Nuxt/Nuxt UI: ui-vue; Angular, Svelte, Astro, HTML/Tailwind, shadcn, Laravel, Three.js: their own domains). Shared effects remain at linked declarative/web owners. Review status in the Taster ledger; historical detail on demand from Git. |
| Fixed settings/theme | [T05a](design/CONTRACT.md#t05a--fixed-semantic-affordances-hard-owner-approved); use only settings_button/theme_toggle; hard source and observed-role gates |
| Known Rust component | [Rust adapter candidate](rust/README.md) — use its typed API after scoped admission; source snapshot staged |
| Existing implementation or missing component | [Component map](design/COMPONENTS.md) |
| Verify supplied measured geometry | `python3 packages/tzaim/verify/geometry.py observations.json` |
| Check unique visible command ownership | `python3 packages/tzaim/verify/action_ownership.py frames.json` |
| Static findings regression | Existing [ADF counted-regression](../../tools/verify/COUNTED_REGRESSION.md), candidate; no duplicate implementation |
| Intake, status, source revisions, unmerged work | [Intake ledger](design/INTAKE.md) (only during migration/audit) |

## Semi-automatic frontend chain (candidate)

```mermaid
flowchart LR
    F[Project facts] --> R[Existing ADF route]
    R --> A[Framework adapter]
    A --> H[Findings and repair hints]
    H --> E[Authorized edit]
    E --> O[Actual observations]
    O --> V[Portable predicates and mission gate]
    V -->|Unmet| R
    V -->|Complete PASS| Z[Stop]
```

| Stage | Owner / output |
| --- | --- |
| Discover | Existing product/Project Entry facts; resolve missing [design binding](design/CONTRACT.md#design-entry-and-obligation-disposition) only |
| Select | Existing structural path: applicable contract IDs, framework/version and existing adapter |
| Diagnose | Framework-specific source heuristics → file/line, rule, actual snippet, owner |
| Suggest | Reuse typed component/token API; return candidate fix and unresolved bindings; exact safe patches only with demonstrated semantics |
| Apply | Existing authorized Transform; review semantic ambiguity; retain source identity |
| Verify | Design-only: scoped design condition. Implementation: reuse owner proof, rescan affected scope and actual build/input/render as applicable → existing portable predicates and mission gate |
| Continue | Unmet conditions only; reuse valid evidence; stop at complete PASS or bounded blocker |

| Adapter | Source → observation | State |
| --- | --- | --- |
| Rust/egui | Existing Python UI role gate, typed Tzaim APIs → measured widget/event/paint evidence | First pilot: UI039–UI041 component hints |
| JS/TS | Actual manifest/framework, component/DOM/CSS → browser runtime proof | Pending |
| C#/XAML | Actual project/toolkit, bindings/visual tree → native observation | Pending |

Python stdlib is the portable bootstrap (no pip/install step when Python is present); reuse available host parsers and build/runtime tools, report missing ones. Mature deterministic effects may migrate to the existing Rust tooling after same-input/output/error and behavior parity. Keep contract IDs, evidence and CLI compatibility; one canonical rule owner. No second scheduler, generic dispatcher or forced Rust app dependency.

First pilot (read-only source inspection; hints are not edits or runtime evidence):

```sh
python3 packages/tzaim/rust/tools/ui_role_gate.py \
  --root /path/to/app --targets src --suggest
```

Fixed semantic role → shared component API. Ambiguous role → REVIEW. CLI `--suggest`: status + `file:line → API` (or review owner); `--report` preserves detailed bindings and evidence requirements. UI039–UI041 are the initial hard-rule slice; raw rail paint may require role resolution. Existing verdict and verification obligations remain. Other findings retain their review owner. No automatic patch or newly admitted capability. Full project detection, JS/C# adapters, autonomous continuation and Rust parity remain pending.

## Migration scope (agreed)

reference gallery is a reference/gallery, not a required ADF package. Extract reusable component implementations, contracts, lint and meaningful verification fixtures; leave app-specific editor state, persistence and shell outside the production module. The full component map is for structural audit or discovery of missing roles, not a normal execution stage. Prefer direct known component use. Keep a minimal preview or real consumer test for render/input evidence where needed; no requirement for a standalone full gallery in ADF. Preserve existing source and consumer pins until verified migration.

## Native implementation candidate

The existing three-crate Rust workspace is staged at [rust/](rust/README.md), including all original source, lockfile, shaders, examples, rulepack and verification fixtures from Tzaim 4e0b315. Source identity is verified; relocated native build and actual consumer migration are still required. Do not treat the staged copy as a released dependency or start parallel maintenance. [Reconciliation receipt](../../experiments/047-tzaim-native-branch-reconcile.md).

## Instant geometry capability (candidate)

Input JSON schema `adf/tzaim-geometry-observation@1`, nonempty checks array. Rectangles are [x,y,width,height] in logical points, measured by a trusted caller; no screenshot interpretation, no source execution. Examples:
```json
{"schema":"adf/tzaim-geometry-observation@1","checks":[
  {"kind":"flush","axis":"x","first":[0,0,100,50],"second":[100,0,20,50]},
  {"kind":"attached_popup","direction":"down","dpr":2,"trigger":[0,0,80,30],"popup":[0,29.5,80,100]},
  {"kind":"capsule","paint_rect":[0,0,2,4],"radius":1},
  {"kind":"fixed_hit","idle":[0,0,36,36],"active":[0,0,36,36]},
  {"kind":"scroll_lane","reserved_width":14},
  {"kind":"classic_segment_layout","intrinsic_widths":[60,40],"all_icons":true,"available":62,"layout":"compact"}
]}
```
Use flush only for intentional adjacent background regions (not controls or splitters); popup checks geometry only, not shadow/seam/first-frame proof; capsule checks radius only, not fill/0%/pixel proof; fixed_hit compares two measured states, not input behavior; scroll_lane and classic_segment_layout refer to the pinned egui classic variant, not arbitrary frameworks. Caller owns measurement provenance, scope, state and completeness; a synthetic example never proves a live app.

Output JSON and exit codes 0 PASS, 2 FAIL, 3 UNKNOWN. Mixed results preserve each condition; FAIL if any known failure, otherwise UNKNOWN if any unknown. Numerical tolerance 0.01 logical pt is an experimental comparison threshold, not a visual acceptance standard. Python 3.9+ (tests use dictionary union), standard library only.

Verified in isolated container Python 3.13.5: **10 unittest methods passed**, including real CLI subprocess PASS/FAIL/UNKNOWN, positive/negative geometry, narrow/overflow boundaries and invalid/nonfinite/overflowing evidence. Tested file blob SHAs: tokens `9f99ce58f3f8d0f951ab933e922c1f477c645b49`, geometry `153cb565cc1e433f4f3dbcac7d6e42ca58bac4b8`, tests `7d421b5ca82f45a833a55ac9ba1cd01dbd91df40`. Reproduce:
```sh
python3 -m unittest discover -s packages/tzaim/verify -p test_geometry.py -v
```
Distillation 033 additionally routes both CLI JSON files through the existing [shared evidence reader](../../tools/verify/EVIDENCE_JSON.md), requiring the ADF repository layout (including tools/verify/evidence_json.py). Duplicate members, nonfinite numbers, excessive nesting and oversized evidence cannot produce positive decisions through this reader. The observation contract and geometry calculations remain unchanged; the decoded in-process evaluate interface is not a wire-format validator. Four additional test methods and the unchanged ten original methods passed. Reproduce both with `python3 -m unittest discover -s packages/tzaim/verify -p 'test_geometry*.py' -v`. See [actual RED/GREEN evidence](../../experiments/035-structural-correction-distillation.md).

### Text clearance at visible boundaries (candidate)

Existing geometry verifier accepts `kind: text_clearance`, `inner_boundary: [x,y,width,height]`, `ink_bounds: [[x,y,width,height], ...]`, `minimum_clearance: {"left":8,"top":4}` (example only), `complete: true`. Supply complete independently scoped pre-clip ink rectangles in a common coordinate system, not allocated text/line boxes or CSS padding declarations. The adopted role/variant defines minimum distances and applicable painted sides; unlisted sides are not checked. Reports minimum observed clearance per requested side across all ink runs. A negative distance indicates ink outside that boundary. Incomplete/malformed inputs remain UNKNOWN. This rectangular observation is not a rounded-mask, occlusion, glyph extraction, browser capture or accessibility checker; actual rendered evidence and T17 remain necessary. Do not apply to flush structural regions, intentional clipping or unrelated roles by default.

### Ink visibility and composited contrast (candidate)

Use the existing pixel owner `verify/pixel_contrast.py` for supplied, aligned observations. `assess_visibility(required, visibility, size=(w,h), allowed_loss=0, complete=True)` compares independently established required-ink mask bytes (0/255) with actual visibility bytes (0 covered, 128 unresolved, 255 visible). Adopt the permitted loss count explicitly for the role, not as a global threshold; known loss beyond it fails even on partial evidence, missing evidence cannot pass. Return covered/unresolved counts and first covered coordinate. Require the same stable frame/target/scale, independently scoped expected ink, actual clip and paint-order evidence. A transparent hit interceptor, overlapping bounds, a border-only box, or identical RGB values alone do not establish occlusion. Exclude intentional closed states, offscreen/virtualized or decorative material only by actual task applicability; if a required element never paints, do not silently exclude it. The predicate does not collect a browser/native frame or infer visibility from screenshots.

For contrast, reuse `assess` on aligned final painted RGB and unpainted composited backdrop RGB with an independently scoped mask; do not substitute nominal CSS/theme colors for a sampled glass/gradient/photo background. Scope core ink pixels to avoid treating antialias fringes as a color-contract failure. If a layer cannot be isolated without changing layout/paint/time, return UNKNOWN. Coarse sampled contrast is diagnostic only; do not convert a percentile pass or an empty detector report into complete T17 evidence. A valid visible-ink observation does not establish contrast, and contrast alone does not establish visibility or input reachability. No new detector, dependency, mandatory gate or style ban.

### Heading grouping and rendered line measure (candidate)

Existing geometry owner adds two explicitly scoped observation kinds:

- `heading_group`: complete, previous, heading, content (three measured [x,y,w,h] ink/content cluster bounds in a shared vertical flow), minimum_gap_difference (positive adopted separation). Compare preceding gap minus following gap against that adopted value. Include a heading's own kicker/subtitle in its cluster; do not treat it as previous unrelated content. Caller resolves semantic grouping, cards, separate landmarks and run-in headings before selecting this effect. Overlap in vertical flow, or no positive common horizontal intersection across all three clusters, is unresolved. Pairwise intersection with a wide heading is insufficient; a common intersection still does not establish semantic ownership.
- `text_line_measure`: complete, line_widths (ordered actual rendered line extents), maximum_width (adopted measure in the same units), optional minimum_tail_ratio (positive fraction at most 1; multiple lines only). Compare longest width and, only when requested, final width divided by longest preceding width. This is not a character/word count or language-neutral readability rule. Do not request tail balance for intentionally authored breaks, ordinary paragraphs where a short tail is acceptable, or arbitrary compact control labels. A last-word orphan needs actual word/line assignment and applicable writing-system context.

Incomplete or malformed observations remain unresolved; no font-derived estimation, renderer, new global token, or automatic formatting. The caller owns expected constraints independently of measured outputs. These are narrow geometry checks, not proof of comprehension or complete T17.

### Measured ink region and crop retention (candidate)

Existing pixel owner `measure_ink_region(mask, size=(w,h), padding=0, proposed=None)` returns the smallest physical-pixel rectangle covering every selected binary mask pixel, expanded by explicit nonnegative integer padding and clamped to image bounds. An optional proposed in-bounds integer [x,y,width,height] half-open crop must retain every selected ink pixel; report lost count and FAIL on known loss. Empty/invalid mask or invalid crop is UNKNOWN. PASS only concerns the supplied mask, not its completeness or the correctness of segmentation. Preserve disjoint selected pixels (including accent marks, labels and disconnected glyphs); never silently remove them based on component area. Use an independently established target mask; luminance thresholds, alpha, and background difference alone cannot identify foreground on arbitrary glass/photo/gradient backgrounds. Check actual crop and relevant semantic content before narrowing an approved region. Use the existing geometry owner for subsequent rectangle/clearance comparisons. The dependency-free mask helper reuses built-in byte searches/counts rather than a per-pixel loop; if a capture provider already has trusted image bounds/counts, use those directly, without an extra extraction pass. Do not introduce Pillow as a required runtime solely for this operation. The general visibility predicate has a different input (observed visibility mask) and must not require synthesizing a second full-frame mask for a rectangular crop. No automatic element recognition or UI reconstruction.

### Layer order and input scope

Window creation time is not the input policy. For ordinary activated peer windows in one scope, new/activated above old is a useful default. Owned popups/dialogs, active modal barriers, protected/pinned layers and nonactivating backgrounds are exceptions; let native window managers own their actual system policy. Keep visual ordering, effective hit area, event consumption and keyboard focus separate.

| Role | Pointer behavior in the relevant scope |
| --- | --- |
| Modeless tool / island | Own its effective hit area; exposed workspace remains usable |
| Ordinary transient picker | Inside interaction stays inside; configured outside dismissal consumes that event, not a click on the underlying control |
| Modal dialog | Block its declared owner scope; explicit exit, outside dismissal only when allowed |
| Paint-only decoration | No input ownership |
| Native chrome/system | Host-defined, not owned by app scrim |

Opening input must not be replayed into the new layer. Nested eligible transient dismissal targets the topmost owner first. A role declaration is not proof that actual hit testing, pointer capture, focus/IME or OS activation implements it. Focus restoration, Escape arbitration, partial hit shapes, drag/capture and owner scopes across multiple native windows require actual framework/host tests. Do not introduce another input dispatcher merely to express this distinction.

A bounded synthetic policy comparison passes seven test methods: `python3 experiments/fixtures/layer_policy_probe.py` from ADF root. It is deliberately not a production router or native event collector. [Distillation 041](../../experiments/043-tzaim-layer-policy.md).

### Bounded scroll and viewport geometry

Two scoped observation kinds extend the existing geometry owner. They are not new rendering implementations.

- `panel_scroll_track`: supply `viewport` and `track` rectangles in the same logical-point coordinates. For the pinned panel-track variant, keep x and width; inset each vertical end by min(corner_inset, 0.4 × viewport height), using the existing 12pt token. The supplied viewport is the pre-inset track allocation, not the whole scroll content region. The short panel keeps positive track length instead of blindly applying full insets.
- `viewport_scissor`: supply `outer`, `radius`, and `content` (the observed inner rectangular scissor, before intersection with any ancestor clip). The pinned projected-content variant uses r = min(12pt, width/2, height/2) and symmetric inset = min(r × (1 - 1/√2) + 1pt, min(width,height)/2). Only positive inner rectangles are supported. Degenerate dimensions remain UNKNOWN. Full-bleed texture meshes are a different source path, not required to use this conservative rectangular inset.

Examples:

```json
{"schema":"adf/tzaim-geometry-observation@1","checks":[
 {"kind":"panel_scroll_track","viewport":[20,40,4,20],"track":[20,48,4,4]},
 {"kind":"viewport_scissor","outer":[12,8,20,18],"radius":9,"content":[15.63604,11.63604,12.72792,10.72792]}
]}
```

Use observed geometry, not expected-value reconstruction as live evidence. Numerical tolerances are scoped checker choices (at most 0.01 logical pt, additionally bounded by 1% of applicable dimensions for rectangle comparisons). No actual scissor application, viewport texture mesh, orbit/input, scroll drag, hover reflow, pixel or native integration proof. [Distillation 043](../../experiments/045-tzaim-bounded-intake-run.md) records the two sequential verified slices.

### Exclusive selection motion

Use `selection_motion` for the pinned horizontal classic segment rail's actually observed pre-clip selection-face bounds. One stable selected key owns one active capsule, not a separate animated fill for each option. The pinned token selection_seconds = 0.11 uses smoothstep to interpolate both local x and width. A changed key retargets from the sampled current bounds; a same-key change of local target bounds (layout/resize) snaps; a parent-origin translation is applied immediately after sampling, not animated. Reduced motion snaps. No selection clears motion; reappearance starts at the new target.

```json
{"schema":"adf/tzaim-geometry-observation@1","checks":[{"kind":"selection_motion","complete":true,"samples":[{"time_ms":0,"selected":"a","goal":[2,30],"rail_left":10,"capsules":[[12,30]],"animate":true},{"time_ms":10,"selected":"b","goal":[74,82],"rail_left":10,"capsules":[[12,30]],"animate":true},{"time_ms":65,"selected":"b","goal":[74,82],"rail_left":110,"capsules":[[148,56]],"animate":true}]}]}
```

Supply complete request/sample history from initialization, strictly increasing times starting at zero, 2–512 samples. Each row records actual semantic key (or null), independently observed target face's local [x,width] (null for absent selection), rail origin in shared logical coordinates, actual pre-clip active face bounds [x,width] (up to 16 observations; excludes separate hover/focus treatments and material paint passes belonging to the same face), and animation setting. Positive representable bounds required. Initial selection and first selection after absence snap; the same-key changed local geometry snaps even mid-transition, matching the pinned variant. Comparison tolerance is 0.01 logical pt. No assertion about the appropriateness of a supplied key or goal: real dispatch, disabled choices, keyboard navigation, target-face calculation, scroll clipping, material, vertical/grid motion, pixel appearance and unobserved samples need separate evidence. Missing/incomplete history or unsupported values are UNKNOWN. No generated expected values presented as live evidence. [Distillation 042](../../experiments/044-tzaim-selection-motion.md).

### Reversible sidebar motion

Use `sidebar_motion` for the pinned left-sidebar, fixed-allocation variant with a collapsed rail and a sibling workspace. Its 200ms smoothstep interpolates the current reveal fraction to the new target; reversing starts from the sampled current value, unchanged requests do not restart, reduced motion snaps. This does not prescribe 200ms for all animations. The whole content remains full-width rather than shrinking; visible width = rail + (full - rail) × phase. The sibling workspace gets the remaining width immediately. Actual eligible horizontal hit intervals must remain within the visible sidebar.

```json
{"schema":"adf/tzaim-geometry-observation@1","checks":[{"kind":"sidebar_motion","complete":true,"initial_open":true,"full_width":200,"rail_width":40,"total_width":500,"samples":[{"time_ms":0,"open":false,"animate":true,"phase":1,"visible_width":200,"content_width":200,"workspace_width":300,"hit_spans":[[0,36]]},{"time_ms":100,"open":true,"animate":true,"phase":0.5,"visible_width":120,"content_width":200,"workspace_width":380,"hit_spans":[[0,36]]},{"time_ms":300,"open":true,"animate":true,"phase":1,"visible_width":200,"content_width":200,"workspace_width":300,"hit_spans":[[0,36]]}]}]}
```

The caller must independently establish an initially settled state, complete request/change history (including reduced-motion changes), actual sample times and observations, and complete effective hit spans, in sidebar-local logical-point coordinates. Time starts at zero and strictly increases; at most 512 samples and 256 hit spans per sample; fixed widths satisfy 0 ≤ rail < full ≤ total. The content width may be null only at a fully collapsed observation. The checker uses a candidate absolute reveal tolerance of 0.0001 and 0.01 logical pt for widths/hits. Invalid, incomplete or unsupported traces are UNKNOWN. PASS is restricted to supplied samples; it cannot establish continuous-time rendering, actual clip application, hit dispatch, vertical geometry, toggle reachability/focus, viewport resize, overlay event consumption, Escape or click-through prevention. Do not generate observations from the expected formula and claim real UI proof. Source native tests remain distinct. See [distillation 040](../../experiments/042-tzaim-sidebar-motion.md).

### Recursive workspace partition

Use `workspace_partition` only for a declared non-overlapping, fully tiled rectangular structural work area, including any named functional splitter. A parent region's structural children partition its allocated rectangle; leaf regions may contain ordinary padded controls. Do not include transient overlays, content groups, rounded painted silhouettes or anonymous gutters as structural children. Example (nested partitions use the same shape recursively):

```json
{"schema":"adf/tzaim-geometry-observation@1","checks":[{"kind":"workspace_partition","complete":true,"root":{"id":"body","role":"region","rect":[0,0,100,60],"children":[{"id":"sidebar","role":"region","rect":[0,0,20,60],"children":[]},{"id":"handle","role":"splitter","rect":[20,0,2,60],"children":[]},{"id":"editor","role":"region","rect":[22,0,78,60],"children":[]}]}}]}
```

All coordinates are allocated logical-point rectangles in one common coordinate system. Supply consistent observed shared boundaries at an agreed measurement precision. The check treats decimal representations of decoded numbers as exact rational values; it does not silently snap or round coordinates, infer a tolerance, or certify float layout noise as a visual defect. Distinct IDs, explicit children, at least one root partition, at most 512 total nodes and 128 children per node; splitter is a named leaf. Each sibling group is checked for containment and positive-area overlap before coverage by exact area sum. Overlap cannot cancel an uncovered gap. Complete evidence is a caller attestation about all relevant structural partitions; missing subtrees or misclassified gutters cannot be inferred. Incomplete but otherwise valid observations retain known overlap/outside failures, and otherwise are UNKNOWN. Malformed or unsupported observations are UNKNOWN. A passing allocated partition does not prove painted edge coverage, shadows, perceptual gaps, internal content padding, input or native rendering.

The pinned native spacing roles Structure/Controls/Metrics remain separate; zero structural gap is not zero widget spacing. See [distillation 039](../../experiments/041-tzaim-workspace-partition.md). Seven added methods plus the 27 existing geometry/action methods passed. Reproduce using the same package unittest discovery below.

### Progress and slider rail — fixed-diameter mask

Owner correction after distillation 037: the active rail design keeps the fill's height and radius constant. The outer capsule is a clip mask, not just a rectangular clip. Let track width W, height H, normalized progress p, and d = W × p. For 0 < d < H, a diameter-H circle starts left of the track and moves right with its leading edge at track.left + d. Once d reaches H, it is fully inside and stretches into a capsule of width d. Its pre-clip x = track.left + min(0, d-H), width = max(H,d), y/height unchanged, radius H/2. Zero paints track only; full paints foreground only. The visible intersection is not a miniature rescaled circle and its area need not be proportional to p; the leading-edge position encodes progress. This corrects the prior shrink-height variant. The staged Rust adapter now constructs the fixed-cap intersection, pending native verification.

Example at 2%:

```json
{"schema":"adf/tzaim-geometry-observation@1","checks":[{"kind":"progress_rail_masked","track":[10,20,100,8],"fraction":0.02,"mask":{"kind":"capsule","rect":[10,20,100,8],"radius":4},"painted":[{"role":"track","rect":[10,20,100,8],"radius":4,"clip":null},{"role":"fill","rect":[4,20,8,8],"radius":4,"clip":"track"}]}]}
```

The supplied mask and complete ordered paint plan must represent the actual operation, including pre-clip bounds and clip binding. The smaller of 0.01 logical pt and 1% of expected dimension/radius bounds comparison error; the leading-edge position has an additional tolerance relative to progress width so tiny values cannot silently double. Out-of-range, unrepresentable progress and unsupported observations stay UNKNOWN. The historical progress_rail kind is no longer accepted by this current candidate; use the pinned previous revision to interpret historical receipts. This is a known contract change before consumer admission, not silent reuse of old evidence. The check cannot inspect native stencil/mesh, antialiasing, alpha or live pixels.

### Mandatory portable fixed-affordance batch

This is the hard fixed-role slice of existing [T17 acceptance](design/CONTRACT.md#enforcement-boundary). ADF inherits the portable Tzaim contract, not a second UI process. All registered fixed roles must be accounted for; reuse valid unaffected evidence. Language-specific syntax checks are additional evidence, never an alternative. The inherited mission rule now requires `inherited.ui.fixed-affordance` separately from `inherited.ui`. The registered `mission_with_fixed_ui` connection consumes the existing batch result for the independently approved scope digest; the actual host supplies current identity/capture. A batch PASS cannot close other UI conditions.

1. Before accepting UI changes, derive the independent scope from actual app
   command dispatch, routes and reachable states, not from the rendered buttons
   found by the observer. Classify every registered hard fixed role as
   applicable or genuinely absent, with a source/behavior basis. Establish
   the required visible command+target pairs per representative reachable
   frame (locale, theme, responsive size, overlay, etc.). A missing or
   unimplemented control does not make its command absent.
2. Use the shared component adapter for the actual language/framework. Missing
   adapter means an unmet construction obligation; implement and verify it
   centrally under Tzaim within authorized scope, or return blocked. Never
   hand-roll a consumer replacement. Do not force Rust onto non-Rust apps.
3. Reuse valid observations or collect missing/invalidated actual observations from the host (e.g. egui render/input,
   browser DOM/accessible tree plus computed geometry and screenshot/input,
   Python toolkit render/accessibility plus real events). Bind evidence to
   exact subject/revision and independently reviewed scope. A manifest or
   source claim alone is not proof of actual rendering/dispatch.
4. Use the existing common action verifier in batch mode for the required scope (or reuse a still-valid batch verdict):

```sh
python3 packages/tzaim/verify/action_ownership.py frames.json --scope fixed-ui-scope.json
```

Scope schema `adf/tzaim-fixed-ui-scope@1`:
```json
{
  "schema":"adf/tzaim-fixed-ui-scope@1",
  "subject":"example-app",
  "revision":"immutable-candidate-id",
  "roles":{
    "app.settings.open":{"applicable":true,"basis":"actual settings dispatch"},
    "app.theme.toggle":{"applicable":true,"basis":"actual appearance state"}
  },
  "frames":[
    {"id":"light","required":[
      {"command":"app.settings.open","target":"app"},
      {"command":"app.theme.toggle","target":"app","theme":"light"}
    ]},
    {"id":"dark","required":[
      {"command":"app.settings.open","target":"app"},
      {"command":"app.theme.toggle","target":"app","theme":"dark"}
    ]}
  ]
}
```

Evidence uses the existing `adf/tzaim-action-observation@1` schema with
matching `subject`, `revision`, and complete frames/actual UI records.
The scope comes from the independent project/mission inventory, not from
evidence generation. The checker requires exact registry classification
(currently both T05a roles), a nonempty expected-frame set, each applicable
role in at least one expected frame, and settled light/dark coverage for
each applicable theme target. A complete expected frame missing a required
control fails; omitted expected frames, stale/malformed evidence, omitted
registry roles, or unobserved states are UNKNOWN. Visible undeclared fixed
roles/targets contradict the frozen scope and fail. Any actual detected
violation dominates missing evidence. Both modes, exact icon list, one
component owner, visible-text absence, accessible name and containment
are common predicates. Additional registered hard roles must extend the
same registry/checker/fixtures; old scope files become incomplete, not
grandfathered. Proven absence of all roles may close this scoped obligation
only after a complete relevant inventory/frame observation; no blanket
language or project exemptions.

Legacy invocation without `--scope` is only a supplied-frame check, not
the mandatory batch verdict. The batch checks finite supplied data; it
does not itself capture UI, prove observation authenticity, discover all
routes, or enforce host CI. The owner/agent must establish scope and actual
construction/behavior evidence, and wire the batch into the consuming
project's existing verification gate. Reuse unaffected valid evidence only
under ADF evidence identity/reuse rules. No new execution engine.

### Visible action ownership

One simultaneously visible application UI control per actual canonical command + effective target (including meaningful parameters). Count disabled visible controls. Include simultaneously visible toolbars, inspectors, drawers, menus and modal backgrounds in the same composed frame; separate mutually exclusive pages/frames and exclude fully hidden/clipped controls. Different actual commands or effective targets are distinct. Shortcuts, API calls, assistive activation of the same control and OS-owned chrome are not additional app UI controls. A visible app button that triggers an API or shortcut is still UI. Do not create generic suppression or rename commands to evade the check.

```sh
python3 packages/tzaim/verify/action_ownership.py frames.json
```

```json
{"schema":"adf/tzaim-action-observation@1","frames":[{"id":"drawer-open","complete":true,"actions":[{"site":"toolbar/play","channel":"ui","command":"play.toggle","target":"player","visible":true,"enabled":true},{"site":"space-key","channel":"shortcut"}]}]}
```

Each frame ID and each site in a frame is unique and nonempty. UI records require actual command/target identity, visibility and enabled booleans. Supported non-UI channels: shortcut, api, assistive_activation, os_chrome. The caller establishes accurate identities, effective parameters, channel classification and complete coverage of each required state. PASS means no duplicate in complete supplied frames, not that every required state was collected or every necessary action exists. Known duplicates return FAIL even when that frame declares incomplete coverage; missing coverage without known duplicates and malformed frames stay UNKNOWN. Malformed top-level evidence is UNKNOWN. Duplicate frame/site IDs are ambiguous, not independent evidence. Preserve accessibility and discoverability; this is a uniqueness check, not a completeness or UX acceptance check. No automatic deletion, dispatch rewriting, or live native instrumentation.

Fifty-five geometry/action unit methods have now passed together; the optional actual SVG raster probe (CairoSVG/Pillow) also passed. Run `python3 -m unittest discover -s packages/tzaim/verify -p 'test_*.py' -v` and optionally `python3 experiments/fixtures/masked_rail_render_probe.py`. No new mandatory rendering dependency. [Distillation 038](../../experiments/040-tzaim-mask-action-ownership.md).

No measured app data, independent native parity or speed comparison yet. Native source still belongs to Tzaim until verified migration. Do not automatically promote candidates or replace existing consumer pins.

## Main source collection status (058)

The three native crates and recovered component modules now reside on ADF main by owner instruction. Optional `markdown` and `native-lint` expose recovered functionality; CPU rendering is an excluded research crate, not an active dependency. Original Tzaim stays the active verified upstream until deliberate consumer cutover. Current source is not a released or newly compiled workspace. See [intake checkpoint](design/INTAKE.md).


### Interactive motion and explicit-time provider reuse

Use [Motion scoped intake](../../experiments/061-ecc-macro-entry-distillation.md#second-pass--10-motion-interaction-and-media-handoff) for the actual browser provider example; retain Tzaim's existing native motion/token and hit/focus contracts. Separate semantic state, visual transition, layout/hit geometry, pointer ownership and final media time. Essential input and reduced-motion preferences outrank decorative transitions; reduced motion must preserve feedback, final state and accessibility. Use actual platform layout/gesture facilities and stable keys. For interruptions, stop the old owner, retarget from observed state where required, and reject stale async completion by generation/identity; cleanup subscriptions and looping animations at exit. Scope enter/exit ownership to visible relevant transitions, not every conditional element. Native dialog focus/escape/scroll restoration, touch and mouse constrained drag, reorder and derived values were actually tested; live hidden-tab and broader native target behavior remain separate acceptance. Do not install Motion into native consumers. Offline frame-addressable rendering uses [Media](../media/README.md), never uncontrolled UI wall time.

## Fixed-modal focus-cycle observation — scoped candidate

Continuation of existing [T04/T05/T11/T17](design/CONTRACT.md) and [ECC accessibility disposition](../../experiments/061-ecc-macro-entry-distillation.md). No new source review, upstream implementation, standard-specific compliance claim or replacement of native accessibility testing.

`verify/focus_cycle.py:assess(required, forward, backward, opener=..., restored=...)` compares recorded actual Tab and Shift+Tab traversal of one fixed modal state that explicitly requires a cyclic traversal and exact opener restoration. Independently establish the nonempty eligible target ID set and record exactly N transitions from the same initial target for each direction. Each trace contains N+1 observations. None means an unobserved target/trace, not a known absent focus; a known outside target is an escape even with incomplete observations. The complete cycles must visit every required target, return to the start and reverse one another. A known different restoration target fails; missing evidence is UNKNOWN. Applies only to scopes that adopt those precise focus and restoration obligations; a valid alternative restoration target, roving focus, dynamic targets, composite-widget behavior or intentional non-cyclic traversal needs the actual owner contract instead.

Comparison: the existing geometry and action ownership checks cannot distinguish a complete focus loop from a loop skipping an eligible target; counting distinct sites or checking the start/end alone loses directional evidence. Existing browser/native accessibility tooling and owner assertions take precedence if equivalent. This is a single observation predicate, not a new event collector or preset.

Actual local Python 3.13.5: 8/8 unittest methods passed in an isolated directory, covering complete/reversed traversal, trapped targets, escape with missing data, incomplete evidence, restoration, one-target cycle and invalid scope. Tested Git blobs 9a83436af8a87e2a4a5e150b9d35c484cecc8d27 and e79b71c3fe8cb88dd87f1bf0730f2ba296d9f320 match the committed code and tests. Reproduce: `python3 -m unittest discover -s packages/tzaim/verify -p test_focus_cycle.py -v`. Base c1d13a21ecbcbb52f58434eadcb3ed9b17d0de1c. Synthetic observations only; full repository suite, actual browser/native input and assistive technology, group runner, independent agent routing and consumer integration not executed. Candidate unadmitted; no global index or policy changes.

## Locale message compatibility — scoped candidate

Use [T09a](design/CONTRACT.md#t09a--internationalization-from-design) for design binding; this comparator supplies only its scoped implementation observation to existing T09/T17 acceptance.

The existing [T09 contract](design/CONTRACT.md#t07t14-interaction-contracts) already owns locale keys and message grammar. The ECC i18n-sync and Yoruba localization reviews in [the existing intake receipt](../../experiments/061-ecc-macro-entry-distillation.md) identified the same obligations. This is internal maintenance of that existing effect, not fresh upstream review. No second source register, translation engine or new preset.

`verify/locale_contract.py:compare(source, target)` compares exact key sets and named argument sets for already decoded flat string catalogs **using simple Python named-field format grammar**. It uses the actual standard-library Formatter and format_map rather than a new parser. It accepts reordered/repeated arguments and escaped braces; missing keys, added keys, dropped or substituted fields and malformed target messages fail. Unsupported syntax or invalid source evidence remains UNKNOWN; known failures do not erase unknown findings. The caller establishes the actual consumer grammar and scope; equal empty catalogs, for example, establish only equality of the supplied sets, not coverage of application call sites.

Comparison: checking keys alone misses a same-key dropped or renamed argument; calling the formatter alone may accept a message with a dropped argument. The small combined observation is useful for that distinct check, but an existing consumer-native equivalent should be reused instead. A direct in-process invocation is sufficient; no preset or global capability registration pending actual consumer need.

Actual isolated Python 3.13.5 run: `python3 -m unittest -v` in a directory containing only the two files, all seven methods passed. Equivalent targeted reproduction from ADF root: `python3 -m unittest discover -s packages/tzaim/verify -p test_locale_contract.py -v`. Tested Git blobs: implementation 04eb1ad2083f5d4c6b7d9fb9dae3d197a1becec6; tests 601bff2cd71ca9f3bf43293ad795c8dceb4738f0. Baseline ADF 5ab4a713e641c3bce4cae319951a4224ecb5fab1. No Rust, ICU, nested catalogs, plural/select, markup, translation semantics, freshness, real consumer invocation, native rendering or full repository suite verified. No independent agent trial. The project formatter remains authoritative.

## Canonical text preservation — scoped candidate

Internal continuation of T09 and the existing [ECC Yoruba localization and Bengali NLP dispositions](../../experiments/061-ecc-macro-entry-distillation.md); no fresh upstream read. `verify/text_equivalence.py:assess(expected, observed)` compares paired, already-decoded Unicode scalar text values keyed by independently established exact stable IDs. NFC-equivalent values pass and representation-only changes are reported separately; missing/unexpected IDs, changed canonical text, removed accents, variation selectors, joiners, compatibility folding and whitespace changes fail. Invalid inputs are UNKNOWN. Empty inventories compare only their supplied scope. This is applicable only where canonical equivalence is authorized; exact byte preservation, search matching, grapheme segmentation, translation quality and visual rendering have different contracts. No automatic normalization or modification of stable keys.

Comparison: direct byte equality rejects equivalent composed/decomposed Hangul; accent removal or NFKC/case folding can erase distinctions; existing geometry and locale placeholder checks do not compare canonical text identity. Reuse an equivalent native comparison if available; no separate normalization engine or preset.

Executed locally on Python 3.13.5, six unittest methods passed, including Hangul, Yoruba, compatibility characters, emoji controls, unchanged IDs and malformed values. Local Git blob hashes c6f3c02b189737e70baca718ac6bacff25e2caaf (implementation) and 9f0324b7041b03dc0502db8044c6d1eb0a1d22c3 (tests) matched the committed files. Reproduce: `python3 -m unittest discover -s packages/tzaim/verify -p test_text_equivalence.py -v`. Base 46ed198c96ffb01eb2b1e630ae0bb877dd2a9cf0. No actual application/renderer, full repository suite, independent agent or consumer proof. Candidate only; no global registration.

### Shared component proof reuse

For ordinary Rust command roles, use the exact owner APIs in the component map. The owner native tests and strict build run in the existing Tzaim fixed chrome CI route; reuse a revision-bound receipt for unchanged component source, variant, relevant environment and scope. The tactile runtime-lineage candidate `ad8a6659251450db5272a0da69e2e50fc8313982` was verified in run 46941148018: 193 native workspace library tests, strict Clippy, native gallery build and existing Python checks. It is not a desktop or release proof. A consumer checks its actual command-to-component/glyph/target binding, exact revision and composed interaction/layout; it does not replay the owner's tests for every use. The older separate compact flat icon variant and other legacy recipes are not silently admitted as ordinary default components. For a common-role defect fix the shared owner and refresh its proof; for true content/art direction exceptions record the exact local owner and scope. Existing source role audit, action ownership and measured geometry/pixel predicates are the applicable verification routes, not a new mandatory all-rule suite.
