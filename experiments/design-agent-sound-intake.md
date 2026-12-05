# design-agent / sound — bounded candidate

Source: [langchain-ai/design-agent @ 20c4432](https://github.com/langchain-ai/design-agent/tree/20c44326aa18e4d65e03c5e195432fca5a087e7e/skills/sound), Apache-2.0. ADF base 2a69d4f0b62e64c00f262902ae574d7462bbeacd, isolated `intake/design-agent-sound`. ADF.md → Cacher → Taster; manual registry inspection found no exact source entry. Trusted guarded CLI preflight unavailable on connector host: no claim of guarded preflight or admission. Source not installed or executed; no assets, code or prose copied verbatim.

## Frozen bounded effects and dispositions

| Source slice | Candidate owner or disposition |
| --- | --- |
| SKILL.md, voice-and-plan.md | Preserve voice-first anchor, dialogue/bed/cue role and listening in existing media owner. Source house defaults are opt-in data in sound_score_profile.json, not a global mastering target. Voice continuity, actual performance, source-specific tags and provider credentials remain with approved speech provider. |
| score-video.mjs | Reuse existing exact clock, provider volume/amix and mix/mux; use measured signed gain (existing sfx.relative_gain) for integrated voice/bed and separately measured maximum 400ms cue loudness. Explicit maximum boost and unknown/silent results; no inferred measurement or automatic boost. |
| automation in score-video.mjs | Profile records exact gain and lead times. Concurrent subtraction in source may become negative, so reuse the stronger sample-clock Duck/cue_ducks owner already in intake/generative-media (pending integration), using strongest attenuation; do not create a second envelope engine. Explicit intent mapping rather than substring guesses; smoothing policy required. |
| master.mjs, workspace/tools/audio-lint.mjs | Reuse established two-pass FFmpeg loudnorm, select bounded oversampled limiter recovery only after observed result, independently remeasure actual encoded delivery, compare decoded sample extent. Missing meter is UNKNOWN; over-ceiling, silence and known duration mismatch FAIL. No assumed rounding slack. |
| extract-edl.mjs | Static HTML cue extraction, exact rational output intervals, explicit identity and duration; reject missing, duplicate and out-of-range annotations rather than invent defaults. Nested composition offsets, actual DOM and visibility are not established. |
| synth-cue.mjs | Five interface cues are the same class as existing sfx.py/OPUSCAR procedural sound; no new synth or assets. Timbre matching remains residual. |
| resolve.mjs, vo-from-index.mjs, score.mjs | Reuse existing asset rights/identity, editable handoff and verification ownership. Rescoring must preserve accepted narration and other required stems, not replace blindly. Source silently skips some missing assets; do not treat missing required tracks as PASS. Source-specific extraction/copy, ledger, provider execution and full end-to-end score remain residual. |

## Candidate use

`read_meter` consumes actual successful FFmpeg ebur128 stderr; the strengthened `sfx.relative_gain` consumes an appropriate observed metric (integrated or max momentary) and explicit boost cap; `recovery_filter` returns provider arguments for an already approved PCM correction, not an execution result. Use existing media mix/encode path and apply `delivery_verdict` only to final decoded observation. `extract_cues` accepts static single-clock authored HTML with explicit ID, intent, start and duration. Profile is inert and only for an explicitly selected house style; after integration bind its exact intents to the existing generative-media sample clock. No new preset, registry, external dependency or auto-install.

## Cacher checkpoint

Candidate code, profile and scoped tests authored on separate branch; no main modification. Manual Critic/Cooker comparison with main Media, OPUSCAR and generative-media branch; Inspector tests supplied but not yet run on trusted target. No Disher deletion. Before admission: guarded source preflight; scoped actual FFmpeg meter and limiter sample-count proof; source/candidate paired comparison; full mix/listening, source-free routing and inherited gates; reconcile overlapping branches without duplicating sound_edit.py. No verified absorption count or admission entry. Other agents' uncommitted work unknown. Candidate-only merge authorized by user after scoped checks; admission remains separate.

## Scoped local verification

2026-12-01 isolated container (not the self-hosted group runner): initial remote code/test blob hashes matched exactly, 4/4 unittest methods passed. Actual FFmpeg 7.1.5 recovered a 2-second 48 kHz mono fixture from -14.8 LUFS / -11.1 dBTP to -14.0 LUFS / -10.3 dBTP, exact 96000 decoded samples, PASS; silence refused. An additional nested-template counterexample initially exposed inactive cue leakage; fixed the ignored-tag stack and added a regression. Updated code blob c017df7464eb078eac7d30cf3ea4d7176a0f5768, tests ed994af174a1511c8040019ac3694767697741f7: 5/5 unittest methods actually passed including real FFmpeg recovery. Reproduce: python3 -m unittest discover -s packages/media -p test_sound_scoring.py -v. No full checkout, group runner, source/candidate parity, perceptual judgment or admission claimed. Candidate-only; earlier unverified residuals remain. No changes to generative-media or color grading owners. 

## Owner consolidation

2026-12-01: removed duplicate measured_gain implementation. Existing sfx.relative_gain now supports explicit boost budget and signed dB output; legacy three-argument attenuation-only behavior remains unchanged. Recovery calls that same owner. Added boundary regressions to test_sfx.py. The earlier local proof applies to the previous blobs; updated revision requires new scoped tests. No extra capability, preset or audio engine.

## Consolidated owner proof

Revision 14243e9dfdc3d385e2bdad4643f0061c7734cf66: isolated FFmpeg 7.1.5 actual execution, 8/8 unittest methods PASS (`python -m unittest discover -s packages/media -p test_sfx.py -v` and `python -m unittest discover -s packages/media -p test_sound_scoring.py -v` equivalent suites). Tested local Git blob identities exactly matched remote: sfx.py 13f9d73aae6a5fc131d338f862cba7ebf254c46a, sound_scoring.py 16dd2cc6864e4b0021dc9b7c65742addcd8af199, test_sfx.py 3edb80b719e80cd12e021e572ba5441340ea2e34, test_sound_scoring.py 947bb90d1e05472a7dde7cf98a2af1f112048fa2. All 16 existing synthesis recipes, legacy attenuation, capped positive/negative correction, silence/unknown and actual FFmpeg recovery covered; -14.8 to -14.0 LUFS, 96000 decoded samples. Source intake lookup proof run 307 succeeded separately on the repository runner; it is not the sound regression itself. No full source parity, profile-to-duck integration or admission claimed. Candidate-only closure; no other media branch merged.
