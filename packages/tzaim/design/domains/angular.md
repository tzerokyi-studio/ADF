# Angular — domain effect candidates

| Key | Value |
| --- | --- |
| In | Actual installed toolkit/version/target + authorized subject |
| Shared | [Declarative](declarative.md), [web effects](react.md), [hydration/guards](vue.md), [Tzaim contract](../CONTRACT.md) |
| Entry | Installed supported API; optional dependency only when selected/authorized |
| Out | Actual artifact/observation/error; runtime proof separate |

## style-scope

| Key | Value |
| --- | --- |
| In | element/host + desired style scope |
| API | Angular ViewEncapsulation.Emulated and :host; intentional None only for global style; Svelte component <style> and :global(...); Astro <style> and is:global for deliberate global rules |
| Boundary | T02/T06; no leaked override, use exact owner token; actual cascade/host |
| Out | scoped style |

## route-resolve

| Key | Value |
| --- | --- |
| In | route + required data owner |
| API | ResolveFn with inject(Service); return supported observable/promise/value; route resolve result; handle cancellation/error/redirect as applicable |
| Boundary | route blocking only for required data; server auth separate; avoid redundant fetch |
| Out | resolved route data |

## form-array

| Key | Value |
| --- | --- |
| In | dynamic field identities + typed controls |
| API | FormArray with push/removeAt and per-item validator; stable UI keys; preserve other controls and values |
| Boundary | T09/T14a; validate actual array; no stale indices or lost field errors |
| Out | dynamic form |

## http-interceptor

| Key | Value |
| --- | --- |
| In | request + selected crosscutting policy |
| API | functional HttpInterceptorFn with withInterceptors; clone immutable request when changing allowed headers; next(request); propagate error/cancel |
| Boundary | credential only to intended origin; no duplicate retry or auth leak; preserve response ownership |
| Out | intercepted response/error |

