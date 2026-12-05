# Tzaim Playground — private preview candidate

The same gallery closure runs on desktop and WebAssembly. The browser uses
eframe's Glow/WebGL backend; no parallel JS widget implementation, backend
service, or consumer pin changes. The scenic switch remains a design specimen
and does not replace the canonical T05a theme switch.

From `packages/tzaim/rust`:

```sh
bash web/build.sh
python3 -m http.server 8080 --bind 127.0.0.1 --directory target/tzaim-playground
```

Open http://127.0.0.1:8080/ or host the generated directory with a static HTTPS
provider serving WASM as application/wasm. The local Python server only delivers
files for preview; the app itself requires no backend.
If generated, `playground-offline.html` embeds the WASM and glue and is intended
for double-click use, subject to actual browser acceptance. A static build or
offline bundle alone is not rendered/input proof.

CI: private downloadable Actions artifact `tzaim-playground`; runner and build
logs establish only what actually ran. ADF is private and the Rust adapter has
no distribution license selected; no public Pages publishing or external
redistribution was enabled. Future deployment requires the owner's approved
visibility and hosting settings. Visual/input review remains distinct from
build success.

## Deferred direction: Live Playground

Owner decision (2026-12-02): keep the concept and the current offline
gallery; do not implement the live editor now.

Goal: a private, backend-free Rust UI playground that preserves editable
original `.rs` source, compiles changed Rust to WASM inside the browser,
and replaces the preview without rewriting widgets in JS. Retain the last
successful preview when compilation fails and expose actual diagnostics.
Precompiled egui/Tzaim dependencies and caching are proposed optimizations,
not demonstrated capabilities. Full app-state hot reload is not assumed.

Potential research inputs: [Rubrc](https://github.com/oligamiq/rubrc)
(browser Rust toolchain candidate), [Rustd](https://github.com/DioxusLabs/rustd)
(browser compiler candidate). Neither is adopted or verified for this use.
On explicit resumption, evaluate toolchain compatibility with the pinned
egui/eframe versions, Cargo dependency resolution, wasm-bindgen linking,
browser resource cost, source persistence and actual edit-to-render behavior.
Keep the current offline gallery independent of this experimental path.

Current evidence: CI run 46721514687
passed the native and WASM jobs at commit
`d219ef773617f267ce2a3a2d151cc44df6f3ab38`.
The owner reported that the downloaded single HTML opens in their browser;
this is user-reported acceptance, not an independent visual/input test.
The live compiler/editor has not been built or tested. No new dependency,
capability registration, public deployment or automatic follow-up is approved.
