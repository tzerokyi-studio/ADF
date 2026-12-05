# Color Grade AI — bounded candidate intake

Cacher #90 item 08; source [isaacrowntree/color-grade-ai @ a6eef94](https://github.com/isaacrowntree/color-grade-ai/tree/a6eef94e0d773b1a9475cd9bac8bc15bc3944f46), MIT. Existing source-intake registry manually checked: no separate source entry. Source review: SKILL.md, README.md, LICENSE and scoped excerpts of solve_grade.py, match_grade.py, sample_clip.py, lut_apply.py, grade_metrics.py and pipeline.mjs. No upstream code, preset data, proprietary conversion LUT, or external package copied/installed/executed. User authorized separate branch intake; selected 08 out of queue order to keep work away from sound/style/editorial/animation branches. No inference about uncommitted work.

Taster: freeze the bounded source effects below. Existing Media owner already specifies profile observation, frame sampling, correction-chain ordering, clipping proof, LUT identity and FFmpeg delivery; reuse them. The missing concrete effect is measured parameter fitting and deterministic LUT generation, not a second color pipeline. Critic: histogram heuristics cannot identify transfer/gamut, fixed skin/exposure targets are creative assumptions, matching one summary can hide damage to unrelated highlights. Require caller-approved correspondence and common display space; hold other effects. Cooker: direct owner function and existing provider route suffice; no preset, registered atom, external Ruby/JS engine, parser or new decoder. Disher: no existing authority removed; don't replicate the source UI or commercial conversions. Inspector: actual deterministic self-tests below; independent activation/parity and inherited gates pending.

| Frozen source effect | Candidate disposition |
| --- | --- |
| Distinguish display/log/ambiguous; don't match mismatched transfer | Reuse Media observation; reject unsupported/unconfirmed space explicitly. Automatic detection and validated conversion residual. |
| Fit by applying candidate corrections and measuring the residual against reference | New scoped per-patch RGB diagonal gain search; median per-frame error plus worst-frame and sampled overflow guard. Full global descriptor solver (white balance, black floor, skin, saturation), reference-free optimization and original numerical equivalence residual. |
| Sample representative frames and warn when a single grade is unsuitable | Reuse observation; supplied frame pairs, caller gain-spread threshold and SPLIT. Actual frame extraction, scene change detector, sample coverage and original IQR policy residual. |
| Linear-light tone, hue-preserving scale where possible, gamut boundary | Candidate explicit display gamma 2.4, channel gains, luminance power and chroma scaling/compression. Report unrecoverable luminance overflow; no full upstream tone operators, skin masks, or HDR. |
| Bake the ordered global transform and use the same parameters for evaluation | Candidate unit-domain red-fastest .cube writer; use existing FFmpeg/provider, no custom parser. Preview/export equivalence, conversion composition, preset recipes and native editor import residual. |
| Spatial/temporal transformations not representable as global LUT | Reuse existing Media contract; no replacement or claimed coverage. |

## Historical claimed scoped proof — UNCONFIRMED; rerun required

Historical report (not supported by an available execution trace in this host; not current PASS): Python candidate source blob `9f8ecd9582ed5e02e189bd16c1062597373fc0f6`, test blob `deae5acd50015e13b3dfa75a5a4a0d3ce54d5407`; both remote content identities match. `python -m unittest -v` in directory containing the two exact files: 3/3 PASS. Two repeated synthetic patch pairs (known gains 1.4, 0.9, 0.8) recovered the gains to floating-point tolerance; encoded mean absolute patch-center error 0.04027819607062275 → 0.0, worst-frame same, zero sampled overflow. Controls: identity, missing/unsupported space, conflicting frame gains, white guard overflow, gamut compression, red-fastest lattice, invalid values.

Historical FFmpeg check claim (unconfirmed) using same exact local source and a temporary 33^3 LUT. Reproduce from the candidate directory with Python:

```python
from pathlib import Path
from color_grade import cube_text, transform
import subprocess, tempfile
pixels = [(32,64,96),(128,160,192),(240,64,32),(255,255,255),
          (0,0,0),(64,128,192),(200,120,30),(13,111,222)]
g, gamma, sat = (1.2,.9,.8), .85, .9
with tempfile.TemporaryDirectory() as d:
    Path(d, 'grade.cube').write_text(cube_text(g,gamma,sat))
    raw = bytes(v for p in pixels for v in p)
    cmd = ['ffmpeg','-v','error','-f','rawvideo','-pixel_format','rgb24',
           '-video_size','4x2','-i','pipe:0','-vf',
           'lut3d=grade.cube:interp=tetrahedral','-frames:v','1',
           '-pix_fmt','rgb24','-f','rawvideo','pipe:1']
    got = subprocess.run(cmd,cwd=d,input=raw,stdout=subprocess.PIPE,check=True).stdout
    want = bytes(round(v*255) for p in pixels
                 for v in transform(tuple(c/255 for c in p),g,gamma,sat)[0])
    assert len(got)==len(want)==24
    assert max(abs(a-b) for a,b in zip(got,want))<=2
```

Previously reported, not independently established: 24 output bytes, maximum absolute channel error 1 (8-bit values), acceptance <=2 for this fixture only. The generated reference for the fitting test uses the same transform; it is a recovery/sanity test, not source-vs-candidate equivalence. Actual FFmpeg independently consumes the emitted LUT, but not all colors/frames, native editor or creative acceptance. No real video, actual perceptual match, semantic patch selection, automatically identified camera space, full source tests, parity/admission, guarded trusted-checkout preflight or inherited full-suite execution. No registry absorption claim. Existing main unchanged.

## Cacher — candidate handoff

Branch `intake/color-grade-ai`; owner source and tests above, owner README connection commit `72a6677ccca80106e96dddbc351ce418d5c9d1b5`. Keep only this bounded implementation and existing Media route. On continuation reobserve branches, worktree/provider availability, verify broader footage sampling/patch guard and source effects before admission; no merge authority inferred. Other 01–07/09/10 queue items unchanged. Aggregate Critic/Disher/Inspector and CI remain pending.

## Wave 2 — expanded authoring, verification deliberately deferred

User requested harvesting all remaining useful mechanisms before the final verification batch. Continued the same isolated branch. Re-reviewed pinned MIT source entry and the source operations, parameter catalogs, solver/analysis, matching, sampling, LUT generation and preview pathways. In addition to the earlier excerpts, inspected the relevant implementation and test interfaces in presets.yml, presets.json, correction_luts/manifest.yml, footage_type.py, grade_metrics.py, solve_grade.py, match_grade.py, sample_clip.py, pipeline.mjs, generate_lut.rb, generate_chain_lut.rb, bake_lut.rb, auto_grade.py, analyze_region.py, preview.html, test_eval.py, test_sample_clip.py, test_match_grade.py, test_pipeline.mjs. This is an effect-focused review, not an exhaustive tree or every auxiliary test/document.

| Source effect | Candidate owner / disposition |
| --- | --- |
| 21 base recipes, 6 creative combinations and 27 shipped manifest entries | color_grade_presets.json: retains numeric parameter pipelines and ordered strengths; MIT notice beside it. All names preserved as recipes, not ADF presets. Recompute tables rather than store repeated cube artifacts. |
| Eleven step types; encoded-HSL legacy and display-linear model; strength and gamut behavior | color_grade_pipeline.py: all eleven operation kinds, one ordered application path; color_grade.py shared lattice serialization. Intentional changes: strength zero always identity; explicit interpolation strength for highlight protection/skin rolloff. Numerical source parity remains open. |
| Per-frame descriptors, log/display ambiguity, channel balance, white patch, skin-locus statistics, exposure/colorfulness/shadow diagnostics | color_grade_fit.py: data and measurements, declared profile guard; unknown for unobservable targets. Skin and lighting remain scene-dependent. Shape alone cannot authorize grading. |
| Auto-grade, reference match, robust multi-frame fit | color_grade_fit.py: explicit target policy, identity candidate, bounded stage search, frame regression and endpoint guards; reference descriptors, median/IQR/range and SPLIT, optional source interior policy. Source algorithm/weight equivalence remains open. |
| Frame sampling, region measurements, LUT synthesis and preview/export | color_grade_io.py: local FFprobe/FFmpeg sample/decode, selected timestamps, region stats, recipe/fit/match CLI, actual exported LUT preview route, optional authorized conversion LUT lattice composition. No new custom decoder. Conversion accuracy, selected-frame timing, FFmpeg float format and preview parity need execution. |
| Legacy compatibility and repeatable output | Python legacy model, original named recipes and manifest; authored test_color_grade_intake.py for recipe coverage and zero, shared table, ambiguity/split, fitting and region/selection. Original golden files and tests are comparison inputs for later verification, not copied runtime dependencies. |
| Browser interface, Ruby wrapper, static generated LUT copies, automatic install, paid/proprietary profile data | Reuse existing Media/provider and Tzaim paths where needed; do not import separate UI/runtime, redundant generated artifacts or unlicensed assets. Real interactive browser UI behavior and native editor import are not implemented or verified here. |

No full-suite execution, actual LUT/render playback, source-equivalence tests or independent routing trial performed in this wave. No new admission. The historical wave-one PASS statements lack an available execution trace and are explicitly unconfirmed; all prior and current tests belong to the eventual verification batch. Exact upstream tree inventory and peripheral resources not reviewed remain outside the observed review scope. No claim of complete upstream repository absorption or proven equivalence.

Cacher: continue from intake/color-grade-ai. Candidate implementation and recipe Quark are now expanded. On verification use actual original/source fixtures and current ADF owner checkout; compare all eleven operations, all named recipes and manifest variants, strength endpoints, legacy vs linear, interpolation/preview including conversion, real image/video sampling, reference/auto fit, guard negatives, and inherited tests. Record actual outcomes, then decide repair/admission/merge; main remains untouched.


## Wave 3 — structural digestion before verification

Reconciled against NODE, Cooker, existing Media Edit Proof and Reference Style Edit. Removed 14 duplicate full-strength export definitions; four baked combinations now aliases to existing chains. Two duplicate operation payloads consolidated (42 occurrences to 40 unique parameter Quarks); all 21 base names, six creative chains, 27 manifest names preserved. Nine remaining strength variants reference base recipes. Shared luma/display-linear/gamut and grid primitives; linear gain vs encoded gain and distinct objectives intentionally retained. Selected frame provider adapter moved out of color-specific I/O to Media observation and binds source hash. Same PreparedLook bytes flow to separate export/preview effects; no new preset or verification engine. Existing capability index and Media Edit Proof conditional route extended with six candidate effects; Reference Style Edit already routes through it. New entries are candidates only. Old fixture remains independent; broader cross-branch reconciliation, source parity, route checks and all execution verification deferred per user. Main untouched.
