# Tzaim optional platform services

Consumers choose `tzaim-ui`, `tzaim-window` (optional Glow), and/or `tzaim-platform` as independent Cargo packages. No separate OS pack is needed; target dependencies and cfg select only the relevant code. Cargo source fetching a repository is distinct from linking the individual selected package. Private Git adoption pins a reviewed revision and lockfile; temporary development overrides are local.

## P04 — open a folder

```rust
tzaim_platform::open_folder(folder)?;
```

Existing directories only; absolute native path argument, no shell or command concatenation. Windows uses SystemRoot Explorer; Linux uses the environment's xdg-open (requires a working desktop and normal trusted PATH); macOS uses /usr/bin/open. Successful return indicates process spawn, not visible window acceptance. Missing helper/path or unsupported target produces an error. Native desktop tests are required on each supported OS; unit tests validate path handling without spawning applications. No new third-party dependencies or GUI imports.

Future separate contracts: file chooser (native UI, cancellation and path encoding), reveal/select file, clipboard if not already covered, native file associations. Application-specific playback/metadata/IPC/security transactions remain application-owned. Avoid exporting a generic arbitrary shell runner. No implicit installation or bundled helper executables.

For an actual existing-app OS port, use [Rust cross-platform portability](../../../../presets/rust-cross-platform.md) for the bounded seam and target evidence plan. Reuse this package only for its existing host service contracts; do not add generic app-specific IPC, storage or loader APIs without a demonstrated shared owner.
