# Cinematic domain — reference candidates (unadmitted)

Existing owner: [Media](../../../README.md), via [Animation Production](../../../../../presets/animation-production.md) for unresolved creation work. Direct known effects bypass the preset. Quarks below are data, not runnable atoms, global design rules or independently registered capabilities. Use only the relevant file and record. Stable effect IDs are the existing JSON keys; no parallel index or selector engine.

| Need | Quark | Consuming owner |
| --- | --- | --- |
| Camera movement vocabulary and plate support | [camera-moves](quarks/camera-moves.json) | Shot/scene authoring |
| Shot fields, feeling/task selection, staging, continuity, cuts | [shot-design](quarks/shot-design.json) | Existing animation-production shot design |
| Depth camera, water, sway, energy, sprites, shutter | [depth-effects](quarks/depth-effects.json) | Existing browser/scene authoring; optional depth shader below |
| Plate, depth and mask preparation, starfield | [plate-preparation](quarks/plate-preparation.json) | Existing image preparation/provider boundary |
| Slow motion, rate changes, time-lapse, reverse and freeze | [temporal-effects](quarks/temporal-effects.json) | Media time mapping/selected renderer; no unsupported retime claim |
| Projection, geometry, headless CG and version-specific API facts | [cg-techniques](quarks/cg-techniques.json) | Existing Blender/browser provider |
| Shot match, optional grade and fade | [finishing](quarks/finishing.json) | Existing media edit/reference-style and audio owners |
| Flash scan and contact sheets | [review](quarks/review.json) | Existing media output proof |

Example, from ADF root, exact data access without reading other domains:

```sh
python3 -c 'import json; print(json.dumps(json.load(open("packages/media/chain/animation/cinematic/quarks/depth-effects.json"))["recipes"]["masked_energy"],indent=2))'
```

Camera records live under `camera_moves`; other named technique records under `recipes`. Shot fields and selection tables stay with the shot authoring consumer; their values refer to camera move IDs, not executable routes. Numerical settings are source examples, to be bound and verified against the actual mission. The existing [Media Edit Proof](../../../../../presets/media-edit-proof.md) applies to actual output; no new mandatory gate. The [depthshot.js](depthshot.js) is retained upstream reference implementation, not an admitted node or approved runtime; validate assets, GL support, limits, frame determinism and output before reuse. No auto-installation or external calls; model weights have separate licenses.

## Source and remaining proof

Source: [cinematic-skills at 0e5b3fe575740cd022d9ffdec7b7568684c885a5](https://github.com/AustinZ21/cinematic-skills/tree/0e5b3fe575740cd022d9ffdec7b7568684c885a5), MIT [LICENSE](LICENSE) and [NOTICE](NOTICE.md). Source paths are retained in the individual records. This is reference preservation, not an absorbed-history claim. The earlier combined candidate at commit e25a5dee003596ed1ff69b82766d77f4dc1f2aab is historical comparison evidence, not a second live catalog.

Manual remote readback comparison of the split against the previous candidate: all 22 camera records and 46 technique records preserved exactly; no duplicate technique keys; shot fields, both selection tables and their camera targets preserved; masked-energy data directly addressable. Seven scoped checks passed. This establishes data migration only. Trusted checkout preflight, full source coverage, renderer/agent parity and admission remain UNKNOWN; no absorbed-history entry in source-intake.json. Prior independent synthetic demos are not evidence of this branch's runtime behavior.

Upstream unfinished work retained as residual, not presented as existing functionality: general animatic generator, automatic shot-to-camera translation, general cutout/outpaint, automatic sway mask, rack focus shader, CG tunnel kit, automatic grade and loudness normalization.

## Closeout / Cacher

User-approved scope closed: preserve cinematic knowledge as on-demand Media domain Quarks, not executable atoms. On 2026-12-01 the user explicitly deferred rendering and requested merge. Current reference data: 22 camera records + 46 technique records, eight consumer-bound files, exact upstream shader reference with MIT notices. Readback migration checks: 7/7; final owner links, eight Quark links, direct energy lookup and removal of the superseded bulk file observed. The `source-intake.json` PARTIAL entry records only reviewed exact source slices, not admission or a complete upstream inventory. No new runtime, registry or mandatory preset. Trusted local preflight, full upstream coverage, independent semantic parity and actual provider/render proof remain unverified. No automatic follow-up work; reopen only for a requested residual or a concrete use requiring evidence. Git owns change history.
