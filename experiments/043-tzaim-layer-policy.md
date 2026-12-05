# Distillation 041 — layer order is not input monopoly

Base ADF: 47ff479b04537ceac06866fdc08051978abffe36. Owner asked whether correct window definitions make input ownership structural, and proposed new windows appearing above older windows while recognizing independent island tools. Treat that as a hypothesis, not an approved universal invariant.

## Source

- SKILLS experience-patterns, blob d88b3e2d24bd4f0d20ac9652ec61a4e270a394f3: settings sheet is exclusive, simultaneous docked inspectors differ; native caption remains available; outside-dismiss layer consumes input, nested topmost exit, opening-frame isolation and parent-state preservation.
- Tzaim dismissible_overlay.rs, blob d4406c206b34df4678c1884bd6ed100f0bbf5b21: foreground area, client scrim excluding native titlebar, outside-panel click and Escape. Existing headless tests concern geometry/closure invocation. They do not establish nested event arbitration, modal blocking across native windows, or focus restoration.

## Small discriminating comparison

Fixture is a manually authored Python single-client model with ordinary tool, transient popup, modal and paint roles, rectangle hit regions and recorded action/dismiss effects. It is not an actual Tzaim implementation, GUI dispatcher or native policy. Two deliberately simple comparison policies (always append above every layer; always route click to top layer) expose why recency and input are separate. The candidate model preserves same-tier new-tool-above-peer, inserts ordinary tools behind an active modal, permits independent tool and workspace hits, handles only one dispatch per click, consumes configured popup outside dismiss, closes only the top eligible nested transient on Escape, and ignores paint-only layers for input. Native caption coordinates are returned to host rather than claimed as app-owned.

Seven unittest methods passed under Python 3.13.5:
- New peer above old: overlap hits newer ordinary tool.
- Island outside click: workspace edits, island remains independently operable; top-grabs-all would select island.
- Modal then new ordinary tool: newest-above-all would place tool above modal; candidate preserves modal boundary and no underlying action.
- Popup outside dismiss: one click closes popup without operating underlying island; next click operates island.
- Opening click is not replayed, inside selection does not dismiss.
- Child popup Escape removes child alone, unrelated transient rejected in this model.
- Paint-only veil doesn't intercept; caption input belongs to host.

Exact fixture blob 75dbfee6e009beb76b4f25e6f67951ef88e94d6e. Reproduce `python3 experiments/fixtures/layer_policy_probe.py`. These are actual executions of synthetic handlers, not empirical OS/window-manager results, independent source parity or proof of optimality. Comparison policies are intentionally simple straw models for these explicit acceptance requirements, not claims about real window managers.

## Disposition

Refine T11 in place. The useful default is newer activated ordinary peers above older peers in the same permitted tier, constrained by ownership and modality. Nonactivating creation, explicit pinned layers, native/system layers, multi-window modality and focus policy are exceptions/host authority, not a global chronological invariant. Separate input by role and effective hit region instead of treating topmost paint as blanket input ownership. In production prefer the native framework's mechanisms and actual semantic types; don't add a duplicate event bus or window manager. The fixture uses a stricter single active transient chain and rectangular, one-shot click model; unrelated branches, owner subtree activation, click-to-raise existing tools, focus restoration, keyboard/IME, pointer capture, disabled controls, rounded hit geometry, real asynchronous event sequences and actual native exit controls remain outside the proof. No universal new rule beyond the scoped candidate, no new atom/preset/kernel, no consumer pin or native code change.

No new Eureka candidate: this is directly requested design clarification and bounded comparison, not a speculative backlog item. Native compiler/GUI unavailable in the environment; full ADF regressions and actual Tzaim event tests not rerun.
