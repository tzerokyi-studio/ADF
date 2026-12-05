# verify.legacy-literal — committed reference inventory and removal condition

Use for an explicitly selected internal API or other retired literal after migrating callers. Search actual pinned Git trees; do not confuse no textual match with semantic caller absence.

```sh
python3 tools/verify/legacy_refs.py --repo /trusted/checkout --base <approved-ancestor> --revision <candidate-commit> --literal old_api
```

The tool reuses the rooted Git reader and exact ancestor-range validation in git_delta.py. It checks both trees for supported regular blobs and uses Git's native fixed-string, case-sensitive grep (binary blobs included as text, no textconv). The entire tracked tree is searched, including docs and archived code; no silent exclusions. It does not change the checkout or read uncommitted edits. It returns baseline and candidate matching paths, not the matched contents. PASS (exit 0) means the literal demonstrably occurred in the baseline and does not occur in the candidate tracked regular blobs; FAIL (2) means it remains in the candidate; UNKNOWN (3) means no baseline anchor or unsupported/unavailable observation. A typo absent from both sides cannot pass. A symlink or submodule in either tree blocks this narrow observation.

Combine this atom with a working replacement, actual caller behavior tests, required project gates and the existing composition/feedback loop. A closed internal API can be migrated and removed in one verified change; a public API requires an independently justified compatibility/communication window and measured external adoption before removal. The literal check cannot prove dynamic or indirect references, alternate encodings, generated/ignored files, external consumers, production usage, replacement equivalence or removal authorization. It does not rewrite code, approve a migration, or perform deletion. Retain intentional historical references as review findings rather than hiding them through an implicit exclusion.

```sh
python3 -m unittest discover -s tools/verify -p test_legacy_refs.py -v
```

See [distillation 008](../../experiments/009-legacy-migration-distillation.md).
