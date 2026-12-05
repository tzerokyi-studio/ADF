# Generative media craft intake — scoped candidates, not admitted

Base: ADF `2a69d4f0b62e64c00f262902ae574d7462bbeacd`, branch `intake/generative-media`. User requested separate branch and broad intake, using Taster/Critic/Cooker/Inspector. Cacher queue #90, sources 03 and 04.

- [generative-media-skills](https://github.com/calesthio/generative-media-skills/tree/8c85352d5d75d4dcbe58480bd138e37b9742bab1), upstream MIT, Copyright (c) 2026 generative-media-skills contributors ([license](https://github.com/calesthio/generative-media-skills/blob/8c85352d5d75d4dcbe58480bd138e37b9742bab1/LICENSE)).
- [design-agent/sound](https://github.com/langchain-ai/design-agent/tree/20c44326aa18e4d65e03c5e195432fca5a087e7e/skills/sound), pinned at the Cacher source revision. New code is independently authored from the bounded behavior; no upstream source code, recordings, images, provider credentials or weights copied. No provider installation or commercial calls.

## Taster scope / Critic / Cooker

Read ADF.md, AGENTS.md, Taster, Critic, Cooker and Inspector contracts. Manually compared the actual registry and existing Media owner. Source index reports 153 skill entries (88 providers, 65 production). Retrieved selected excerpts from 24 production entries: 7 audio craft, 9 creative direction, 6 post-production, 2 3D craft. Also inspected design-agent sound SKILL, voice-and-plan, extract-edl, score, score-video and master. The governance path attempted returned 404; exact directory unresolved. This is not a full leaf-by-leaf review or absorption count. Source preflight CLI could not run against a trusted checkout: container Git network resolution failed, connector provides remote file/ref operations only. Do not record absorbed history or full source closure.

Critic compared main and the separate OPUSCAR branch, including its actual `sound.py` functions (onset/peak observation, synthesis, sample zones, sample placement, sustain and room impulse). Existing Media already owns exact time mapping, caption projection, renderer, FFmpeg mix/loudnorm, editable output, sound spotting, 3D authoring and narrative decisions. No duplicate synthesis, mixer, renderer, preset, provider registry or general pipeline. OPUSCAR was not edited or merged.

| Effect slice | Disposition / consuming owner |
| --- | --- |
| Asset transient offset to exact picture contact | New bounded pure planning function `sound_edit.contact_start`; use actual asset observation and existing placement/mix. OPUSCAR observation may feed this after its own merge; no dependency on that branch. |
| Intent-linked bed gain before/under cues, exact attack/release | New pure `cue_ducks` + `bed_gain`; existing provider mix and mux consume the accepted result. Explicit policies, unresolved intents, no fixed mastering target. Strongest concurrent attenuation is an intentional alternative, not exact original automation. |
| Parsed caption structure and reading load | New `caption_qc.check_cues`; explicit overlap policy, maximum prior end handles nested cues, separate structural/readability/unknown outcomes. Use existing interval projection and provider parser. Complete SRT/VTT grammar, style/region handling, rendered visibility and semantic accessibility remain unresolved. |
| Foley/material, V2A segmentation, ADR repair, localization, music and measurement | Six audio/visual craft resources overall under `packages/media/quarks/`; audio recipes are independently selectable via existing Media owner. Reuse actual provider, do not generalize material-specific facts away. |
| 2D rig, viseme/contact, character state | `rig-2d.json` reference candidate; source-free scene authoring and deterministic frame sampling remain existing owners. |
| VFX matte/tracking/plate match | `compositing.json` reference candidate; preserve fractional alpha, distinct masks and camera-vs-plane tracking; actual renderer and output proof remain existing owners. |
| Runtime asset packing and capture | `asset-capture.json` reference candidate; explicit glTF channel semantics, format choice and calibration. Existing importer/renderer and target evidence; no 3D pipeline introduced. |
| Existing cinematic direction, grading, editing, motion/type | Existing Media/cinematic and Animation Production overlap identified in reviewed excerpts. Remaining concrete mechanisms and independent source parity require bounded follow-up. |
| Provider catalog and other production formats/runtime/governance | Index inventory only, unreviewed leaf effects; no automatic provider admission. |

## Inspector / executed evidence

Manual self-application, not independent preset activation/agent trial. Tested exact local copies of the authored candidate files in a disposable folder with Python unittest, not a trusted full ADF checkout. Four pure methods and one actual FFmpeg 7.1.5 PCM provider fixture passed (5/5). The fixture mixes a synthetic constant bed and impulse through the existing FFmpeg amix with normalization off, decodes 48,000 samples, checks every sample within one PCM unit, contact at sample 30,000, -12 dB during the approved duck window, and unaffected endpoints. This is not creative listening, a real speech mix, source automation parity or whole media suite.

Tested Git blob identities:
- `sound_edit.py`: `86f1dfb4c812944ee5e53c76978234a606a4dd23`
- `caption_qc.py`: `b33ddd953faa39b2b439b5f7586e5714e0080784`
- `test_sound_edit.py`: `46af225c01704cfd0d4097dfaf8d82bd0b232e53`
- `test_sound_edit_provider.py`: `517f6fbec6562b992aa8522233d64e38f86c1016`

Reproduce from ADF root on approved host:
```sh
python3 -m unittest discover -s packages/media -p 'test_sound_edit*.py' -v
```

No independent original-vs-ADF agent execution, full source inventory, guarded preflight, inherited CI, actual VFX/3D render or intake admission. No main mutation. Remaining source review and proof stay in this source-linked candidate receipt and the existing Cacher queue; do not mark source 03/04 complete. No new provider or automated runtime required.

## Second pass — full entrypoint triage and bounded owner composition

The pinned index has 153 distinct SKILL.md entrypoints in 25 categories (88 provider, 65 production). Retrieved all remaining entrypoints, examined headings and selected concrete contracts across each category; earlier 24 production excerpts remain partial. Correct governance directory resolved. Every entrypoint has a source-linked disposition in 14 Media Quark files, checked against the independent frozen index in `fixtures/generative-media-entrypoints.json`. The 88 provider records are dated contract references, not installed integrations, current service claims or executable provider admission. The remaining production notes preserve particular format, direction, runtime and delivery distinctions without copying whole upstream skills. No claim of complete leaf-level semantic review, exhaustive bundled scripts/assets, or semantic parity.

Critic: reuse existing timebase/FFmpeg, renderer, animation, approval/retry, manifest/evidence, budget and other established owners; no duplicate runtime or standalone provider per source. Selected deterministic upstream scripts reviewed include ComfyUI graph inspector, HyperFrames timeline auditor, media probe, manifest verifier, QA normalization, glTF inspection and image gateway validation. Full glTF/manifest/parser/provider-specific checks not reproduced here; existing owner evidence and remaining source requirements must be reconciled before closure.

Cooker: registered six bounded atom candidates (contact-start, cue-ducks, apply-ducks, cue-check, comfy-graph-check, clip-metadata-check) and one actual composition candidate (automate-bed, which passes cue windows directly into PCM gain application, refusing unresolved policy). Extended existing Media Edit Proof and Animation Production conditional routes, no new preset. Comfy graph checks use observed class/port contracts, not speculative provider schemas; clip checks use observed metadata and exact frame boundaries, not DOM or render proof.

Inspector: added existing ADF source-intake regression across the 153 paths, batch_plan read-only category plan, canonical lookup/conditional-route regressions and source-free media tests. Prior five passing tests above remain historical evidence for the exact earlier blobs, not new-commit proof. Full trusted local checkout unavailable because GitHub DNS failed; actual ADF CI requested via a draft PR against main, with no merge. See PR checks for observed results; a queued or absent run is not PASS. Source ledger remains PARTIAL (only README and index closed); all 153 leaf lookups remain DELTA. No independent full original/candidate agent trials, complete source parity, admission or provider execution claimed.

Subsequent local bounded execution: **9/9 unittest methods PASS**, including actual FFmpeg PCM fixture, graph negative/unknown cases, exact clip metadata and callable bed composition. Local copies matched remote Git blobs `1b137d90172588ba877dabe6228d4f7808ea4315` (sound_edit), `1eea666f1570330cfc45231bd6fe5e41936d7cb1` (render_preflight), `6fef77fa4c6a4f63b94ce44d264d1074a084a3b2` (test_render_preflight), and the three unchanged caption/test blobs above. All 153 pointers were independently reconciled against frozen index through remote readback (141 + 12 disjoint paths, no extras). Draft PR #96 is unmerged; no inherited workflow result observed at initial check. Main advanced during intake; mergeability false at initial PR snapshot, reconciliation not performed. Local full ADF preflight still blocked.
