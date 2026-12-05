# Procedural paper material — candidate

Reference: https://penna.luruke.com/ (visual inspiration only; original shader and texture not obtained). This is original native Rust synthesis, not a source port or a pixel parity claim.

API: `materials::paper::image()` makes a deterministic 256×256 periodic grayscale tile; `texture(ctx)` caches the repeatable upload per egui context; `PERIOD` is 112 logical points. Host owns tint, rounded mesh geometry, clipping, bindings, text and interaction. Fine grain, pulp fibers and directional relief are static; no per-frame synthesis, new dependencies or assets. host application is the first candidate consumer.

Gallery swatch and deterministic/range/wrap/cache tests are included. Pending native compilation, tests, visual comparison at 1×/2× DPI and downstream acceptance. Not a released component.
