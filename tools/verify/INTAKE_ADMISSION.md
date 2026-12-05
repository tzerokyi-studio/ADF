# verify.intake-admission (土) — scoped registration consistency

**Input:** proposed existing source-intake index, approved historical baseline, trusted ADF checkout.

**Entry:** a new or changed absorption history claim, or CI verification of the existing index; ordinary source lookup bypasses this node. Preserve every exact frozen historical receipt and its classification. No source review, source installation, agent grading, authority or registry write.

**Effect:** check new absorption history against actual canonical capability IDs in [capability Quark](../../capabilities.json) or exact registered kernel entries in the same Quark. Use the existing [source lookup parser](../analyze/source_intake.py), bounded JSON reader and existing owner verification. Do not infer ownership from file path prefixes. A provider-only receipt is not an absorbed capability. Unchanged legacy rows are historical, not proof of semantic parity.

**Return:** PASS/FAIL/UNKNOWN with scoped obligations; PASS establishes structured registration consistency only. Removed, rewritten or reclassified historical receipts and observed proof loss are FAIL; missing, invalid, stale or unresolved evidence is UNKNOWN. Both non-PASS block closure of the affected claim. Actual owner meaning, correct proof scope, source-free reasoning, authority, evidence identity/validity and dependency choices stay with the existing [verification](../../VERIFICATION.md) and [Skill Taster](../../presets/skill-taster.md) contracts. No generic runtime or automatic promotion.

## Proof route

For each new distilled entry the existing `admission` field declares:

| Field | Meaning |
| --- | --- |
| kind | reasoning / composition / executable |
| disposition | reuse / strengthen / new |
| effects | independently frozen source-linked effect IDs |
| owners | exact canonical local capability IDs, or exact kernel entries in the canonical capability Quark |
| proof | object with kind and repository-relative path |
| retained_dependencies | explicit external dependency list; alternatives and justification in existing intake receipt |

For reasoning/composition, proof kind `skill-parity` consumes the existing paired evidence schema with exact required_effects and coverage and verdict PASS. Perform actual source/candidate trials without the upstream prompt/skill/orchestrator in the candidate arm; compare natural routing if claimed. For executable effects either use existing paired evidence or `owner-verdict`, recording the already observed result of a selected canonical Verify owner. No mandatory agent evaluation for deterministic equivalence. The owner receipt uses revision (= entry evidence_revision), scope (= entry scope), verifier (canonical Verify ID), and obligations with gate (= effect ID), verdict and distinct source, candidate, comparison evidence pointers. Each pointer refers to actual observations of the two sides and the owner's comparison. It is a minimal adapter for the existing condition/evidence/verdict contract, not a new grading engine. Do not invent observations or treat the provider's successful invocation as a comparison. Missing required effects stay UNKNOWN; observed loss is FAIL. The interpreter does not authenticate evidence or determine whether the declared verifier is sufficient.

## Invocation

```sh
baseline=$(mktemp)
git show ff239eb7afe38cf7a441567de22c90f5b9d5f0f9:experiments/source-intake.json > "$baseline"
python3 tools/verify/intake_admission.py "$baseline"
rm "$baseline"
```

Existing [source-intake proof workflow](../../.github/workflows/source-intake-proof.yml) composes lookup and admission checks. Branch protection is a host obligation, not an ADF node. Tests: `python3 -m unittest discover -s tools/verify -p test_intake_admission.py -v`. Synthetic test receipts calibrate the interpreter; they do not demonstrate real skill absorption.
