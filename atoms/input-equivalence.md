# analyze.input-equivalence (金) — candidate

| Key | Contract |
| --- | --- |
| Input | Input field/type, accepted semantics and actual parser/validator contract |
| Entry | Consequential ambiguity about whether different input forms express the same value |
| Effect | Identify owner-approved equivalent representations; select the existing normalization/parser before validation; preserve meaningful distinctions and original input where needed |
| Return | Accepted equivalence classes, canonical representation, unchanged/ambiguous cases and verification cases |

| Boundary | Decision |
| --- | --- |
| Equivalent under the actual field contract | Accept and canonicalize at the owning boundary |
| Meaningful or ambiguous distinction | Preserve; resolve ambiguity or reject with reason |
| Unknown policy | UNKNOWN; retain original |
| Exact secrets, paths, identifiers, signed bytes | Use the authoritative exact-value contract; no generic trimming, folding or separator removal |

Verify equivalent representations yield the same semantic value, normalization is stable, invalid/ambiguous values remain rejected or unresolved, and meaningful distinctions survive. Phone formatting is an example only; each field owns its grammar. Applies to UI, CLI, API and data ingestion. Reuse existing parsers and validators; no new universal normalizer or mandatory stage. Candidate; cross-domain implementation and comparison evidence pending.
