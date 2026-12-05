# Skeuomorphic / tactile materials — Tzaim native candidate

Owner direction (2026-12-03): build realistic hardware-style surfaces, not a brown flat theme. The existing [skeuomorphism style reference](style-references.json) remains the general optional style Quark. This document adds a material construction Quark consumed by the native material module; no parallel design system and no change to the default Ambient Retro Minimalism or fixed T17 affordances. Product selection remains explicit.

## Bounded GitHub reference study

- [AudioUI at 0bc56c3](https://github.com/LuvOnyx/AudioUI/tree/0bc56c3eb4e617d95a1f1703e2c89c27df7cba82), MIT license inspected. `Library/knobs_kbsg.jsfx-inc`: procedural paint and interaction functions are separable; normalized values drive a bounded sweep. Reference, not a REAPER dependency.
- [moogUI at e20c599](https://github.com/acidsound/moogUI/blob/e20c59972cd5bfe9c0940f7178758f09832399c6/moog-knob.js): CSS conic/radial metal gradients, inset rim, pointer and rotating body; useful as appearance research. No license established; no copied code, assets, gradient stops or CSS. Reference only.
- [egui_knob at 708db63](https://github.com/obsqrbtz/egui_knob/blob/708db63910fc4afcf26d5a112410506ea03b04c1/src/widget.rs), repository reports MIT. Native normalized drag/step handling and renderer separation; current library is not a verified compatible dependency. Input research for a later interactive rotary control, no imported source or dependency.

Manual bounded reference review, not a Taster absorption/admission claim. Existing paper grain, optical glass and disc painting already own their effects. The residual is a native brushed cabinet sheet and lathed, anisotropically lit metal control face plus a stepped screen recess. Original equations and implementation, no third-party code/assets. Keep materials under existing `tzaim.rust-components` owner. The source intake index was inspected for these names; no existing entry found. No source-free parity trial or official intake record added.

## Native material contract

| Part | Material construction | Invariants |
| --- | --- | --- |
| Cabinet | Neutral horizontally correlated machine grain, fixed logical repeat period, tint; thin light/dark edge | No per-frame raster generation; bounded repeat tile, no full-window image |
| Rotary face | Recessed socket, ridged skirt, chamfer, circular machining microstructure, angular specular reflection, pointer | Fixed screen-space light, pointer moves independently, one cached texture per context, no input ownership |
| Recess | Dark stepped inset and subtle rim; bounded interior rectangle | No clipping of actual decoded media by material painter; no export effects; no fake video |
| Physical push button / switch | Next residual: distinct raised vs pressed geometry, contact shadow and bevel, material-dependent contrast | One input target; native keyboard/accessibility; no decorative faux command |
| LED / grille | Next: status-driven lens, apertures and shadow; passive grille never acts as a control | No perpetual repaint at idle, status must be meaningful |

Target common light from upper left; avoid unrelated specular highlights that rotate with a marker. Preserve physical texture scale on resize. Prefer bounded cached CPU textures and native painter composition to a heavy 3D scene. Do not enforce a global brown palette. Never use simulated depth as a substitute for control semantics.

## First proof and limits

[Native module](../rust/src/materials/skeuomorphic.rs): `brushed_tile`, `dial_image`, `paint_brushed_panel`, `paint_dial`, `paint_recess`. This is a material-only atom family, not a production knob widget. Existing native flat slider drives the specimen. The [native gallery example](../rust/examples/tactile.rs) composes the effects into an analog cabinet study. No JS, HTML, additional runtime dependency or copied reference imagery.

```sh
cd packages/tzaim/rust
cargo +1.99.1 test --locked -p tzaim-ui --lib materials::skeuomorphic
cargo +1.99.1 run --locked -p tzaim-ui --features gallery --example tactile
```

Tests authored for deterministic raster samples, alpha, cache identity and bounded recess. Actual formatting/lint/link, runtime pixel capture, DPI/material acceptance, and independent evaluation pending at authoring. Do not claim photorealism, performance improvement or media application integration from source. Review visible specimens before promoting or pinning consumers. Next: pressure-sensitive buttons, actual rotary keyboard/pointer input, pilot-light and grille atoms; only then replace media application flat cabinet. The Tzaim fixed-affordance batch remains applicable at actual consumer composition.
