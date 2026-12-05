# Presentation candidate — bounded browser deck

Two distinct callable effects, using one slide data handoff. No new browser engine, renderer service, policy layer or font bundle.

## presentation.extract-content

Use `extract_pptx(path)` in deck.py with installed python-pptx on a trusted bounded PPTX. Returns ordered slide records with title, body strings, PNG/JPEG image bytes and notes. Unsupported non-text/non-picture shapes and picture formats raise; this is a content extraction/re-authoring route, not pixel/format parity. Text-bearing auto shapes are flattened to text; no PPT, charts, tables, groups, master/layout, crop, animation or drawing fidelity claimed. Caller owns input size, parsing authority and retention.

## presentation.compose-html

Use `render(slides, theme, title=..., lang=...)` in deck.py with a list of slide records. Required nonblank title; optional body list (up to six entries), label, notes, images (up to one PNG/JPEG tuple per slide, max 8 MiB), image_alt. Returns a complete HTML string with inline CSS, JS, text and image bytes, local font fallback, navigation, motion and print CSS. Caller supplies bounded trusted inputs, meaningful image alt, permission for all included assets and notes; HTML escaping does not make private notes private. Notes are embedded in the file, not hidden from recipients. Remove notes from shared copies if not authorized. No external network dependency for generated decks. Theme resources live in themes.py and preserve twelve style directions, not original pixel templates or external fonts. Reuse Tzaim hierarchy, coherence, accessible controls, motion and fit principles without overriding presentation-specific identity.

A count limit is not fit proof: use actual browser checks before delivering; if content overflows, change layout or split without losing content. Existing browser-runtime-proof owns runtime observation; existing design-alternatives owns user-driven visual choice. Direct Chromium print produces static PDF with selectable text; no new PDF engine needed. Do not claim all arbitrary slides fit or original style parity.

## Reproduction

```sh
python3 packages/presentation/proof.py /tmp/adf-presentation-proof
```

Requires authorized installed Chromium (CHROMIUM executable path override), Python Playwright, python-pptx, Pillow and PyMuPDF. The fixture uses synthetic data only and browser-injected generated HTML, with offline context; local-file navigation was blocked by host policy and is unverified. No automatic install. Tested scoped construction, five screen sizes, navigation, reduced motion, basic import, static PDF and density count rejection. See the [existing intake receipt](../../experiments/061-ecc-macro-entry-distillation.md) for scope. Candidate; general runtime, independent routing and cost comparison pending.
