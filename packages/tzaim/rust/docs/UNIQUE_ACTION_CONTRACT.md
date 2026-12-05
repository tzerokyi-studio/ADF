# Unique functional action (UX-U01)

One visible functional button per **canonical command + effective target** in a composed screen. Icon, localized text, label, tooltip, position and enabled state do not create a new command. A play/pause toggle owns one stable semantic slot, not multiple visible controls. Disabled duplicates still count. A toolbar and visible inspector/drawer/modal background share a scope. Mutually exclusive pages and fully hidden/clipped affordances do not.

- Different objects, effective parameters, or distinct commands are not duplicates (save best vs save latest; delete motor A vs motor B).
- Keyboard shortcuts, accessibility activation of the same control and OS-owned window chrome are outside functional-button counting. Do not exempt app buttons merely because one is in a menu. Any further exception requires a documented user need and review; no generic suppression flag.
- Every app maps controls to the actual command dispatch identity, registers the visible sites with `ActionAudit` once per composed frame, and asserts no duplicates in representative state tests (idle, busy, hover, drawer, modal, narrow, locale). The two site names are diagnostic evidence.
- This is not a Rust call-graph analyzer: aliases and uninstrumented buttons cannot be inferred reliably. Review coverage of action owners; a source grep of identical call expressions is only a migration hint, not proof. Shared action wrappers should register commands at creation, not only on click. No pixel or native input verification claimed.

host application first consumer: remove duplicate training toggle, environment edit, camera reset, parent picker and import/preview routes; keep one discoverable owner for each.
