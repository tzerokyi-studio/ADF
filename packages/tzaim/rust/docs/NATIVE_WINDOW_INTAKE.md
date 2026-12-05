# Shared native window intake

> **Historical receipt.** Historical window extraction receipt. Retain the source and host constraints; use the [current adapter](../README.md) and [portable design contract](../../design/CONTRACT.md) for active guidance. Desktop and consumer acceptance remain separate.

Owner's direction: all Rust frontends should ultimately consume Tzaim, without forcing one visual style or renderer. Private extraction from owner's desktop host app at 71f57fad11ef1bfa9ca43509181e1ab73cff40d5. The design skill Native Glass Window specifies one native root and separate rendering/input boundaries.

| Source | Observed implementation | Framework decision |
| --- | --- | --- |
| desktop host app chrome.rs / window_mask.rs / glass.rs | egui 0.37, Glow, 8 edge grips, double-press vs missing OS release, app-provided browser geometry, SDF rim + 8x8 AA, optional in-app media frost | Use latest desktop host app as baseline; preserve existing pixels, host icons, locale and double-click dispatch. |
| media downloader app window_chrome.rs / window_mask.rs | egui 0.37 Glow; theme palette, leading close/minimize/restore group; narrow resize areas promoted above foreground settings, opt-in QA maximized fixture | Host-owned caption order/theme, preserve overlays; shared geometry and native handoff can fix older drag/release path in later consumer. QA environment remains app-only. |
| media studio app chrome.rs / window_mask.rs | egui 0.36 WGPU, 4x MSAA alpha coverage, persistent 40pt header, optical title baseline, free strip & press state | Do not force Glow or upgrade media studio app as part of this slice. Separate renderer backend; media studio app persistent chrome and title strip variants are future candidates. |

First implementation: `tzaim-window` workspace package; egui-only core, optional `glow` feature; native geometry, input handoff, explicit double press event, configurable edge and root radius, occupied-region subtraction, square-window detection; canonical desktop host app GLSL corner and optional media frost. GPU code retains the current-context lifecycle contract. Window demo is not a substitute for real compositor acceptance. No app media/decoding/persistence/window identity bundled. No WGPU port yet. Future: caption/reveal composition, foreground overlay integration, WGPU backend matching target egui, theme APIs and app-level acceptance. This is a staged extraction, not a claim of full three-app conversion.
