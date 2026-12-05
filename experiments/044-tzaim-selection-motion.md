# Distillation 042 — exclusive choice, semantic identity and coordinate ownership

Base ADF: dbd41574be429b49ad2eca19577c36dee0b749f4. Continue small internal Tzaim frontend slices, preserving one selected active treatment and separating selection state from parent layout motion.

## Source and effects

Pinned Tzaim main 4e0b315217bd4e48f20336e0d61ad35ce77e973d:
- segmented.rs, blob 791191dd1d717121bba9ad6c24be8155c8be46f8: measured unequal widths, normal/compact/overflow, unique stable keys, caller-owned selected index, disabled interaction/keyboard handling, one shared selection paint call. Two source tests inspected, not run. Existing classic_segment_layout already covers supplied width fallback. Do not duplicate it.
- motion.rs, blob 7cc47d32f3e32fb9badefc970b41c64226fe569a: RailMotion interpolates x and width over pinned 0.11s smoothstep; changes to the key sample current bounds; same-key goal change or reduced motion snaps. Three source RailMotion tests inspected, not executed.
- materials.rs, blob 24955422345e32f1061f6218bd460d46c9646faa: paint_rail computes goal from target face relative to rail origin, samples, then translates by current rail origin; absence clears stored motion; clipping is separate. Early return for invalid/transparent rails is outside this probe.
- Existing T08 expresses stable keys, local coordinates, one capsule and no invented selection. Existing sidebar_motion verifies another variant (reveal fraction and sibling allocation); do not merge unlike state machines into a general animation engine.

## Reassembly

Extend existing verify.tzaim-geometry with selection_motion, a bounded verifier of the classic horizontal rail, not a renderer or action dispatcher. Read the existing selection_seconds token rather than duplicate the duration. Independently supplied complete history from initialization, time, semantic key or null, local target face x/width, rail origin, actual pre-clip active face observations and animation flag. Different key retargets from sampled current bounds; same-key changed goal and reduced motion snap, parent translation applies immediately; null clears. Count exactly one active face for present key, zero otherwise. Distinguish a face from its individual optical paint primitives and from hover/focus. Tolerance 0.01 logical pt, 2–512 samples, at most 16 observed faces per sample, positive representable bounds. These bounds are chosen evidence limits, not universal UI requirements. Caller owns actual valid selected identity, target calculation, completeness, and observation provenance. Source implementation uses f32 local geometry and a host time source; portable observation calculation is not a bitwise native equivalence claim.

## Actual tests

Python 3.13.5. Local prior tested verifier tree copied; verified base geometry blob 25c1c7c549feb4d8ea21622463ca1584f2b24f43, shared reader 2f1fbc3dcc03317f25d33c79f73ecb786bb73609 and tokens 9f99ce58f3f8d0f951ab933e922c1f477c645b49. RED: eight added methods ran against base in 0.935s, seven failed because unsupported kind returned UNKNOWN; malformed case method passed. Not a discovered native regression. GREEN: all 49 package methods passed in 17.646s, eight new plus 41 unchanged. Known-answer synthetic samples: unequal widths, parent origin +100 at midpoint while animation progresses locally, interrupted reversal, completion, same-key resize snap (including mid-transition), reduced-motion snap, no selection clears and reappearance snaps. Negative cases: stale screen origin, frozen or prematurely changed width, duplicate/missing selection face, restart from wrong endpoint, stale selection after disappearance, incomplete/malformed traces and actual subprocess CLI. Fixture includes hand-specified expected observations and one explicitly calculated reversal point, not actual source/consumer render output.

Exact tested blobs: geometry 8e65950fb05d4fba3fbbacf4623b621f70c7d89e, test_selection_motion.py 943846f138bc227b760e24207379ddddba6cf766.

Reproduce:

    python3 -m unittest discover -s packages/tzaim/verify -p 'test_*.py' -v

No new atom, preset, token table, motion engine or kernel rule. Native Rust compiler unavailable; actual native selected-key dispatch, disabled keyboard/IME/accessibility behavior, pixel/clip/material, vertical/grid selection, real consumer observation, independent source parity and full ADF suite unverified. Source and consumer pins unchanged. No new Eureka note for routine work.
