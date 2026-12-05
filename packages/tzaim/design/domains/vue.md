# Vue / Nuxt / Nuxt UI — effect candidates

| Key | Value |
| --- | --- |
| In | Actual toolkit/version/target + authorized subject |
| Shared | [Declarative](declarative.md), [shared web effects](react.md), [Tzaim contract](../CONTRACT.md), [UX facets](../UX_CONTEXT.md) |
| Entry | Installed supported API; optional provider only when selected/authorized |
| Out | Actual artifact/observation/error; runtime proof separate |

## hydration-boundary

| Key | Value |
| --- | --- |
| In | actual rendering mode + server/client feature |
| API | Nuxt .client/.server components on supported version; ClientOnly for browser-only content with stable fallback; onMounted for DOM; avoid nondeterministic server/client output |
| Astro | .astro/static framework render without client directive by default; selected framework islands only for needed interaction; client:only only when SSR not supported and fallback provided; static no-JS content accessible |
| Data (Astro) | [astro-client-directives](../quarks/astro-client-directives.json) → actual rendering boundary |
| Inertia | SSR only where actual public route requires it and selected adapter supported; installed SSR build/runtime with @inertiaHead as applicable; verify hydrated match |
| Boundary | SSR and hydrated tree agree; preserve fallback geometry; server-only component support is version-dependent |
| Out | rendered/hydrated region |

## prehydrate-adjust

| Key | Value |
| --- | --- |
| In | actual SSR DOM + necessary early adjustment |
| API | onPrehydrate callback on supported Nuxt; callback serialized/inlined, no captured runtime dependencies; restrict to intended DOM |
| React/Next | prefer server-resolved initial state; if client-only theme needs pre-paint sync use narrowly scoped trusted static script with actual CSP nonce/hash and guarded storage access; never interpolate untrusted data; reconcile server/client theme without suppressing meaningful mismatch |
| Boundary | measure mismatch; no general side effects or secret data |
| Out | adjusted DOM |

## async-data

| Key | Value |
| --- | --- |
| In | request identity + pure handler + options |
| API | useFetch for compatible endpoint; useAsyncData(key, handler); stable unique key and consistent shared options; lazy/useLazyFetch for deferred data; server:false only for browser-only data; pick/transform; status/error refs |
| Data | [nuxt-version-reference](../quarks/nuxt-version-reference.json) |
| Boundary | return defined serializable result; conditional execution only via installed supported option or explicit immediate:false/execute; internal relative useFetch request forwarding only within proper request scope; no global request state |
| Out | hydrated data/pending/error |

## request-action

| Key | Value |
| --- | --- |
| In | authorized request + input |
| API | $fetch in event handler/server for non-reactive request; handle pending/error and validate server-side; do not use raw $fetch in SSR setup when payload hydration is required |
| Boundary | no duplicate submission; no arbitrary forwarding of request credentials |
| Out | response/error |

## ssr-state

| Key | Value |
| --- | --- |
| In | request-local shared value + stable identity |
| API | useState('unique-key', () => initialValue); JSON-serializable state; selected Pinia for complex shared state |
| Boundary | no module-global cross-request user state; no functions/classes in payload; no secret serialization |
| Out | hydrated state |

## once-init

| Key | Value |
| --- | --- |
| In | stable operation key + state owner |
| API | await callOnce(key, store.fetch) or supported mode; pure data fetch belongs to async-data |
| Boundary | request/hydration/navigation scope by installed version; do not treat as persistent exactly-once side effect |
| Out | initialization result |

## route-guard

| Key | Value |
| --- | --- |
| In | navigation target + intended condition |
| API | Vue Router beforeEach; Nuxt defineNuxtRouteMiddleware, definePageMeta middleware, .global suffix when needed; return navigateTo for redirect or supported abort |
| Angular | functional CanActivateFn with inject in actual context; return true/false or UrlTree/RedirectCommand; server resource authorization remains separate |
| Boundary | repeat-safe on SSR/client; no redirect loop; actual server authorization separate |
| Out | allow/redirect/abort |

## lazy-hydration

| Key | Value |
| --- | --- |
| In | server-rendered component + trigger |
| API | Nuxt LazyComponent hydrate-on-visible or installed supported strategy |
| Astro | client:load for urgent controls, client:idle or client:visible for noncritical interaction, client:media for applicable media query; preserve static content and actual critical input |
| Data (Astro) | [astro-client-directives](../quarks/astro-client-directives.json) → selected trigger |
| Boundary | critical controls stay immediately usable; preserve focus/visible shell; not equivalent to code splitting |
| Out | hydrated component |

## cookie-state

| Key | Value |
| --- | --- |
| In | cookie name + allowed value + policy |
| API | useCookie(name, options); sameSite/secure as appropriate, httpOnly for server-only cookie; assign new object/array for shallow watch |
| Boundary | no client read of httpOnly; avoid secret exposure; actual request/response scope |
| Out | cookie value |

## cookie-refresh

| Key | Value |
| --- | --- |
| In | known cookie changed outside current ref |
| API | refreshCookie(name) when supported; re-read after external auth update |
| Boundary | httpOnly/visibility limits apply; do not infer auth from client value |
| Out | current cookie observation |

## nuxt-migration

| Key | Value |
| --- | --- |
| In | installed Nuxt major and authorized migration |
| API | Nuxt 3 future.compatibilityVersion:4 only on supported version; resolve migration warnings and directory differences before switching major |
| Data | [nuxt-version-reference](../quarks/nuxt-version-reference.json) |
| Boundary | no automatic upgrade; validate actual build and route/data behavior |
| Out | compatibility decision |

## ui-root

| Key | Value |
| --- | --- |
| In | actual installed Nuxt UI/Vite version + root |
| API | Nuxt module @nuxt/ui or installed Vue/Vite plugin; import tailwindcss/@nuxt/ui CSS per version; UApp once at root; root dependency config options; templates only for authorized scaffold |
| shadcn | TooltipProvider, Toaster, SidebarProvider only where required; one actual owner/provider per scope; not forced global shell |
| Boundary | no forced package install or template; do not duplicate providers |
| Out | mounted provider |

## ui-slot-style

| Key | Value |
| --- | --- |
| In | control + actual slot and owner token |
| API | class for root; ui for named slots; inspect generated .nuxt/ui or node_modules/.nuxt-ui/ui theme file; app.config for global defaults |
| shadcn | className for intended local override, cn/cva and local variant definitions for reuse; retain fixed roles and actual installed component base |
| Boundary | T02/T05/T06; exact slot; fixed roles and owner tokens win |
| Out | scoped style |

## ui-icons

| Key | Value |
| --- | --- |
| In | semantic icon role + selected collection |
| API | i-collection-name; leadingIcon/trailingIcon where supported; centrally map ui.icons when required; installed @iconify-json collection for local availability |
| Boundary | fixed Tzaim glyphs and semantics win; no arbitrary new icons/dependencies |
| Out | icon mapping |

## ui-overlay

| Key | Value |
| --- | --- |
| In | owner state + overlay content |
| API | UModal v-model:open; useOverlay().create(Component) once then open(props); await actual returned result per installed API; title/description or equivalent accessible slots |
| shadcn | Dialog open/onOpenChange + Content/Header/Title/Description; SheetContent side for actual side panel; AlertDialog cancel/action only for owner-required confirmation; PopoverContent align/side, DropdownMenu and Tooltip scoped semantics; restore focus, verify selected base |
| Boundary | T09/T11/T17; confirmation only for applicable irreversible consequence; cancelled result never commits; restore focus |
| Out | overlay/result |

## ui-table

| Key | Value |
| --- | --- |
| In | rows + column definitions |
| API | UTable :data :columns; accessorKey; #column-cell slots; stable identity; virtualize via existing lazy-collection |
| shadcn | Table/Header/Body/Row/Head/Cell; selected useReactTable for complex data table, explicit filters/pagination/row identity |
| Boundary | T04/T12/T17; actual row and column roles, no fake data |
| Out | table |

## ui-table-sort

| Key | Value |
| --- | --- |
| In | column + requested ordering |
| API | TanStack column getCanSort/toggleSorting; bind sort state/header aria-sort when supported |
| shadcn | TanStack Table selected column sorting state; server/client scope explicit |
| Boundary | stable identities; no conflicting local/server sort; actual ordering |
| Out | sorted view |

## ui-feedback

| Key | Value |
| --- | --- |
| In | actual operation state + intended feedback channel |
| API | useToast().add after actual result, UAlert inline actionable message, USkeleton stable geometry; UButton/UForm loadingAuto awaits real returned Promise |
| shadcn / Livewire / Blade | Sonner Toaster once at actual app owner; toast.success/error only from outcome; Skeleton matches geometry; wire:loading.attr=disabled and wire:target scoped to actual work; escaped session flash at one owner |
| HTML / Tailwind | actual disabled and aria-busy for pending action; no fake completion |
| RN | ActivityIndicator or layout-preserving skeleton only when actual wait warrants; keep T07 single action progress/cancel where applicable; success from acknowledged result; contextual error and actionable recovery, no fixed 300ms threshold |
| Boundary | T07/T14; no fake success, duplicate status or invented duration |
| Out | visible operation state |

## ui-theme-toggle

| Key | Value |
| --- | --- |
| In | actual theme state + approved fixed glyph |
| API | approved theme_toggle role only; selected provider's color-mode state; custom toggle ClientOnly + same-size fallback only if required; UColorModeButton/UColorModeSelect are source APIs, not alternative fixed-role approval |
| Boundary | T05a fixed owner wins; one visible command; no extra theme picker unless explicitly authorized and distinct role |
| Out | theme command |

## ui-shortcuts

| Key | Value |
| --- | --- |
| In | stable command IDs + current availability |
| API | defineShortcuts(extractShortcuts(items)) when supported; whenever predicate for availability; UCommandPalette groups stable id/items |
| Boundary | no duplicate command owner; respect disabled/input focus and native keyboard access |
| Out | shortcut route |

## ui-locale

| Key | Value |
| --- | --- |
| In | selected actual locale + app root |
| API | UApp locale object from @nuxt/ui/locale if supported; @nuxtjs/i18n owner locale when integrated; propagate html lang/dir; locale prop only explicit override |
| Boundary | no duplicate locale authority; preserve RTL |
| Out | localized view |

## ui-splitter

| Key | Value |
| --- | --- |
| In | panel ids + size bounds |
| API | USplitter stable id/items/slots; all or no defaultSize; auto-save-id if requested and compatible |
| Boundary | SSR first layout matches; no forced persistence; preserve min/max and keyboard resize |
| Out | panel bounds |

## ui-file-input

| Key | Value |
| --- | --- |
| In | allowed type/count + actual selected files |
| API | UFileUpload v-model accept/multiple; @reject → field error or toast |
| Livewire | WithFileUploads and wire:model on file input; actual upload progress/rejection; server authorization and validation before storing |
| Boundary | accept is hint not server validation; preserve rejected reason and existing files |
| Out | file selection/error |

## ui-selection-limit

| Key | Value |
| --- | --- |
| In | selected IDs + valid maximum |
| API | UCheckboxGroup v-model :items :max; show limit in legend/description |
| Boundary | T09/T14a; no silent invalid commit; validate authoritative selection too |
| Out | bounded selection |

## ui-marquee

| Key | Value |
| --- | --- |
| In | optional repeated content + motion allowance |
| API | UMarquee repeat/pause-on-hover where supported; also stop/pause accessible controls if motion persists; static equivalent for reduced motion |
| Boundary | no mandatory autoplay; content readable without motion |
| Out | content/motion state |

## ui-chart

| Key | Value |
| --- | --- |
| In | dataset + approved encoding |
| API | UChart type/data/index/categories; labeled category objects; donut one row per slice/one value key; --ui-chart-* token overrides; optional @tanstack/charts only if selected |
| shadcn | selected ChartContainer config label/color, ChartTooltip/ChartTooltipContent; chart geometry and accessibility at existing CHARTS owner |
| Boundary | existing CHARTS contract; accessible name, actual data and non-color alternative; verify installed component/version |
| Out | chart |

## ui-component-detection

| Key | Value |
| --- | --- |
| In | actual build mode + dynamic component names |
| API | supported experimental.componentDetection true/static or explicit list for dynamic names; Nuxt ui config vs Vue/Vite ui plugin; restart/regenerate if necessary |
| Boundary | build proof; unsupported option UNKNOWN; no optimization without need |
| Out | component build configuration |

