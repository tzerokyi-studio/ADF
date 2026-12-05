# verify.source-anchor — committed source identity

Use only when a previously inspected source file needs to be checked at a later pinned Git revision, before reusing the source observation. The caller supplies the actually inspected original commit, canonical relative path, inclusive one-based line range, and exact descendant commit. Run from ADF root:

```sh
python3 tools/verify/source_anchor.py --repo "$repo" --base "$inspected_commit" --revision "$target_commit" --path "$source_path" --start 1 --end 10
```

Reuse the existing Git adapter (git_reader, validate_range, old_blob, text_lines). Require a valid baseline text anchor in a regular tracked file; use the existing 1 MiB and 20,000-line baseline limits. Compare whole raw file bytes, not merely the cited lines. No checkout mutation or source execution. A dirty worktree is deliberately not the observed subject.

- PASS (0): exact file bytes at that path are unchanged; returns both SHA-256 digests and range.
- FAIL (2): source changed or is absent at target; reread and reconsider the claim. This is not proof that the claim is false.
- UNKNOWN (3): invalid/unavailable anchor or unsupported observation; do not reuse on this basis.

An unchanged file does not establish an unchanged dependency version, environment, imported behavior, external official documentation, file mode, authors' motivation, applicability or claim correctness. Establish source authenticity, approved target, full relevant dependencies and current authority separately. Do not present old bytes as current uncommitted state. No network fetching, automatic citation generation, claim verification or documentation-cache service. Use trusted Git configuration and sources only.

```sh
python3 -m unittest discover -s tools/verify -p test_source_anchor.py -v
```

See [distillation 011](../../experiments/013-source-anchor-distillation.md).

## History unavailable

Reuse the SHA-256 already emitted in a trusted prior anchor receipt: `python3 tools/verify/source_anchor.py --repo CURRENT --baseline-sha256 DIGEST --path PATH --start 1 --end 10`. Compare current regular-file bytes, not a committed revision. The caller binds the retained digest to the original path/range and approved scope; no new record store. PASS is file identity only. Missing/changed file is FAIL; unsupported observation or invalid digest/range is UNKNOWN. No retained digest: reread current source, re-evaluate the claim and establish new evidence. Do not claim lost ancestry.
