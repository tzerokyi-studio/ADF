# Literature metadata — bounded candidate

Three independent effects, using existing HTTP/browser retrieval and evidence owners. No crawler, scholarly database, persistent search registry or general scientific scoring engine.

## research.query-page

Use `query_url(provider, query, limit=25, page=1, filters='')` for OpenAlex and PubMed ESearch. The caller supplies exact approved public query terms and uses an authorized existing network provider, credentials and current rate limits; no HTTP request is performed by this function. Never send private research material or credentials without authority. `search_page(provider,payload)` returns reported total and observed page IDs separately. Store actual query, observation time, filters, returned IDs and source evidence in the existing task artifact; do not infer exhaustive search from a page. `abstract(index)` reconstructs an OpenAlex inverted-index abstract, rejects missing/overlapping positions and returns empty for absent/empty data; empty is not an observed full text. ESummary/EFetch/ELink, DOI lookup, other providers and live service contracts remain external/residual.

## research.reconcile-records

Pass a bounded collection of Record(source,title,year,author,doi,pmid,kind). One record is a source observation, not an independent study. `reconcile(records)` groups linked DOI/PMID identities, retains every observation and flags conflict groups and possible duplicate pairs using normalized title, first author and year. Conflicting groups are unresolved, not confirmed deduplicated works; title similarity alone is not evidence of equivalence. Source/provider records must be authenticated separately. Do not count multiple publications as independent evidence without study-level linkage. No arXiv/version linking, full author reconciliation or large-corpus performance claim.

## research.check-citation-metadata

`check_citation(claimed,observed)` compares DOI/PMID, title, first author and year. PASS means a bounded metadata match with at least one common identifier, FAIL means an observed mismatch, UNKNOWN means insufficient matched metadata. It does not verify the cited claim, full author list, publication type, corrections/retractions, methodology or research conclusions. The caller must resolve conflicting observations before treating metadata as established. First-author strings are expected in comparable representation.

## Reproduction

```sh
python3 -m unittest discover -s packages/literature -p 'test_*.py' -v
```

Standard library only. Actual public bibliographic metadata were manually transcribed from linked pages; API payload tests are synthetic, not live service verification. Reuse existing verification and discovery contracts for judgment, provenance and limits. Candidate, not admitted. See the existing ECC receipt.
