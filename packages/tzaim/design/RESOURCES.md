# Optional Tzaim resource lookup — candidate

In: actual resource kind and exact key (or discovery terms); authorization for any subsequent use stays with the consuming owner.

| Kind | Identity | Scope |
| --- | --- | --- |
| palette | product name | Source semantic colors; not a theme default |
| type-pairing | pairing name | Optional heading/body and additional role suggestions |
| font | exact family | Styles/axes/subsets and provider license metadata; no binaries |
| icon | Phosphor name | Export, package-specific metadata and contextual curated hint |
| icon-style | profile name | Optional visual example, fixed roles override |
| style | existing style ID | Existing style-reference Quark, no new copy |
| landing | pattern ID | Optional section sequence and CTA placement examples, with scoped safeguards |
| product | exact product name | Facet/owner, source visual alternatives and classified scope/conditional candidates; no activated rule |

```sh
python3 packages/tzaim/design/resource_lookup.py font --query korean
python3 packages/tzaim/design/resource_lookup.py font --key "Noto Sans KR"
python3 packages/tzaim/design/resource_lookup.py palette --key "SaaS (General)"
python3 packages/tzaim/design/resource_lookup.py icon --key magnifying-glass
```

Product conditions are suggestions: establish actual facts before selecting any applicable owner; unknown is unresolved, and `scope_candidates` never grants feature authority. Deprecated styles are excluded from discovery, but exact lookup retains replacement identity. Style source examples are inert source values, not validated code or automatic token application.

Effect: exact record lookup, or bounded name discovery (literal matches, at most 50). Return: record + source reference, UNKNOWN for missing key, error for invalid input. Read only the selected dataset and return only the needed record; do not inject all catalogs into model context. No remote provider call, automatic recommendation, download or installation. Explicit ranked discovery is a separate callable below.

Owner: [T01a/T02/T05/T06/T09/T17](CONTRACT.md); [tokens](tokens.json) remain authoritative. Existing [pixel contrast](../verify/pixel_contrast.py) assesses supplied actual aligned pixels; resource values do not establish rendered accessibility. Font license metadata is from a pinned provider snapshot; verify the selected artifact license, actual script shaping, fallback and scale. Curated icon row 105 reuses existing contextual semantics: decoration hidden from AT, meaningful artwork named, controls expose actual accessible name/state; one consistent family unless owner requires otherwise. Source icon library preference is optional, not an override of T05a.

Source: [pinned MIT notice](style-references.json) and exact file/blob references in each resource Quark. No font files, glyph artwork, per-row history, or full upstream snapshot copied. Catalog summary counts reconcile to the selected source data; unresolved/excluded families are not candidates. Data provenance and provider refresh/search/export implementations remain separate review.

## Explicit palette derivation

Source: [pinned dark surface example](quarks/dark-surface-example.json). Only when the owner requests derivation, supply exact source palette and explicit replacement surface roles; retain brand and status pairs. Select a ring by declared threshold against the chosen background, or leave it unresolved. The reference recipe is optional; the established Tzaim tokens remain untouched. The [callable](palette_derive.py) reuses the existing opaque pixel contrast evaluator for one nominal sample per pair. Alpha/missing values are UNKNOWN; a ratio is not proof of rendered text, focus visibility, glass composition, component contrast or conformance. No automatic mode selection or fallback brand replacement. The caller retains input identity and changed roles with the approved product decision.

## Ranked discovery

[BM25 owner](../../../tools/analyze/TEXT_RANK.md) and [selected catalog adapter](resource_lookup.py) return keys/scores with caller-supplied thresholds. Exact lookup remains first; no inferred product facts, automatic visual choices, or deprecated style activation. Explicit `ranked_discover(..., suggestions=True)` returns retry vocabulary only on UNKNOWN using the same filtered catalog and thresholds; it leaves matches empty and never retries automatically. Optional `aliases={'대시보드': 'dashboard', 'a11y': 'accessibility'}` and `arabic_marks=True` are passed to ranking and suggestions under the same filtered corpus. Caller-supplied mappings are lexical hints, not product facts; no implicit translation or activation. Optional `min_result_coverage=1` requires all distinct normalized query tokens within each hit, not merely somewhere in the catalog; default zero preserves existing behavior. No automatic domain threshold. Catalog-specific alias calibration, broad query domain inference and relevance remain open; no confidence claim from a score. Existing T01a and design-alternatives select applicable decisions; the source keyword-based rule activation is not imported.

## Explicit token export

[Callable](token_export.py). Input: approved concrete color role names (kebab case), optional single font family per role, and optional explicit CSS spacing strings (px/rem/em or zero). Output: legacy source-compatible typed token JSON with semantic aliases, and CSS custom properties for those same roles. No generated values, mode selection, write, install, or application. Alpha is preserved; actual contrast still needs evidence. Logical pt is not silently converted to CSS px. Source: [design_system.py @ 968fb315](https://github.com/nextlevelbuilder/ui-ux-pro-max-skill/blob/968fb3156775cd86f2b2be8652fa25971b9ecacd/src/ui-ux-pro-max/scripts/design_system.py) build_design_tokens/format_tokens_css (MIT). Current DTCG spec conformance, arbitrary alias graphs, and complete component/multi-mode exports are not claimed. Caller-owned destination and persistence separate.

## Reference specimen

[Callable](resource_preview.py) renders selected color/optional font/spacing token data as standalone HTML with an explicit language and writing direction. Background and foreground required; missing/alpha pair checks remain UNKNOWN. Inspector labels stay legible even if the sample fails. Reuse token export validation and nominal contrast checks; no script, network font fetch, arbitrary markup, file write, auto theme, component claim or browser proof. The existing native preview and actual pixel/interaction verifiers remain separate. Source: [preview.py @ 968fb315](https://github.com/nextlevelbuilder/ui-ux-pro-max-skill/blob/968fb3156775cd86f2b2be8652fa25971b9ecacd/src/ui-ux-pro-max/scripts/preview.py) format_preview_html (MIT). This is a narrower reference specimen, not a replica of its full template.

## Existing decision owner and publication

Reuse the source's useful master/local exception separation through T01a and [mission return](../../../MISSION.md#specification-lifetime-and-return): one existing approved product design owner, local exceptions only when justified, approved values retain their identity. Do not manufacture a parallel MASTER.md, infer page overrides from keywords or create a new storage engine. For authorized immutable export bytes at a caller-selected trusted existing directory, the existing [verified stream publication](../../resource-cache/README.md#optional-streamed-immutable-artifact-publication-candidate) accepts a bounded reader, exact size and SHA-256; it verifies existing bytes and never overwrites a differing artifact. Select a new destination or the actual authorized project edit route for replacement. No auto mkdir, forced overwrite, multi-file atomicity or crash-durability claim. Source [design_system.py](https://github.com/nextlevelbuilder/ui-ux-pro-max-skill/blob/968fb3156775cd86f2b2be8652fa25971b9ecacd/src/ui-ux-pro-max/scripts/design_system.py) persist_design_system/_write_persisted_file; reuse rather than copy its directory hierarchy.

## Public identity routing

`route_identity(query, kinds, suggestions=False, limit=6)` resolves a complete NFKC/casefolded public name, exact key or catalog-listed style/landing alias across explicitly selected kinds. Return canonical kind/key, AMBIGUOUS for collisions (including truncated output), DEPRECATED with recorded replacement metadata, or UNKNOWN. No substring activation, default domain, cross-catalog score comparison, automatic redirect or design choice. Retry hints compare whole public identities and return canonical keys only when requested; the 0.72 similarity floor is a source-inspired heuristic, not calibrated confidence. Exact `lookup` retains its original behavior.

```sh
python3 packages/tzaim/design/resource_lookup.py style --identity Glassmorphism
python3 packages/tzaim/design/resource_lookup.py font --identity "Noto Snas KR" --suggest-identities
```

For explicit multi-catalog scope call the same function with a list of kinds. Reuse the ADF capability domain/role menu for rule discovery; do not add a parallel global keyword router. Source: pinned core.py `_row_identities`, `_exact_row_identity`, `_style_identity`, `_suggest_identities`, `detect_domain`. Broad keyword routing, contained matches and source default-style fallback are not imported; general query routing remains residual. Six mocked-catalog regression groups ran PASS on the extracted function (FNV-1a UTF-16 85a22dbe, test ce57b784 matched fetched text); full checkout unavailable due to DNS. Real-catalog coverage, CLI and CI not yet verified. No admission claim.

## Catalog integrity and recorded provenance

`python3 packages/tzaim/design/resource_lookup.py font --provenance` exposes the selected catalog's existing repository, revision, path/blob identities and record count as RECORDED_ONLY. The shared loader rejects duplicate JSON keys, missing/malformed source pins or license notice, duplicate source paths and empty/malformed record maps; existing product duplicate detection remains. This is a projected-JSON structural guard, not a replica of upstream CSV semantic validation or proof of license/record accuracy. No second manifest or automatic update.

For a requested refresh, resolve the target revision through the existing Skill Taster source-intake and Git provider owners. Compare recorded source identities with actual target observations (or use [source-anchor](../../../tools/verify/SOURCE_ANCHOR.md) in the supported local scope). Same blob means identical file content only; changes require bounded source review, provider license checks where applicable, projected-data validation and authorized replacement. Missing observations are UNKNOWN. Reuse existing publication and edit owners; never refresh automatically from search. Source: pinned `validate_data.py`, `scripts/refresh-google-fonts.py`, `scripts/refresh-icon-catalog.py`. Full semantic checks and refresh execution remain residual.

Evidence: connector file metadata at pinned upstream revision 968fb3156775cd86f2b2be8652fa25971b9ecacd matched all 10 distinct recorded source blobs for the eight resource catalogs (2026-11-30). Scoped comparison to observed upstream revision 8dcc92c1970fa40d204dcdcce42bda9862371501 returned one additional commit and 11 changed paths, none under src/ui-ux-pro-max/data/; this is not a latest-version guarantee or semantic parity. Six isolated Python unittest groups passed on the extracted loader/validation functions (FNV-1a fe0138d7, verified against fetched text of blob db62594b12d50d8ba415c6e59b6c46f573c6b3d0); fixture harness used temporary files and equivalent local FILES mapping. Repository test fixture authored separately; full-checkout CI, real-catalog loader execution and independent admission remain unverified.

## Projected font/icon refresh review

`review_catalog_refresh(kind, before, after, expected_count=...)` accepts two explicitly supplied projected font or icon catalog objects. Reuse the existing source pins and record population checks. Validate provider identities, font license/category/variant/date/list fields, icon names/components/codepoints/categories/tags/version fields and curated metadata shape. Expected population is independently supplied by the caller. Duplicate icon codepoints are permitted (nine repeated codepoints observed in the existing catalog); duplicate component identities are rejected. Empty font subsets are allowed, not evidence of script support.

Return UNCHANGED or REVIEW_REQUIRED with added/removed identities, changed fields, protected changes (font license/styles/subsets; icon component/codepoint/curated), source/provider and top-level metadata differences. Invalid inputs raise ValueError. This is an explicit read-only review before authorized replacement, not raw upstream acquisition, a migration or automatic publication. Reuse existing source-anchor, provider, publication and project edit owners. Provider metadata is recorded identity, not actual binary license proof. Source: pinned `scripts/refresh-google-fonts.py` (validate_catalog/change_report) and `scripts/refresh-icon-catalog.py` (normalize_catalog/validate_curated); the projection is narrower than upstream validation.

Evidence: seven isolated Python unittest groups ran PASS using the exact added function and existing helper bodies (FNV-1a 32bd7aee and 6b56ec4e, respectively); fixture text matched after substituting the local module import. A separate JavaScript check of the fetched current record fields found zero violations of the corresponding row predicates across 1,934 fonts (blob 82592f6f7d8823207f6b676fd6822272b114fc3e) and 1,512 icons (blob 06ee5c219d5738daa3d6a346d306b22e8f61ffb7). This is not a Python full-catalog run, fresh provider download, paired parity or full CI. Checkout unavailable due to DNS. No actual catalog changed.


## Observed design-system reconstruction (candidate)

For an authorized documentation or design-refactoring mission, establish the existing normative token/component source first. Read only relevant theme values, component definitions and their uses; where available, collect actual computed or rendered values in independently scoped representative states. Return the semantic role, canonical value/unit and identity, actual consumer/variant/state, observed value and provenance, and classify match, unresolved observation or potential drift. Do not convert source frequency or observed mismatches into new normative values. Preserve existing palette/type/spacing/shape/material/motion roles and distinct state semantics; missing observations are not invented defaults.

Reuse documentation-reconcile for descriptive versus normative conflicts, existing token export for supported projections, and the component map for authorized consolidation. An interoperable DESIGN.md representation, if explicitly required, is a derived projection of the existing canonical owner, not a second token authority. Unsupported fields (such as native motion, focus, shadow, material) remain at their actual owners with explicit loss reporting; do not silently approximate or duplicate values. Actual format adapter and round-trip preservation require separate proof. No new file format or generator is introduced here.


## Reference typography and palette measurements (candidate)

For a raster-only approved reference, prefer actual known source metadata/font assets when available. Otherwise measure explicitly scoped glyph bounds, line spacing and ink coverage; keep physical pixels distinct from declared font size. Compare plausible licensed, locally available candidates by rendering the same known text, script, weight/axes, scale and layout under a comparable renderer. A raster resemblance is a ranked candidate, not font identity; insufficient text, mixed faces, unclear script, blur or unknown rendering conditions remain unresolved. Do not assume a Latin-trained fingerprint transfers to Hangul/CJK or infer an exact family from glyph height. No automatic OCR, font download or new fingerprint database is introduced.

For color, distinguish opaque surface/ink samples from composited gradients, antialias edges, transparency and photographic material. Observed dominant colors are descriptive, not normative palette roles. Use the existing palette derivation/export and pixel contrast owners once semantic roles and input scope are established. No new color clustering or font-ranking engine claimed.
