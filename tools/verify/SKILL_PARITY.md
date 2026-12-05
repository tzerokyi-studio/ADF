# verify.skill-parity — bounded skill-preservation verdict (candidate)

Use when claiming a reconstructed skill preserves an original's observable capabilities, especially where executable function equality is insufficient. This interprets already graded observations; it does not execute agents, judge natural language, discover missing source effects, or authenticate evidence. For exact program-output comparison reuse the existing Rustify oracle where applicable.

## Paired evaluation procedure (draft)

1. Pin all original skills, dependencies and candidate composition. Extract their distinct observable effects, trigger boundaries, decision rules, exceptions, forbidden actions and important ordering constraints. Keep a source-linked effect inventory in the existing intake receipt. Mark uncovered effects **residual**, not redundant. Reuse original upstream eval cases and rubrics first; add only missing discriminating positive, negative or boundary cases. One case may cover multiple effects; one shared effect needs no duplicated case.
2. Freeze the same task, fixture, allowed tools, model/version, budget and requirement rubric before execution. Include at least one observable criterion for each effect being claimed. Compare explicitly invoked behavior separately from natural routing (when it should or should not activate). Include pressure and counterexample cases where relevant. Keep intentional changes separately approved; do not silently remove a criterion.
3. Run original and reconstructed skills in independent fresh contexts and isolated workspaces. For multiple source skills, select the relevant source or their intended composition per case, and include joint behavior where claiming integration. Hold model and environment fixed; repeat stochastic runs as appropriate. Optionally run an unassisted arm to measure skill contribution, not as a substitute for original-vs-candidate. Preserve actual traces, artifacts, tool results and run identities. No runner means UNKNOWN, not a simulated agent receipt.
4. Grade both arms against the same frozen criterion using actual artifacts or trace evidence. Prefer executable known-answer checks where possible; for judgment, use a separate blinded reviewer if available and record grader identity, rationale and limitations. Execution failure, unclear evidence or disputed grading is UNKNOWN. For supported Claude stream-json runs, check actual trace eligibility with [verify.execution-trace](EXECUTION_TRACE.md) before grading; deterministic program observations do not require an agent trace. Preserve original source evidence independently of candidate results.
5. Use the paired interpreter below. A confirmed loss cannot be offset by a gain elsewhere. Both failing does not prove preservation; a gain is a separate improvement finding, not parity. Preserve missing effects and uncertainty; PASS covers only the declared criteria and observed trials. If a source's capability is fully characterized for a narrow scope, reuse that proof until relevant identities or conditions change. Do not recursively require a new evaluator for every evaluator.

## CLI contract

```sh
python3 tools/verify/skill_parity.py parity.json
```

Schema `adf/skill-parity@1`. The record has `contract` and `observations`. Contract fields: source_sha256, candidate_sha256, environment_sha256, grader_sha256 (64 lowercase hex SHA-256 digests of the corresponding pinned manifests; environment includes model, tools, settings and limits). The nonempty cases list has unique id, task_sha256 (digest of prompt/fixture manifest), trials (1–100), and nonempty criteria. Each criterion has unique id within case, effect (source-linked identity; several criteria may cover an effect), requirement (the fixed observable rubric). Treat all declared criteria as mandatory. For a preservation closure using paired receipts, supply the independently frozen applicable effect IDs as optional contract field `required_effects` (nonempty list of unique nonblank strings). The same existing receipt owns the source-linked inventory and exclusions; this field binds the selected scope into the existing contract digest, not a second catalog. The interpreter returns `effect_coverage` with `verdict` (PASS if each listed ID has at least one criterion, otherwise UNKNOWN) and sorted `missing` IDs. Missing coverage prevents overall PASS; an observed LOSS remains FAIL. Malformed inventories are invalid. Legacy inputs without this field retain their declared-criteria-only verdict and cannot alone prove complete source-effect coverage. This is a declared-inventory consistency check, not proof that the inventory itself is complete, that the criteria are adequate, or that a new structure is necessary. Obtain the contract digest by calling contract_hash(contract) from the module or reading contract_sha256 from a valid record with empty observations.

Each observation has case, trial (1-based), arm (source/candidate), contract_sha256, unique run_id, artifact (pointer to the actual run), and obligations (existing gate/verdict/sources row shape). Each gate is a declared criterion ID. Missing slot, criterion, source pointer or UNKNOWN grade remains UNKNOWN. Duplicate slots/run IDs/gates, undeclared entries, contract drift and malformed JSON are rejected. Caller establishes actual trace identity, completeness and grading independence; IDs and digests alone do not authenticate them. Shared strict JSON reader is reused.

| Source | Candidate | Cell |
| --- | --- | --- |
| PASS | PASS | PRESERVED |
| PASS | FAIL | LOSS |
| FAIL | PASS | GAIN |
| FAIL | FAIL | BOTH_FAIL |
| unknown/missing | any (or vice versa) | UNKNOWN |

Exit 0 / PASS only if every declared case/trial/criterion is PRESERVED. Exit 2 / FAIL if any observed LOSS exists in valid receipts. Exit 3 / UNKNOWN otherwise or for invalid inputs. LOSS is an observed mismatch, not statistical proof of systematic loss; a single run or a small corpus cannot establish general skill equivalence. GAIN requires separate evaluation/admission if intended. No average or automatic approval, no cost/speed claim, no new evidence database. The 100-trial per-case cap is a prototype choice, not an upstream rule; decide meaningful trial counts independently.

## Optional unassisted-arm contribution diagnostic

For the already optional unassisted comparison in step 3, freeze an additional `unassisted_sha256` manifest digest in the existing contract. Supply observations with `arm: unassisted`, the same contract digest, case/trial/criterion rubric, unique run IDs and actual evidence pointers. The caller must establish that the unassisted environment really excludes the tested skill stack and that tasks, permitted tools and settings match; an arm label or digest alone is not isolation evidence.

The opt-in `contribution.cells` diagnostic reports each matched criterion/trial: `CONTRIBUTION_OBSERVED` when source and candidate both pass and unassisted fails; `NO_CONTRIBUTION_OBSERVED` when all three pass; otherwise `UNKNOWN` (including absent or ungraded third-arm evidence). These are finite observations, not a general necessity verdict. A third arm cannot cancel a paired loss, turn missing preservation evidence into PASS, or establish a cost benefit. Without the opt-in field the legacy input/output contract is unchanged. For a claim of contribution, missing third-arm evidence remains unresolved even when paired preservation passes.

Source: [Gstack write-skill diet](https://github.com/garrytan/gstack/blob/44df37961bdad86e9e4cacf5c99b3c391f69266e/write-skill/references/diet.md) and [eval contract](https://github.com/garrytan/gstack/blob/44df37961bdad86e9e4cacf5c99b3c391f69266e/docs/designs/SKILL_EVAL_CONTRACT.md). Reuses the existing interpreter, not another evaluator or preset. Gstack's majority acceptance is not imported. Independent agent execution remains unverified.

## Optional whole-trial diagnostic

```sh
python3 tools/verify/skill_parity.py parity.json --trial-summary
```

The optional `trial_summary` output is derived from already validated comparison cells, grouped by declared case and arm. Each whole trial is FAIL if any required criterion fails, PASS only when all pass, UNKNOWN otherwise. No combining successes from different runs. For each arm report the first declared trial, pass/fail/unknown counts over all declared trials, and two distinct predicates: `any_pass` (PASS if any whole trial passes, FAIL if all fail, otherwise UNKNOWN) and `all_pass` (FAIL if any fails, PASS if all pass, otherwise UNKNOWN). These are observed finite-group outcomes related to pass@k and pass^k, not probability estimates or an aggregate cross-case metric. An unknown slot is not silently omitted. Without the flag the existing output is unchanged; input schema, contract digest, parity verdict and exit codes are unchanged with or without it. A success among several trials cannot erase a loss or authorize retries or promotion. No universal reliability threshold, external grader, agent runner or extra record store.

Reproduce interpreter tests:
```sh
python3 -m unittest discover -s tools/verify -p test_skill_parity.py -v
```

See [distillation 016](../../experiments/018-skill-parity-distillation.md). Independent agent execution, automated rubric grading, routing measurement and complete prior-batch parity audit are pending.


## Optional evaluation proposal — reader reconstruction

When the claimed effect is what a recipient learns from an agent's reply, rather than correctness of the delivered code, distinguish the two. Candidate evaluation, not a new mandatory gate:

- Freeze task, delivered artifact/evidence and recipient-specific required facts. A blind reader sees only the task and reply; record the beliefs it acquired about changes, omitted work, actions required and risks. A separate grader compares those beliefs to the frozen evidence and identifies material missing or false beliefs. Judge readability separately; brevity itself is not a correctness criterion.
- Reuse the existing paired rubric and [verifier-sensitivity](../../presets/verifier-sensitivity.md) with an accurate complete control, a misleading control, an omission control and a needlessly verbose control about the same artifact. When using a relative preference judge, also swap the order of the same pair to challenge position bias. A passing calibration does not prove real-recipient comprehension.
- Keep incomplete diffs, missing artifacts, failed grading and ambiguous results UNKNOWN; do not count invalid preferences as ties or combine dependent repetitions as independent tasks. Use a separate statistical summary only for independently established matched units; no statistical win can discharge a failed required criterion.

Source: [Ponytail answer evaluation](https://github.com/DietrichGebert/ponytail/blob/ebd8654c2c627f721eb8f9c0d1bd4090a29f9e10/benchmarks/agentic/answer.py). No independent reader/grader runs yet; see the [intake receipt](../../presets/shortcut-debt.md#fourth-slice--reader-evaluation-and-paired-statistics). This proposal does not change the interpreter, its required gates or its admission status.

## Optional per-arm grader calibration

For a judgment-based paired trial, reuse `judge_agreement(expected_arms, labels, complete=...)` in [review_yield.py](../analyze/review_yield.py) if chance-adjusted categorical agreement is a relevant diagnostic. Freeze the reference-labeled cohort, independent reference and judge identities, arm identities and acceptance bars before scoring. The supplied output-ID map binds arm, reference label and judge label; explicit missing labels, an absent arm, incomplete cohort or undefined chance correction cannot establish acceptable agreement. Report each arm, not just the aggregate. Exact rational Cohen kappa is finite-cohort agreement, not grading truth or a confidence bound. A separate known-answer anchor check is required if reference labels themselves need validation. Keep pilot/development/held-out data isolated and use existing partition-isolation where applicable. No automatic model choice, universal kappa threshold, paid pilot or promotion. Source: [Gstack eval-plan checks](https://github.com/garrytan/gstack/blob/44df37961bdad86e9e4cacf5c99b3c391f69266e/lib/eval-plan-checks.ts). This diagnostic is optional and leaves the existing parity gate unchanged.
