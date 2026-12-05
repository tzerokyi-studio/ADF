# Distillation 040 — reversible sidebar motion and bounded hit geometry

Base ADF: 59ac871cc23134ea1768466b36e0e34b24fc58a1. Continue Tzaim's internal domain intake through the existing geometry capability, not a second motion engine.

## Source and decomposition

- SKILLS experience-patterns, d88b3e2d24bd4f0d20ac9652ec61a4e270a394f3: reversible navigation, real exits, outside-input consumption, opening-frame behavior, focus and parent-state preservation.
- Tzaim motion.rs, 7cc47d32f3e32fb9badefc970b41c64226fe569a: SlideSidebar 0.20 seconds, smoothstep, sampled reversal, same request no restart, reduced-motion snap, rail + (full-rail)*phase; full content translates without squash, sibling grows correspondingly. Two sidebar source tests inspected, not executed. Earlier RailMotion selection and hover variants are distinct; no global motion default.
- Dismissible overlay, d4406c206b34df4678c1884bd6ed100f0bbf5b21: client excludes native titlebar, panel contained, outside dismissal and Escape, caller visibility. Four source tests inspected, not run. Their geometry/headless closure checks do not prove nested event consumption, opening event isolation or focus restoration. Leave this event-level slice for separate proof.
- Navigation, 9dbcb7ba60ee3a52cba9aec56001d784c5ddc895, and edge navigation, 7588d0d8680bb4999402bf132ae0b5d8cbfb0435: reviewed distinct semantic coordinates/hit-vs-ink and caption/center exclusion; no additional intake here.

## Reassembly

Add sidebar_motion under verify.tzaim-geometry. This is a narrow trace validator of the pinned fixed-allocation horizontal variant, not a portable animation runtime. Initial state settled, complete time-zero-based monotone samples with all requests, actual phase, visible/content/sibling widths and effective horizontal hit intervals. Fixed rail/full/total dimensions. Require 2–512 samples and up to 256 intervals each, typed booleans, finite numbers. Unknown history or invalid input stays UNKNOWN; known mismatches in valid supplied traces FAIL. Compare reconstructed smoothstep phase with the actual observation, widths with their intended relationships, and hit spans against observed visible width. Use 0.0001 phase and 0.01 logical pt geometry tolerances, chosen scoped numerical check, not a pixel or timing standard. No general interpolation proof, resize, vertical hit/actual translation or input dispatch proof. No fabricated observations from the expected formula as runtime evidence.

## Actual tests

Python 3.13.5, Git 2.47.3. Local previous tree from distillation 039; exact geometry blob 0c093147cf9057972e37c47bd340a4b36278de87 and shared reader 2f1fbc3dcc03317f25d33c79f73ecb786bb73609 checked. RED: seven new methods ran in 0.862s; six failed because unsupported observation kind returned UNKNOWN, one expected invalid observation test passed. This is missing capability, not a proven native bug. GREEN: all 41 package methods passed in 16.129s, seven added and 34 previous unchanged. Known-answer synthetic traces include closing at 0/50/100ms, reopening from 0.5 at 100ms, completion 300ms, snap 400ms, initial collapsed open. Negative cases: endpoint jump, compressed content, delayed sibling/incorrect visible width, hit span escaping reveal, failure to settle/snap, incomplete and malformed trace, actual subprocess CLI. Exact geometry blob 25c1c7c549feb4d8ea21622463ca1584f2b24f43, test b6c2845fa6f5f36f6c0a7ff37336f55edfc8de15.

Reproduce:

    python3 -m unittest discover -s packages/tzaim/verify -p 'test_*.py' -v

No native compiler in environment, no native builds, actual app event collection, visual acceptance, independent source/candidate parity, full ADF suite or consumer update. Source and owner pins retained. No new atomic capability, preset, kernel rule or mandatory dependency. Next prove scoped transient input ownership independently of motion. No new Eureka record for routine progress.
