# Scenic day/night switch — unadmitted visual specimen

Baseline: ADF main 2651bbc6176d07005aff4c19b19d9734534f9587.
Owner: Tzaim Rust adapter (tzaim.rust-components), existing shared motion
and theme color helpers; no Rustify binary reconstruction or new dependency.
User-authorized design experiment only. Existing T05a chrome_controls::theme_toggle,
its fixed glyph and size contract, consumers and role verifier remain unchanged.
The specimen is not an app.theme.toggle action and is not an alternative
permitted for production. Admission would require explicit canonical contract
revision and real input/paint evidence.

Native preview: existing gallery, independent boolean value; 144x60 logical
points. 680ms reversible scene motion, 160ms hover glow, reduced-motion snap.
Day cloud banks are layered circular contours, night gradient darkens downward,
crescent is a moving subtraction from the same thumb, glow stays within the
illuminated thumb, no bottom rim glow. Cached procedural texture sampled at
bounded DPI, shared capsule mask, no custom Glow shader or assets.
The host retains the actual app theme state and command.

Verification: component tests for reversal, reduced motion, fixed hit and
disabled state, masked corners, night gradient and localized hover. Run
targeted library tests and build gallery on existing authorized Linux
self-hosted runner. Native runtime visual/input review and portable fixed-role
batch for a real theme-command replacement remain open; source-only work is
not a PASS or released component.
