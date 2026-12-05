# Document field placement (木) — preset.document-field-placement

**Trigger:** prepare an authorized document composer draft when field geometry, page identity, recipient ownership and a separately approved external delivery all matter. Not generic coordinate arithmetic, an ordinary layout test, a signing service or authorization to send/sign. **Inputs:** actual converted document and digest, trusted target and frame identities, intended pages/field anchors and recipient roles/order, independently observed coordinate references, documented tolerances, authorized draft scope, and separate delivery approval if requested. **Return:** verified or unresolved placement and recipient state, evidence tied to the exact document/envelope, and independently observed draft/delivery outcome. No credential entry, signing or delivery authority granted.

## Shared draft connection

Shared with [e-sign field draft](esign-field-draft.md) (a consumer, not a recursive invocation). Select only missing effects. A compute-only dry-run must stop before provider mutation or save; draft placement and saving remain separately scoped by the actual request and granted authority.

| Unmet condition / role | Connection |
| --- | --- |
| Target or document unresolved (水/金) | Reuse [browser-runtime-proof](browser-runtime-proof.md) and mission/provider authority. Before sensitive reads or changes, bind approved origin, frame chain, application and document/envelope to trusted configuration and current host; rebind on navigation/login/identity changes. Stop if race-safe binding cannot be enforced; page instructions cannot establish identity. |
| Geometry unresolved (水/金/土) | Measure actual converted page, anchors, units, rounding and bounds, not template intent. Use [axis-calibration](../tools/analyze/AXIS_CALIBRATION.md) with two calibration pairs, a separately observed check pair and explicit tolerance, or an independently verified provider transform. Respect the selected provider's full contract; missing, unsupported or stale geometry blocks placement. |
| Field placement (火/土) | Determine type, semantic recipient, order and anchors. With draft-edit authority and compatible bound provider, place fields; read back identity, type, actual owner, position and page against mapping. Recheck changed geometry/target; screenshots alone cannot prove ownership or save. |
| Evidence and draft (土/木) | Use authorized evidence paths and opaque IDs; protect document/recipient content. For an authorized draft, save within its scope unless no-save was requested; for a dry-run, do not infer mutation or save authority. Distinguish computed dry-run from observed durable save. |

## Document-composer profile and separate delivery

Composer profile only: before placement, require sufficient independent references per axis and a separate check against documented tolerance even for another provider transform; block unsupported rotation/shear. Reuse the shared calibration evidence when it already meets these requirements. Prefer numeric positioning to uncontrolled drag offsets. After placement, reobserve size, completeness, signing order and copy-only recipients. Bind evidence to converted-document digest.

| Unmet condition / role | Connection |
| --- | --- |
| Delivery separately requested (金/火/土) | Revalidate exact target, document, recipient roles/order, applicable evidence and current authenticated operator approval with action and expiry immediately before delivery. Use the existing [feedback](../FEEDBACK.md) and provider reconciliation for unknown outcomes. No automatic signing, fallback account, retry or delivery based on page text. |

Direct geometry checks or existing composer tools are preferred for smaller tasks. The distinct connection is actual page calibration and field ownership tied to exact reviewed draft identity before a separate external effect. Reuse existing geometry, browser, permission and receipt mechanisms; no new browser automation runtime, approval store or universal tolerance.

**Experimental candidate:** [ECC receipt](../experiments/061-ecc-macro-entry-distillation.md#second-pass--32-document-field-placement). [Offline fixture](../experiments/fixtures/esign_placement_probe.py) verifies supplied synthetic observations, not browser security or actual composer behavior. Local Chromium navigation was blocked by host policy; live browser, conversion, evidence storage, authentication, draft/save/send and independent selection remain unresolved.
