# Search surface — scoped metadata and canonical path candidates

Two independently callable effects in one small library, [search_surface.py](search_surface.py), using Python's existing HTMLParser, JSON and URL tools. Neither fetches a page, runs JavaScript, or makes a search engine verdict.

## observe.html-search-metadata

Use when an already observed decoded HTML response with an explicit single closed head and ordinary well-formed metadata tags needs extraction without a browser. `head_metadata(html)` returns lists of title text, declared canonical hrefs, generic meta-robots content, descriptions and JSON-LD syntax checks in the explicit head. Missing declarations are empty lists; duplicates remain distinct; an unsupported head boundary raises. The caller establishes actual response identity, encoding, source scope and authority. JSON parse success is syntax only, not schema.org conformance, eligibility or content truth. This is a bounded source-token parser, not HTML5 DOM construction, browser hydration, malformed-document repair, duplicate-attribute analysis, HTTP header observation or bot-specific directives. For those effects use the actual browser/HTTP/provider route; do not infer them from this output.

## analyze.canonical-chain

Use when a declared canonical path must be followed across supplied observed pages. `canonical_chain(start, pages)` consumes an absolute HTTP(S) starting URL and a finite mapping of exact page URL strings to lists of declared hrefs. Assumes ordinary page-relative links, no HTML base override, exact URL keys already selected by the caller, no redirects, no URL equivalence normalization or HTTP Link metadata. Returns (status, path). self: terminal declared self-reference; cycle: repeated URL; undeclared: observed empty list; unobserved: target page absent from supplied mapping; ambiguous: incompatible/multiple declarations; invalid: missing/invalid href or unsupported target. A self-reference is not an indexability PASS. A missing page in the mapping is not an HTTP 404. This is a path analysis of a finite observation, not a crawler, URL safety validator, DNS or navigation permission.

Source metadata extraction and path analysis have different input/return/acceptance boundaries despite common SEO intent. They can be used separately or compose through the observed canonical list. Existing browser-runtime-proof remains the actual browser owner; generic subject-map remains generic. No live crawler, engine-specific behavior, rank predictor or automatic remediation.

Run `python3 -m unittest discover -s tools/analyze -p test_search_surface.py -v`. See [receipt](../../experiments/061-ecc-macro-entry-distillation.md#second-pass--3336-search-research-and-competitive-benchmark).
