# Distillation 033 — structural correction at a real existing boundary

Base ADF: 22685515c2ebf21c2ce5ec6bd4956aa72f423d0a. Pinned Pstack sources reviewed.

| Source | Effect / disposition |
| --- | --- |
| [Pstack correct](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/correct/SKILL.md) (c45e06f48a0982ae19f92c6e83a8cd05988097a3) | Preserve mistake-class reasoning, prefer a stronger existing structural boundary to additional instructions, and prove former behavior fails the requirement. Reuse an actual ADF correction instead of creating a lint, new parser, or global workflow. Automatic repository-wide mining, frequency ranking, CI enforcement and exception/rule tables are not implemented. |
| [Pstack encode-lessons-in-structure](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/principle-encode-lessons-in-structure/SKILL.md) (4a96f77fe70e36cb030f9c5efa142f66877bf58a) | Reuse the common parser for a previously observed defect class; do not add a duplicate parser or a redundant per-command rule. Judgment and scope remain in existing mission/feedback contracts. |
| [Pstack automate-me](https://github.com/cursor/plugins/blob/b7b93c36be9bcc36a74db438e0fd385d660bc559/pstack/skills/automate-me/SKILL.md) (d22dd320f0638ea7adc90cee58a3a0fa6e07201f) | Reviewed/deferred, not a personal-mode implementation. Distinguish confirmed personal preferences from repository correctness and scoped historical evidence; existing intent clarification/context handoff are relevant. User-specific mode generation, history mining, subjective review, Cursor authoring and publishing require separate authorization. No actual personal history was mined or policy created. |

## 水 / 金 — actual remaining instance of an observed mistake class

Prior [evidence boundary distillation](015-evidence-boundary-distillation.md) and [analyzer boundary replay](016-blast-radius-distillation.md) documented ambiguous JSON accepted by independent consumers. Existing geometry CLI still used two direct json.loads calls for the pinned token file and observations. Its numerical domain checks do not recover duplicate keys already discarded by parsing. This is a real existing uncorrected instance of the earlier mistake class, not a claim that the fixed consumers regressed.

Reviewed exact base files and reproduced local copies matching Git blob IDs:

- geometry.py: 153cb565cc1e433f4f3dbcac7d6e42ca58bac4b8
- test_geometry.py: 7d421b5ca82f45a833a55ac9ba1cd01dbd91df40
- tokens.json: 9f99ce58f3f8d0f951ab933e922c1f477c645b49
- evidence_json.py: 2f1fbc3dcc03317f25d33c79f73ecb786bb73609

The actual base CLI returned PASS/0 on all seven ambiguous or invalid boundary cases below. Four new unittest methods executed in 7.168s with seven failing subcase assertions; valid controls passed.

| Input | Base CLI | Corrected CLI |
| --- | --- | --- |
| Conflicting observed width 13 then 14 | PASS/0 | UNKNOWN/3 |
| Same conflicting key using an escaped alias | PASS/0 | UNKNOWN/3 |
| Duplicate checks array replacing failing observation | PASS/0 | UNKNOWN/3 |
| Duplicate width in copied token fixture | PASS/0 | UNKNOWN/3 |
| Ignored NaN member | PASS/0 | UNKNOWN/3 |
| Ignored overflowing 1e999 member | PASS/0 | UNKNOWN/3 |
| Ignored 140-level nested array | PASS/0 | UNKNOWN/3 |

## 火 / 木 — reuse the strongest existing boundary

Reuse evidence_json.load at both geometry CLI reads. There is no need for another parser, a lint or a new verification node. The repository-local shared helper becomes a dependency of the geometry CLI; running a copied standalone geometry.py without the rest of the required ADF layout is not supported by this integration. Geometry calculations, normal output shape and the decoded evaluate interface remain unchanged. A bounded update to the existing optional Eureka recipe retains the structural correction decision ladder and distinguishes personal convention work. No new preset or kernel change.

## 土 — actual GREEN

Python 3.13.5; Git 2.47.3. Existing ten geometry test methods and the four added boundary methods passed together in 9.653s. Seven formerly accepted ambiguous/invalid inputs now return UNKNOWN/3. Positive, negative, boolean-invalid and invalid UTF-8 controls still return their intended verdicts; stderr is empty. The original tests and tokens and the shared parser retain their exact base blob IDs. Corrected geometry blob ae01f05e145b46a2d38cc59937c62b56c41a5a06; new test blob 12f075539f85edf103969523db6c6643e2d0f207.

Reproduce:
```sh
python3 -m unittest discover -s packages/tzaim/verify -p 'test_geometry*.py' -v
```

This proves a bounded real CLI repair against previously unhandled inputs. No live rendering, native geometry equivalence, full ADF regression, all-consumer boundary audit, CI integration, independent source/candidate agents, or personal preference workflow test executed. An already parsed object still cannot prove its original input was unambiguous. Existing evidence reader limits and authenticity boundaries remain authoritative. This is not a claim that every future consumer must or does use the helper.

Coverage: Addy 26/26, Pstack 51/59, total 77/85 touched; 8 unmapped. Automate-me is review/defer, not a completed absorption. No new atomic node or preset.
