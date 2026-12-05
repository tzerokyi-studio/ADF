# Distillation 058 — preserve the experimental CPU renderer separately

Base 5004131f7bbd95462a2fd86cb9b6bf6d7f3b0661. Source Tzaim #1, 5 exact original files including native raster tests and optional desktop presentation. Retain the original crate path and manifest; explicitly exclude it from the active workspace. No new active dependency, replacement renderer, or native runner invocation. Original example is a pilot, not a conforming Tzaim app. The rasterizer has separate limitations and unverified platform/visual behavior; don't route production apps through it. No external distribution or new license implied.

- crates/tzaim-render/Cargo.toml: 42b001eef16c627f7999b2b0d249cac642c6fd54
- crates/tzaim-render/examples/cpu_gallery.rs: f0899570b6c3afe4ac1edac76f0c38ecd2c2ab33
- crates/tzaim-render/src/desktop.rs: c4e51ebe21bf8c9be87d0772a78adae1c69e60a9
- crates/tzaim-render/src/lib.rs: 3ff79edcd2951114493c7f40ca2b6f68b9c391ff
- crates/tzaim-render/src/raster.rs: bf6a42b595c4cb8faae17a55fd10cb4c7b5dd28b

Source placement on main is owner-authorized. reference gallery's application/editor/persistence/catalogue remains at its original source by prior scope decision, not a shared runtime dependency. Branch history and immutable source pins remain available. Source presence and module declaration do not establish semantic parity or actual builds.
