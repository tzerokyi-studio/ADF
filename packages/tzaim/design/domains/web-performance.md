# Web / JavaScript performance — effect candidates

| Key | Value |
| --- | --- |
| In | Actual measured bottleneck, installed runtime/version, authorized subject |
| Shared | [Declarative](declarative.md), [React/web effects](react.md), [UX facets](../UX_CONTEXT.md) |
| Entry | Existing compatible API/dependency; preserve source behavior; no optimization quota |
| Out | Actual output/error and before/after measurements, not inferred speedup |

## async-schedule

| Key | Value |
| --- | --- |
| In | actual task dependency graph + authority |
| API | start only necessary promises at earliest authorized point; await only where result needed; Promise.all for independent required tasks, explicit dependency chain for dependent results; existing selected scheduler only if warranted |
| Boundary | auth/validation precedes protected work; bound concurrency, handle rejection and cancellation; no forced better-all dependency; measure actual critical path |
| Out | async results/error |

## third-party-load

| Key | Value |
| --- | --- |
| In | approved script + consent and critical path |
| API | supported Next Script strategy or actual async/defer/loading boundary; load after required consent and only where needed; keep essential code ready |
| Boundary | no unauthorized analytics, arbitrary provider or script injection; verify CSP and actual load/input |
| Out | script availability/error |

## post-response

| Key | Value |
| --- | --- |
| In | completed response + bounded deferred operation |
| API | supported Next after(callback) or existing host lifecycle; durable queue when required work must survive host termination |
| Boundary | not permission bypass or guaranteed completion; no required mutation silently moved past response; actual completion/error separate |
| Out | response plus deferred outcome |

## client-query-cache

| Key | Value |
| --- | --- |
| In | actual query identity + freshness policy |
| API | selected useSWR(key,fetcher) or existing equivalent; share stable key and invalidation, distinguish pending/stale/error; revalidate or mutate at authorized owner |
| Boundary | key includes user scope; no cache leak, no new dependency by default; verify request count and freshness |
| Out | client query state |

## shared-subscription

| Key | Value |
| --- | --- |
| In | event source + scoped subscription identity |
| API | existing context/store or selected useSWRSubscription with setup returning exact unsubscribe; reference-count consumer lifetime if needed |
| Boundary | avoid duplicate handler and stale closure; event scope and cleanup verified; no forced library |
| Out | subscription and updates |

## retained-subtree

| Key | Value |
| --- | --- |
| In | actual hide/show identity + installed React version |
| API | supported Activity mode visible/hidden for retained state; alternatively existing explicit owner retention; verify effects cleanup and recreation on show |
| Boundary | not substitute for disposal of sensitive state; no hidden active input or required work loss; compare memory and interaction |
| Out | retained state/active view |

## event-coalescing

| Key | Value |
| --- | --- |
| In | event stream + allowed delay/loss semantics |
| API | debounce trailing work or throttle/sample expensive presentation; keep latest authoritative input; cancel pending callbacks at teardown; flush final required value |
| Boundary | never drop committed actions or required final result; preserve native scroll and immediate input; measure lag |
| Out | bounded event delivery |

## dom-style-batch

| Key | Value |
| --- | --- |
| In | owned element + intended state changes |
| API | classList toggle or a single scoped style update; prefer state-driven class; batch reads/writes to avoid forced layout where measured |
| Boundary | preserve unrelated inline style and owner; no unsafe cssText injection; measure actual layout work |
| Out | updated presentation |

## indexed-access

| Key | Value |
| --- | --- |
| In | finite collection + unique key or membership semantics |
| API | Map from key to value or Set for membership; rebuild/update with owner revision; choose explicit duplicate-key policy |
| Boundary | no index drift, preserve equality/order semantics; measure build/memory vs repeated scans |
| Out | indexed result |

## memoized-computation

| Key | Value |
| --- | --- |
| In | pure function + complete input identity and owner lifetime |
| API | Map cache or existing memoization, include all varying inputs, bound size and invalidate; cache stable property read outside loop only if value cannot change during iteration |
| Boundary | no caching impure work or stale mutable objects; measure actual gain |
| Out | computed value |

## storage-read-cache

| Key | Value |
| --- | --- |
| In | storage key + storage owner |
| API | cache localStorage read only when measured; update on same-context write and relevant storage event, invalidate on owner change; handle unavailable/quota/security errors |
| Boundary | never trust storage as auth authority; no secrets retained unnecessarily; compare external change and same-tab writes |
| Out | current value/error |

## scan-reduction

| Key | Value |
| --- | --- |
| In | collection + pure aggregate/filter/check |
| API | single pass for compatible categorizations or min/max; early length check for equivalent comparison and early return on decisive outcome; handle empty data explicitly |
| Boundary | preserve order, side effects and exact error/aggregation semantics; no micro-optimization without measurement |
| Out | aggregate/check |

## regex-reuse

| Key | Value |
| --- | --- |
| In | pattern + flags + input contract |
| API | hoist invariant RegExp only when state-free or reset lastIndex for global/sticky use; use proper validation at owner |
| Boundary | avoid stateful cross-call behavior or unbounded untrusted pattern; example email regex not full email validity |
| Out | match result |

## immutable-sort

| Key | Value |
| --- | --- |
| In | items + ordering comparator |
| API | toSorted when supported or copy then sort; comparator stable/locale appropriate; memoize only when justified |
| Boundary | preserve original input and identity, missing values/order explicit |
| Out | sorted copy |

