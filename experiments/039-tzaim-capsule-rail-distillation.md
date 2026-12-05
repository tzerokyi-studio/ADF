# Distillation 037 — Tzaim frontend specialization: capsule rail

Base ADF: e82b37b0ef16dc3d7b2f462251d8fd02f6ffa325. Owner's agreed direction: progressively absorb frontend domain knowledge and implementations into ADF, like an integrated GPU firmware specialization. This analogy does not imply a physical firmware or a separate kernel. Preserve the owner's design profile without imposing its aesthetic on unrelated domains. Keep common semantic invariants, profile choices, and adapter-specific techniques separate; reuse existing owner and contracts.

## 水 / 金 — pinned source and effects

- SKILLS interface-design, blob 4c0a006d9b3ae900ab822b5a50c35da5008d535d: owner hard rule for capsule rails including exact sub-height fill and zero/full endpoints. The existing portable T12 covers the radius and value width but the existing checker only checks radius of individual rectangles.
- Tzaim progress.rs, blob b91a520a9362e1e4c4420c010a8715e3662f6236: fill_rect, capsule_radius, paint_plan and native capsule polygon code. Width is track width times bounded fraction; fill height min(track height,width); left edge and centerline conserved. Full draws only fill, zero only track. Four source native test methods inspected, not executed.
- value_slider.rs, blob ed5aea93bd64e07c5566ab4ad6386766997ba650: actual shared progress::fill_rect and progress::paint callsite. Input interaction, geometry/hold motion and native renderer are residual.
- UNIQUE_ACTION_CONTRACT and action_audit.rs, blob dd8d5949ec7cbb5fe4d66dbcc7b1686bce7b0dc2: inspected and kept as next candidate, not absorbed in this batch.

## 火 / 木 — reuse existing observation owner

Add progress_rail to existing verify.tzaim-geometry, not a new atom, preset, renderer, token family, or kernel rule. Derive a narrow independent check for actual supplied paint-plan observations, not a portable paint engine. Require finite normalized known fraction in [0,1] and positive horizontal track. Intentional difference: out-of-range/invalid fractions are UNKNOWN rather than reproducing the native renderer's clamping or empty behavior. Keep original geometry checks unchanged. Positive track/fill roles and ordered count must match the pinned visible-color variant; the expected fill width, centerline, height and radius are checked with relative-bounded logical-point tolerance. The 1% relative bound is an experimental checker choice to avoid absolute tolerance masking very small fills, not a source requirement or actual-pixel acceptance threshold. Do not synthesize observations from the same expectation and call that evidence.

## 土 — actual Python verification

Python 3.13.5, Git 2.47.3. Local exact base blobs verified: geometry ae01f05e145b46a2d38cc59937c62b56c41a5a06, original test 7d421b5ca82f45a833a55ac9ba1cd01dbd91df40, boundary test 12f075539f85edf103969523db6c6643e2d0f207, tokens 9f99ce58f3f8d0f951ab933e922c1f477c645b49, shared reader 2f1fbc3dcc03317f25d33c79f73ecb786bb73609. Initial development tests on the base show unsupported progress_rail returns UNKNOWN, not a known false PASS on that new kind. New known-answer checks exercise zero, 0.1%, half, full; endpoint overpaint, missing fill, incorrect order, width/height/position/radius mismatch; malformed input; actual CLI mixed PASS/FAIL/UNKNOWN. Final five added and fourteen unchanged methods passed together in 10.351s. Exact final geometry blob 0ee69586864900e2779c3fd20f9c3a16e55fcbe9 and tests 1e4bc3703a47bb32c97122588391eee4317a9169.

Reproduce: python3 -m unittest discover -s packages/tzaim/verify -p 'test_*.py' -v

The small-width vertical pill has a correct individual radius but violates the chosen horizontal progress silhouette; a width-inflated circular fill also has a correct radius but lies about progress. These are constructed observation counterexamples, not an actual native defect. Actual renderer polygon, pixel, DPI, alpha, color, accessibility, native input, real consumer observation and source parity are unverified. Rust toolchain is unavailable in the current container; no Rust build, source copy, installer or downstream pin change. Private migration intent is not a distribution license; preserve the original owner and provenance pending native rights and exact build checks.

## Eureka signal — adapt the representation, not the underlying truth

Concrete mechanism: at a sub-height progress value, enforcing both fixed height and a horizontal capsule can distort the progress width. Native source preserves the semantic width and adapts the subordinate height. In ADF the useful hypothesis is to preserve intent, acceptance and truth while changing the subordinate representation/route when a real constraint makes the ordinary form unsuitable. This is a scoped analogy, not a new general exception to invariants or permission to silently change user constraints. Missing evidence: another domain with a real competing representation constraint, unchanged acceptance and independent comparison to the existing simpler route. Reactivate only when that concrete situation occurs or the owner explicitly asks; use existing Eureka/design-alternatives. Do not add a global mutation mechanism, extra observation loop or required brainstorm.

No new atomic node/preset/kernel change. Next native vertical slice needs exact source rights and compiler/CI evidence, not merely a copied file. Maintain the existing local domain owner rather than a second design library.
