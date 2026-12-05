# laravel — domain effect candidates

| Key | Value |
| --- | --- |
| In | Actual installed toolkit/version/target + authorized subject |
| Shared | [Declarative](declarative.md), [web effects](react.md), [UI/SSR effects](vue.md), [Tzaim contract](../CONTRACT.md) |
| Entry | Compatible installed API; optional dependencies only when authorized |
| Out | Actual artifact/observation/error; runtime proof separate |

## csrf-form

| Key | Value |
| --- | --- |
| In | session-backed mutation + actual route method |
| API | @csrf in protected state-changing HTML form; @method('PUT'/'PATCH'/'DELETE') where route expects spoofed method; existing middleware validation |
| Boundary | CSRF protection not authorization; no state mutation via GET; no token leakage |
| Out | validated transport |

## eager-load

| Key | Value |
| --- | --- |
| In | query + relationships actually displayed |
| API | Eloquent with(['posts','avatar']) or loadMissing as applicable; select needed data, inspect query count and access policy |
| Boundary | no unrestricted eager graph or secret payload; actual query measurement |
| Out | loaded rows |

## fragment-cache

| Key | Value |
| --- | --- |
| In | measured expensive partial + freshness/identity |
| API | Cache::remember/cache()->remember scoped key and TTL, explicit invalidation; render view under correct context |
| Boundary | no user-specific output in shared cache; locale/theme/permission identity if needed; no fixed TTL |
| Out | cached fragment |

## queue-job

| Key | Value |
| --- | --- |
| In | durable task + input identity |
| API | Job::dispatch with existing queue worker; choose actual retry/idempotency/failure policy and queue connection; return accepted state, observe job completion separately |
| Boundary | no arbitrary duration threshold; no fake completed feedback; durable resource access and cleanup |
| Out | job receipt / result |

## route-model

| Key | Value |
| --- | --- |
| In | route parameter + authorized resource type |
| API | controller type-hint and route model binding/scoped bindings; handle not-found and actual resource authorization |
| Boundary | binding not permission; tenant scope and stable identity |
| Out | bound model/error |

## response-cache

| Key | Value |
| --- | --- |
| In | response + public/private freshness |
| API | Cache-Control via response header/middleware; public max-age only verified nonpersonal content; private/no-store where needed; vary validators as required |
| Boundary | no session/user leakage; actual client/proxy observation |
| Out | HTTP cache policy |

## resource-policy

| Key | Value |
| --- | --- |
| In | actor + command + resource |
| API | Gate::allows or policy check at server action/controller, authorize via supported policy/Gate; @can for UI visibility only |
| Boundary | deny by default; UI hiding not security; no unauthorized mutation |
| Out | allow/deny |

## upload-store

| Key | Value |
| --- | --- |
| In | actor + file + destination policy |
| API | validate file type/content/size with rules; private disk or storage path for restricted files; generated filename, controlled download; Livewire temp upload not final validation |
| Boundary | authorize before storage/access; do not trust extension or accept; cleanup failures |
| Out | stored object/error |

## signed-link

| Key | Value |
| --- | --- |
| In | authorized resource + route + expiry policy |
| API | URL::signedRoute or temporarySignedRoute; signed middleware/hasValidSignature at receiver, additional access policy where applicable |
| Boundary | bearer link scope/expiry; no sensitive params or broad access; no fixed expiry |
| Out | verified signed route |

## inertia-shared

| Key | Value |
| --- | --- |
| In | request-local actor/flash + authorized payload |
| API | HandleInertiaRequests::share, preserve parent shared props; lazy scoped values as supported; include only intended public user fields |
| Boundary | no entire user object or secret/session data in client payload; distinguish flash lifecycle |
| Out | serialized shared props |

