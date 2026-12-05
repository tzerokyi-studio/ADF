# Derived content cache — candidate

## resource.content-reuse (Transform / 火)

Reuse expensive deterministic byte-producing operations across calls without re-running the provider. This is disposable derived data, not a source registry, durable project state, resource acquisition service, or permission to read private data.

**Call:** import `reuse` from `content_cache.py`. Pass an authorized private cache root, bounded immutable source bytes, an exact recipe/provider revision string, a canonical byte representation of all result-affecting options and dependencies, and a deterministic byte-to-byte function. Use separate roots for distinct trust/retention scopes; caller must authorize both source and cached output. A cache hit does not grant access or verify current external state. Keep pure processing independent of caching.

**Return:** immutable Result(value, status): hit, miss-stored, miss-unstored, or bypass. Content changes, recipe revisions, or variant changes invalidate lookup by changing the key; file rename alone does not. Missing, unreadable, corrupt, misplaced or oversized entries fall back to the same compute function. Successful bounded results are published using a temporary file and atomic replacement in the same directory. Errors in compute propagate and are not cached. Cache IO failure does not hide compute success; miss-unstored means no reusable publication was established.

**Selection:** call directly when estimated reuse savings justify key hashing, reading, writing and retention. Otherwise call the provider directly or disable cache. Use the existing measured-improvement preset for consequential cost claims; no new mandatory cache preset or runtime. Candidate benchmark below includes miss/write and hit costs and excludes input acquisition equally for both routes.

**Boundaries:** not for side effects, fresh remote state, permission checks, nondeterministic or path-dependent processing unless all effects are explicitly accounted for. No global resource store, auto-install, network access, eviction, shared untrusted directory, interprocess single-flight, guaranteed crash durability, arbitrary large-file streaming, authenticated cache entries, or storage budget enforcement. Caller owns private root permissions, bounded input acquisition, recipe/variant completeness, storage capacity and explicit cleanup. Hash integrity detects accidental damage, not hostile modification. Concurrent misses may compute independently. Do not store secrets or regulated data absent applicable authority. For large inputs or provider-native caches prefer existing suitable routes; do not add another cache merely for uniformity.

**Reproduce:**

```sh
python3 -m unittest discover -s packages/resource-cache -p 'test_*.py' -v
python3 packages/resource-cache/benchmark.py
```

Benchmark requires an already available Pillow; core and unit tests use the standard library only. See the existing [ECC receipt](../../experiments/061-ecc-macro-entry-distillation.md) for measured scope and residuals. Not admitted as an OS-wide storage service.

## Optional streamed immutable artifact publication (candidate)

For an authorized immutable artifact with independently known SHA-256 and exact byte length, `verified_stream.publish_verified_stream(destination, reader, size=..., sha256=..., max_bytes=...)` uses the existing native filesystem rather than a second storage engine. Caller selects the destination, stable private parent directory and byte budget; owns reader lifetime and timeouts. Read at most 64 KiB per call into a same-directory private staging file, verify exact size, EOF and digest, then publish using native no-replace hard link. A competing or prior regular file is accepted only after bounded readback verifies bytes; mismatched existing file is preserved. Return published/existing or raise; no implicit permission, directory creation, path selection, overwrite, network, source capture, encryption, crash durability or arbitrary untrusted path safety. Requires POSIX no-follow open and native hard links, cooperating immutable writers and no concurrent deletion/mutation; if unsupported use the appropriate native provider. This is not a new CAS service or automatic eviction policy. Source [streamed put](https://github.com/google/abfs/blob/cf026bcbdb5bf8bb49685c765ce5038da7577398/shared/dagsync/requests.go) and [staging/no-replace](https://github.com/google/abfs/blob/cf026bcbdb5bf8bb49685c765ce5038da7577398/shared/store/localcache/local_store.go). Owner tests use native temporary files, not actual ABFS storage parity.

### Optional replayed-prefix verification (candidate)

When a provider must reopen an interrupted immutable stream at byte zero rather than supply a verified native range, `verify_replayed_prefix(reader,prefix,offset=...,max_bytes=...)` compares the exact previously retained prefix to the reopened bytes in bounded chunks and returns the same reader at offset. Both readers begin at zero in the same explicitly established identity/encoding domain; the prefix reader contains exactly offset bytes. Caller owns lifetime, retry budget, stable retained bytes and authorization. Mismatch, truncation, wrong prefix length or over-budget offset raises; no automatic retry, storage or publication. A matching prefix is not full-object integrity: verify complete reconstructed size/digest before release using existing verified-stream/provider route. Prefer native verified range or restart from zero when sufficient. [ABFS source comparison scope](../../experiments/abfs-intake.md#replayed-stream-prefix-wave).

Observed finite resumed suffix comparison 8/8 and replay prefix owner tests PASS at run 46300052989, [paired receipt](../../experiments/fixtures/abfs-stream-resume-suffix-parity.json). The fixture is not a remote retry or throughput test.
