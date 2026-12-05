# Distillation 048 — chrome-aware scroll track construction

Base ADF 0dc684568e0acf2373316f0aae36c2cc07c57342. Source Tzaim #16, blob 2d865e45824dd5203cd0c0e6d66c77e4e087e6ed. Recovered the existing vertical/vertical_with_insets/edge_insets APIs into the current scroll owner, rather than recreating an independent scrollbar. Existing track and native style unchanged; preserved the upstream edge overlap test and current short-panel test, and added asymmetric short-panel coverage. No dependency or new preset. The native helper insets the actual scroll-bar rectangle, not the content.

Source-level reconciliation only; native tests are staged, not executed. ADF lacks an established runner workflow and this host has no Rust toolchain. Existing portable panel_scroll_track observation remains scoped to the symmetric variant, not a proof of actual native hit geometry. Further independent source intake may continue on this feature branch; no main promotion.
