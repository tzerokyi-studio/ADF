# React family — domain effects (candidates)

| Key | Value |
| --- | --- |
| In | Actual supported toolkit/version/target + authorized subject; shared sections identify applicable web toolkit realizations |
| Shared | [Declarative effects](declarative.md), [Tzaim contract](../CONTRACT.md), [UX facets](../UX_CONTEXT.md) |
| Entry | Installed supported API; optional dependency only when selected/authorized |
| Out | Actual artifact/observation/error; separate runtime proof |

## hook-contract

| Key | Value |
| --- | --- |
| In | shared stateful logic |
| API | use-prefixed custom hook; call hooks at top level of React component/custom hook; conditional use() only under supported React rules |
| Vue | use-prefixed composable; return plain object of refs to preserve destructuring; toValue in tracked getter/watchEffect when reactive source needed; unref when only ref/value; no obligatory mixins |
| Boundary | hooks lint recommended preset; preserve actual call order, no hidden effects |
| Out | hook interface |

## ref-handle

| Key | Value |
| --- | --- |
| In | DOM/native handle or nonreactive mutable value |
| API | useRef; React 19 ref prop where supported; legacy forwardRef for compatible older callers |
| Data | [react-version-boundaries](../quarks/react-version-boundaries.json) |
| Vue | typed template ref<HTMLInputElement> initialized null or supported useTemplateRef; handle only when mounted |
| Svelte | bind:this actual element; use only after mount/update; clear released reference |
| Boundary | no render-state via ref; preserve mounted target and cleanup |
| Out | handle |

## memo-boundary

| Key | Value |
| --- | --- |
| In | profiled pure component and stable semantic inputs |
| API | React.memo/useCallback/useMemo; installed React Compiler if enabled; stable object/array only where identity matters |
| Vue | v-once only invariant content; v-memo dependencies cover all reactive presentation/behavior; shallowReactive only for root updates, nested data not deep-reactive |
| Angular | ChangeDetectionStrategy.OnPush when stable inputs/notifications fit; signals, async pipe and markForCheck where necessary; no forced strategy; compare actual change detection |
| React performance | extract expensive pure subcomponent where profiler demonstrates; narrow props to actual inputs; don't memo every component |
| Boundary | correct dependencies; no forced compiler adoption; compare profiler |
| Out | measured render cost |

## event-handler

| Key | Value |
| --- | --- |
| In | native/synthetic event + canonical command |
| API | pass handler not invocation; preventDefault/stopPropagation only for intended behavior; typed ChangeEvent/handler; native onPress |
| Vue | @event shorthand; typed defineEmits; actual handler reference or explicit payload; no side effects during render |
| Svelte | runes event properties onclick and typed callback props; legacy on:click/forwarding/createEventDispatcher<T> only in legacy components; one routed action |
| Data (Svelte) | [svelte-mode-api](../quarks/svelte-mode-api.json) → actual mode |
| Livewire | wire:click for actual action, validate and authorize server-side; one command owner; no duplicate Alpine handler |
| React performance | read location.search or current external state at event time if only callback needs it; subscribe if render depends on it; preserve authoritative current owner |
| Boundary | one command target; no unnecessary event interception |
| Out | event outcome |

## deferred-render

| Key | Value |
| --- | --- |
| In | changing input + slow dependent view |
| API | useDeferredValue; show stale/pending state if needed; debounce network requests separately with cancelable timer |
| Boundary | not network debounce; latest input authoritative |
| Out | responsive view |

## lazy-module

| Key | Value |
| --- | --- |
| In | heavy noncritical module |
| API | React.lazy(() => import(...)) + Suspense; Next dynamic() where supported |
| Vue / Nuxt | Vue Router route component () => import(...); defineAsyncComponent for other lazy components; Nuxt Lazy prefix |
| Angular | route loadComponent/loadChildren with correct exported component; @defer(on viewport) for eligible noncritical standalone dependencies; @placeholder/loading/error with stable geometry |
| Livewire / shadcn | Livewire lazy or wire:init depending installed version and intended initialization; real placeholder/error; React.lazy for optional heavy dialog content without breaking focus |
| React performance | conditional dynamic import and supported Next dynamic; ssr:false only in supported client boundary for genuinely browser-only component; preload on focus/pointer intent only measured likely need; use documented package exports rather than private deep paths; verify bundle, failures, cleanup |
| Boundary | loading/error recovery; preserve critical content and SSR boundary |
| Out | loaded module / error |

## render-error

| Key | Value |
| --- | --- |
| In | feature render failure |
| API | React ErrorBoundary; Next error.tsx + reset; separate async/event try/catch |
| Nuxt | NuxtErrorBoundary for local client render failure, error slot recovery; createError with bounded public statusMessage; clearError({redirect}) for global error; never expose secret details |
| Boundary | T14 actual failure/retry; no false success |
| Out | error UI / retry result |

## transition-action

| Key | Value |
| --- | --- |
| In | nonurgent state update or supported async Action |
| API | startTransition / useTransition; await work; wrap post-await state update again where required by installed version |
| Boundary | no controlled text input transition; actual pending/error |
| Out | transition state |

## action-state

| Key | Value |
| --- | --- |
| In | action + prior state + payload |
| API | useActionState; dispatch via form action or transition on supported React |
| Boundary | validate; pending/error/result tied to real invocation |
| Out | action result |

## form-pending

| Key | Value |
| --- | --- |
| In | child inside form |
| API | useFormStatus() in descendant of form; disable actual submit while pending where appropriate |
| Boundary | not sibling/own form; no duplicate submission |
| Out | pending state |

## optimistic-state

| Key | Value |
| --- | --- |
| In | authoritative value + optimistic reducer |
| API | useOptimistic; setter inside Action/transition; reconcile actual success/error |
| Boundary | temporary only; rollback or reconcile failure |
| Out | provisional then confirmed state |

## resource-read

| Key | Value |
| --- | --- |
| In | stable promise or context |
| API | use(stablePromise) / use(Context); Suspense and error boundary as applicable |
| Boundary | no uncached promise created on render; actual installed API |
| Out | resource value / suspension |

## form-action

| Key | Value |
| --- | --- |
| In | form + selected authorized Action |
| API | form action={fn}; useActionState as needed; server function for supported progressive enhancement |
| Boundary | server validation/authorization, pending/error; distinguish JS-only client action |
| Out | submission result |

## rn-image

| Key | Value |
| --- | --- |
| In | image source + geometry |
| API | Image with explicit dimensions and resizeMode; selected expo-image cachePolicy if compatible |
| Boundary | T06/T15; stable geometry, correct fit/cache privacy and actual target |
| Out | image view |

## rn-keyboard

| Key | Value |
| --- | --- |
| In | field + keyboard insets |
| API | KeyboardAvoidingView behavior per OS/layout; test safe area and actual keyboard |
| Boundary | focus and scroll retained; no clipped submit |
| Out | usable viewport |

## rn-touch

| Key | Value |
| --- | --- |
| In | command + hit geometry |
| API | Pressable onPress; pressed style/android_ripple; hitSlop within parent bounds |
| RN target/gesture | use actual platform hit guidance: iOS 44pt, Android 48dp as source platform baselines, web WCAG 2.5.8 24 CSS px with applicable exceptions; 8dp separation is hint. Preserve native scrolling and competing system gestures; no fixed cross-platform sizing or global swipe reservation |
| Boundary | T04/T05/T13; no overlapping target or fake enlarged hit area |
| Out | actual touch response |

## rn-motion

| Key | Value |
| --- | --- |
| In | gesture/state + actual installed runtime |
| API | selected Reanimated useSharedValue/useAnimatedStyle and supported worklet API; GestureDetector if selected |
| Boundary | T13 reduced motion; UI thread boundary; no blocking JS assumptions |
| Out | animation trace |

## rn-permission

| Key | Value |
| --- | --- |
| In | authorized feature + platform permission |
| API | PermissionsAndroid.check/request or actual platform/Expo API; denied/unavailable states |
| Boundary | minimal scope; no automatic permission escalation |
| Out | grant/denial |

## next-server-boundary

| Key | Value |
| --- | --- |
| In | component dependency + interactive need |
| API | Server Component by default in App Router; 'use client' at narrow boundary; serializable props; server-only secrets remain server |
| React performance | serialize only needed client props; do not send full user/resource objects or secrets |
| Boundary | actual framework/version; no unnecessary client boundary |
| Out | component graph |

## next-stream

| Key | Value |
| --- | --- |
| In | slow data + stable shell |
| API | Suspense fallback, route loading.tsx; independent boundaries; stable geometry |
| React performance | independent async server regions with Suspense boundaries sized by actual fallback and error scope; avoid one blocking parent fetch; no fake streaming |
| Boundary | T07/T12/T14; no fake data; actual streamed result |
| Out | shell + resolved region |

## next-render-mode

| Key | Value |
| --- | --- |
| In | route data freshness + deployment |
| API | generateStaticParams for known routes; dynamic/static/ISR or cache components by installed version; partial prerender only if supported |
| Nuxt | selected SSR/SPA/hybrid mode; routeRules path pattern with supported prerender/swr/isr; per-user data cannot use public shared cache |
| Angular | selected @angular/ssr hybrid rendering and installed route render modes; no implicit conversion |
| Astro | static default; getStaticPaths for build-time dynamic routes; selected adapter plus export const prerender=false for on-demand route; verify actual output mode/version |
| Boundary | preserve per-user freshness and authorization; no fixed revalidate |
| Out | render strategy |

## next-fetch

| Key | Value |
| --- | --- |
| In | server request + data identity |
| API | async Server Component fetch; deduplicate compatible requests where actual framework supports; explicit cache/no-store and scope |
| SvelteKit | load in +page.ts/+layout.ts for universal public data; +page.server.ts/+layout.server.ts for server-only access; return only intended serializable client payload |
| Astro | await fetch in frontmatter; build-time vs request-time based on actual rendering mode; handle response errors; keep secrets in server scope |
| React performance | React cache(fn) at module scope for compatible server-request memoization; not shared cross-request cache; same function/arguments and render scope; verify actual dedupe and privacy |
| Boundary | no assumed cross-request dedupe; actual authorization |
| Out | data/error |

## next-cache

| Key | Value |
| --- | --- |
| In | cacheable resource + freshness policy |
| API | cacheComponents when supported; 'use cache' at appropriate scope; cacheLife profile; cacheTag stable tag; older fetch cache/revalidate when applicable |
| Data | [react-version-boundaries](../quarks/react-version-boundaries.json) |
| React performance | bounded cross-request cache only where authorized and measured; chosen LRU capacity/TTL, key includes all relevant scope/tenant/locale; invalidate and verify stale in-flight refill; no fixed 1000/5min policy |
| Boundary | version-specific; no private data in shared cache; explicit key/freshness |
| Out | cached resource |

## next-invalidate

| Key | Value |
| --- | --- |
| In | successful mutation + affected path/tag |
| API | updateTag for supported immediate read-your-writes in Server Action; revalidateTag(tag,'max') SWR; revalidatePath affected route |
| Data | [next-cache-invalidation-api](../quarks/next-cache-invalidation-api.json) |
| Boundary | invalidate only affected scope; failure not success; verify stale race |
| Out | freshness outcome |

## next-server-action

| Key | Value |
| --- | --- |
| In | server function + untrusted input |
| API | 'use server'; form action or supported invocation; parse/validate and authorize inside action before mutation |
| SvelteKit | +page.server.ts export const actions; validate and authorize at server action, return fail/redirect as appropriate; form method=POST, optional use:enhance; retain user input and real error |
| Boundary | actual auth at data/action owner; success then invalidate; no trusted client payload |
| Out | mutation result |

## next-image

| Key | Value |
| --- | --- |
| In | image source + intended geometry |
| API | next/image width/height or fill with positioned parent + sizes; remotePatterns narrow; preload/priority per actual version and LCP need |
| Angular | NgOptimizedImage ngSrc plus actual width/height; priority only true LCP candidate; preserve native img when unsuitable |
| Astro | astro:assets Image/Picture for actual optimized/responsive sources, width/height or valid intrinsic dimensions; loading=lazy below fold, art direction via Picture |
| HTML / Tailwind | explicit width/height or aspect-* to reserve space; object-cover/contain according to content; responsive w/max-w; SVG explicit dimensions when needed |
| Boundary | T06/T15; alt, stable aspect ratio, trusted remote scope |
| Out | image view |

## next-font

| Key | Value |
| --- | --- |
| In | selected font + layout owner |
| API | next/font/local or supported google; variable font when suitable; layout className/variable; subsets actual language |
| Boundary | owner typography; no forced network/provider |
| Out | font resource |

## next-metadata

| Key | Value |
| --- | --- |
| In | route identity + title/description/image |
| API | metadata or generateMetadata; opengraph-image convention / openGraph.images |
| Nuxt | useSeoMeta with reactive getters and OpenGraph; useHead for intentional links/scripts; safe untrusted metadata handling |
| Astro | shared Head component or explicit head tags; actual title/description and canonical URL from site + Astro.url path under approved canonical policy; avoid blindly canonicalizing query/staging URL |
| Boundary | actual route data and no secret disclosure |
| Out | metadata |

## next-route-handler

| Key | Value |
| --- | --- |
| In | authorized endpoint + method/input |
| API | app/.../route.ts; explicit GET/POST/etc; parse body with existing schema; Response/NextResponse.json and status |
| Nuxt | server/api (API prefix), server/routes for non-API path; defineEventHandler; getQuery/readBody or validated helpers; method suffix or explicit method guard |
| Astro | src/pages/api/[endpoint].ts; export GET/POST as intended; return Response with correct status, headers and body; on-demand endpoint needs actual adapter/rendering mode |
| Boundary | validate and authorize at handler; correct errors |
| Out | HTTP response |

## next-proxy

| Key | Value |
| --- | --- |
| In | request + route matcher |
| API | proxy.ts/export proxy on supported Next; legacy middleware.ts for old version; config.matcher; redirect/rewrite/NextResponse.next |
| Data | [react-version-boundaries](../quarks/react-version-boundaries.json) |
| Boundary | not sole auth; validate at protected operation; actual runtime compatibility |
| Out | request routing |

## next-env

| Key | Value |
| --- | --- |
| In | required configuration + deployment |
| API | server env validation; NEXT_PUBLIC_ only intended public build-time values; .env.local ignored; secret provider at deployment |
| Nuxt | declare runtimeConfig private and public keys; matching NUXT_ overrides; useRuntimeConfig().public client-visible; private keys server-only; defineAppConfig public build/app theme, not secrets |
| Angular | angular.json fileReplacements for environment config; client bundle environment values are public, never put secrets there |
| Astro | import.meta.env.PUBLIC_* intended client-visible; server-only configuration stays in server runtime; installed astro:env API if applicable |
| Boundary | no client secret or logged secret; missing value error |
| Out | resolved configuration |

## next-config

| Key | Value |
| --- | --- |
| In | actual config/version + requested feature |
| API | next.config.ts/js; redirects/rewrites/headers, strict mode, image settings by applicable option; preserve existing config |
| Astro | astro.config integrations, markdown options, adapter/prefetch per selected version; no duplicate plugin/config owner |
| Laravel | @vite for selected asset entries; Vite plugin config and Tailwind import per version; preserve actual build manifest |
| Boundary | CSP per actual assets and nonce strategy; no unsafe wildcard or gratuitous config |
| Out | configured build |

## next-deploy

| Key | Value |
| --- | --- |
| In | deployment target + project config |
| API | output:'standalone' when appropriate; include required static/public assets; existing host or authorized Vercel deployment |
| Astro | static host for prerendered output; compatible adapter for on-demand routes; verify actual production HTTPS/TLS and built artifact, no forced provider |
| Boundary | no forced provider or deploy without authority; actual build/launch proof |
| Out | deployment artifact |

## web-input-safety

| Key | Value |
| --- | --- |
| In | input + actual output context |
| API | schema validation at boundary; React text escaping; sanitize trusted-needed HTML via selected sanitizer; avoid unsafe innerHTML; actual CSP |
| Vue / Nuxt | native text interpolation escape; validate server query/body before use; sanitize untrusted HTML only for required HTML sink; v-html is not safe by default |
| Astro | set:html only for trusted or context-appropriate sanitized markup; validate endpoint input at owner; no secrets in client output |
| Laravel | Blade {{ }} escaped text; avoid raw {!! !!} for untrusted data; context-appropriate encoding; middleware CSP with actual nonce/hash and resource policy |
| Boundary | authorization separate; context-specific output encoding; no generic blanket sanitizer |
| Out | safe data/render or rejection |

## web-behavior-test

| Key | Value |
| --- | --- |
| In | fixture + expected user result |
| API | Testing Library getByRole/getByLabelText and real interaction; selected browser proof for real layout/focus; assert outcome |
| Vue | Vue Test Utils mount and actual props/events/render assertions; user-facing behavior; real browser for hydration/focus |
| Angular | TestBed.configureTestingModule with actual component/imports; CDK HarnessLoader and selected MatButtonHarness/custom harness; RouterTestingHarness for routing; spy service mock or selected Spectator; assert actual interaction/signal state and provider boundaries |
| Boundary | T17 mock/component proof distinct from real browser |
| Out | test result |

## next-bundle-profile

| Key | Value |
| --- | --- |
| In | actual production build and scenario |
| API | selected bundle analyzer; dynamic imports only for measured cost; stable loading geometry; actual cold/warm render |
| Astro | actual astro build output/chunk sizes and browser transferred JS; audit client: directives; compare measured loading/interactivity |
| Boundary | no inferred performance; use existing browser proof |
| Out | measurement |

