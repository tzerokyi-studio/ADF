# Declarative UI — effect candidates

| Key | Value |
| --- | --- |
| Input | actual toolkit + version + target + authorized subject |
| Data | [Stack index](../stack-references.json): route only; read selected effect references |
| Shared | [Tzaim contract](../CONTRACT.md) / [UX facets](../UX_CONTEXT.md) |
| Entry | installed compatible API; optional library only when selected/authorized |
| Return | actual artifact/observation/error; runtime proof separate |

## view-compose

| Key | Value |
| --- | --- |
| In | state + callbacks + child content |
| flutter | `StatelessWidget`, child widgets, `const` where valid |
| swiftui | `struct: View` → `body: some View`, child views |
| compose | `@Composable(state, onEvent)`, hoist mutable state |
| React | function component + props/children; fragments for DOM-free groups; pure render; small components; render props or compound components when shared owner contract needs them |
| Vue | SFC `.vue` / `<script setup>` when supported; PascalCase; props + slots; v-bind `:`; computed filtered list or keyed `<template v-for>` rather than v-if/v-for on same element |
| Angular | standalone @Component with specific imports; @if/@for/@switch when supported; ng-content select for named projection; template property/class bindings instead of imperative DOM; split by concern, not line quota |
| Svelte | runes mode snippets + {@render}; legacy slots/name/$slots only in legacy component; {#if}/{#each} blocks |
| Astro | .astro for static layout; typed Astro.props + named/default slots; framework component only for actual interactive role |
| Data (Svelte) | [svelte-mode-api](../quarks/svelte-mode-api.json) → actual component mode |
| Blade | anonymous x-* components, @props defaults (not type enforcement), x-slot:name and $slot; @extends/@section for existing layouts; @if/@foreach/@forelse/@empty; class-based component when actual PHP behavior needs it; optional slot fallback |
| shadcn | compound Card/Header/Content only when role needs grouping; no forced card |
| React performance | explicit conditional count > 0 ? element : null prevents leaking numeric zero; hoist genuinely static JSX when measured and independent of props/context; no blanket hoist |
| Boundary | pure rendering; small independently useful children; composition > inheritance |
| Out | view tree |

## local-state

| Key | Value |
| --- | --- |
| In | view-local value |
| flutter | `StatefulWidget` / `State.setState` in callbacks |
| swiftui | `@State` |
| compose | `remember { mutableStateOf(...) }` |
| React | useState(initial) / lazy initializer; useReducer for related transitions; immutable updates; functional updater for previous value; typed state; normal batching, flushSync only for necessary synchronous DOM integration |
| Vue | ref() with .value in script, template auto-unwrapping; reactive() for owned objects; shallowRef/shallowReactive only with explicit replacement/root mutation semantics |
| Angular | signal(initial), .set/.update, immutable collection replacement when needed; signal notifications support zoneless rendering |
| Svelte | Svelte 5 runes $state; deep proxy for supported objects/arrays; legacy assignment/reassignment only in legacy component; no blanket immutable compiler assumption |
| Data (Svelte) | [svelte-mode-api](../quarks/svelte-mode-api.json) → actual component mode |
| Alpine | x-data and x-show for actual local state; x-transition only if motion allowed; do not duplicate Livewire owner state |
| React performance | functional setter for previous-state dependence; pure lazy initializer for expensive state; no render-time side effects |
| Boundary | no mutation during build/body/composition; scope to view |
| Out | observable value |

## owner-binding

| Key | Value |
| --- | --- |
| In | owner state + update callback |
| flutter | constructor value + callback; scoped `Consumer` / `ref.watch` if selected |
| swiftui | `@Binding`; `@ObservedObject` borrowed; `@EnvironmentObject` provided scope; `@Bindable` for Observation |
| compose | immutable `UiState` + `onEvent`; `StateFlow.asStateFlow()`; `collectAsStateWithLifecycle()` when available |
| Data (SwiftUI) | [swiftui-api-versions](../quarks/swiftui-api-versions.json) → applicable API |
| React | lift state to common owner; controlled props + callback; Context by concern; provider value identity only optimize when measured; optional Zustand/Redux only if already selected |
| Vue | typed defineProps + withDefaults; defineEmits update:modelValue or supported defineModel; no prop mutation; selected Pinia defineStore and storeToRefs for reactive state/getters; actions stay at store |
| Angular | input()/output() where supported; injected service with signals for shared state; optional NgRx signalStore/withState/withMethods/patchState only if already selected |
| Svelte | $props destructure/defaults/rest, callback props; $bindable only for intentional two-way component binding; legacy export let; shared writable store or scoped runes state; request-local owner on SSR |
| Data (Svelte) | [svelte-mode-api](../quarks/svelte-mode-api.json) → actual component mode |
| Blade / Livewire | $attributes->merge or class() on correct root; retain escaped attrs; wire:model for server-owned editing; choose version-specific timing deliberately |
| Boundary | single source of truth; business effect at owner |
| Out | rendered state + routed event |

## owned-model

| Key | Value |
| --- | --- |
| In | view-owned model |
| swiftui | `@StateObject` + `ObservableObject`/`@Published`; or `@State` + `@Observable` on supported targets |
| Data (SwiftUI) | [swiftui-api-versions](../quarks/swiftui-api-versions.json) → applicable API |
| Boundary | borrowed model → owner-binding; no duplicate creation on body recomputation |
| Out | retained observable instance |

## saved-state

| Key | Value |
| --- | --- |
| In | saveable UI value + stable owner |
| compose | `rememberSaveable` + supported Saver |
| Boundary | not durable business storage; test recreation and incompatible state |
| Out | restored value |

## derived-state

| Key | Value |
| --- | --- |
| In | observable inputs + pure derivation |
| compose | `derivedStateOf` for changing inputs with less frequent derived output; `remember(keys)` for expensive pure objects |
| swiftui | precompute expensive display result at model owner; `Equatable`/`.equatable()` only for valid semantic equality |
| flutter | `const` static subtree; scoped `Consumer`/selector for changing state |
| React | derive pure values during render; useMemo only for measured cost/identity need; dependency list complete |
| Vue | computed(() => pureValue); no side effects in getter; shallow state only where measured and update contract permits |
| Angular | computed(() => source()); no side effects |
| Svelte | $derived or $derived.by; legacy $: for legacy component; derived(store, fn) for store consumers; effect only for external synchronization |
| Data (Svelte) | [svelte-mode-api](../quarks/svelte-mode-api.json) → actual component mode |
| React performance | subscribe to actual narrow derived state (e.g. media-query boolean) only where the subscriber needs it; complete dependency tracking, stable result |
| Boundary | no stale cache or skipped meaningful update; measure rebuilds |
| Out | derived value / reduced invalidation |

## stable-identity

| Key | Value |
| --- | --- |
| In | item ID + data |
| flutter | `ValueKey(item.id)` |
| swiftui | `Identifiable` / `ForEach(..., id:)` |
| compose | `items(..., key = { it.id })`; immutable parameters / supported `@Immutable`, immutable collections |
| React | key={item.id}; React Native FlatList keyExtractor={(item) => item.id} |
| Vue | v-for :key with stable domain ID; template key belongs on template v-for |
| Angular | @for (item of items; track item.id); legacy *ngFor trackBy when supported |
| Svelte | keyed {#each items as item (item.id)}; preserve state across reorder |
| Boundary | no index identity across reorder; annotation must be true |
| Out | stable item state |

## scoped-task

| Key | Value |
| --- | --- |
| In | stable task key + async operation |
| swiftui | `.task(id:)` + cancellation; owner actor for UI writes |
| compose | `LaunchedEffect(key)` for lifecycle work; `rememberCoroutineScope()` for UI event jobs |
| flutter | start stable Future/Stream outside `build`; mounted/job check for manual async callbacks |
| React | useEffect setup/cleanup with all reactive dependencies; AbortController for supported async request; stale result guard; derive render values directly, event effects in handlers |
| Vue | watch(source, callback) or watchEffect for tracked reads; register onCleanup before async wait; cancel/stale guard; setup data when SSR-safe; onMounted for browser-only effects |
| Angular | effect(onCleanup => ...) for actual external side effect; use browser guard for DOM/storage in SSR; no derived state propagation via effect; cancel outdated work |
| Svelte | $effect for external synchronization; $effect.pre for required before-DOM measurement; onMount synchronous setup with cleanup; browser-only work not during SSR; use tick after update as needed |
| Livewire | mount for initial component state; updatedFoo hooks for intended property update; recheck request lifecycle; no repeat side effect across hydration |
| React performance | narrow dependencies to values actually used; conditional lazy import only in active feature and when necessary; handle late load after cancellation; do not omit reactive dependencies |
| Boundary | cancel/restart on owner/key change; stale completion excluded; no heavy work on UI path |
| Out | task/result/error/cancellation |

## latest-callback

| Key | Value |
| --- | --- |
| In | long-lived effect + changing callback |
| compose | `rememberUpdatedState(callback)`; dereference latest value inside effect |
| React | useEffectEvent on supported React; non-reactive effect logic only; do not hide dependencies or call as general event handler |
| React performance | useEffectEvent only within Effect logic for non-reactive behavior; older-compatible ref synchronized after commit and read by async callback; cleanup and do not hide actual reactive inputs |
| Boundary | restart only when actual task identity changes |
| Out | latest callback |

## dispose-resource

| Key | Value |
| --- | --- |
| In | owned controller/subscription/listener |
| flutter | `dispose()` → controller.dispose / subscription.cancel / super.dispose; AnimationController and TextEditingController included |
| compose | `DisposableEffect(key)` → `onDispose { ... }` |
| React | return cleanup from useEffect; release exact subscription/timer/listener/controller; StrictMode setup-cleanup replay safe |
| Vue | onUnmounted removes exact listener/timer; watch onCleanup per invalidation; manually stop detached watchers |
| Angular | DestroyRef/onDestroy or takeUntilDestroyed for manual Observable subscription; release exact listener/resource; avoid duplicate teardown |
| Svelte | return cleanup from synchronous onMount or $effect; onDestroy for owned nonmount resource; unsubscribe manually owned stores |
| Boundary | retain only active resource; no callback after disposal |
| Out | released resource |

## linear-layout

| Key | Value |
| --- | --- |
| In | children + measured constraints |
| flutter | `Row`/`Column`, `Expanded`/`Flexible`; `SizedBox` for token gaps |
| swiftui | `VStack`/`HStack`/`ZStack` + spacing/padding |
| compose | `Row`/`Column`, `Box` for overlap, `Arrangement`/`Alignment`, `Modifier.padding` |
| React Native | StyleSheet + Flexbox flexDirection/alignItems/justifyContent; RN defaults differ from browser |
| Nuxt UI | UHeader/UFooter/UPageAside or UDashboardGroup/Sidebar/Panel/Navbar slots only for actual layout role; no forced dashboard shell |
| Tailwind | grid/flex gap-*; items-center/justify-between where geometry warrants; max-w-* mx-auto for bounded content; responsive padding and spacing from owner scale; space-y only if not duplicating gap; shrink-0 for intended controls; min-w-0 for shrinkable content |
| Boundary | T02/T03; no redundant nesting; reusable local layout |
| Out | allocated child bounds |

## adaptive-layout

| Key | Value |
| --- | --- |
| In | viewport + intrinsic content |
| flutter | `LayoutBuilder` constraints |
| swiftui | `GeometryReader` only where needed; `.frame(maxWidth: .infinity)` when filling is intended |
| compose | constraint-aware modifiers; `fillMaxSize` only for actual fill role; intrinsic measurement only when required |
| React Native | useWindowDimensions() and actual available size; Dimensions only with correct change observation |
| Tailwind | mobile-first base and configured breakpoint variants; @container and container variants for component-local width, @container-size only when both axes required; hidden/display variants preserve needed functionality; test around boundaries |
| RN safe areas | selected react-native-safe-area-context SafeAreaView/useSafeAreaInsets when needed; account for native navigation/keyboard/rotation; apply each inset once, test actual target |
| Boundary | T03/T12; no clipped content; actual narrow/wide test |
| Out | adaptive geometry |

## modifier-order

| Key | Value |
| --- | --- |
| In | ordered view modifiers |
| swiftui | `.padding().background(...)` paints padded bounds; reverse order for different scope; `ViewModifier` for reused style; same structural identity for conditional styling |
| compose | `Modifier` chain order; avoid extra layout for equivalent padding |
| Boundary | measure paint and hit bounds; preserve state identity |
| Out | ordered view |

## lazy-collection

| Key | Value |
| --- | --- |
| In | stable items + bounded viewport |
| flutter | `ListView.builder`, `itemExtent` only for fixed extent; `CustomScrollView` + `SliverList` for composed scroll |
| swiftui | `List` or `ScrollView` + `LazyVStack`/`LazyHStack` |
| compose | `LazyColumn`/`LazyRow`, single bounded scroll owner; avoid unbounded nested scroll |
| Example | [declarative-lazy-list-examples](../quarks/declarative-lazy-list-examples.json) → selected stack only |
| React | selected react-window or equivalent virtualizer; viewport and stable keys |
| React Native | FlatList; getItemLayout only for fixed actual row extent; windowSize by measured memory/frame cost; renderItem stable when measured |
| Data | [react-native-fixed-list-layout](../quarks/react-native-fixed-list-layout.json) |
| Nuxt UI | UTable virtualize only when observed row cost warrants; retain stable row identity, keyboard and selection semantics |
| Laravel | Eloquent paginate or simplePaginate plus links(); stable identity, filters/order preserved, validate actual count semantics |
| RN initial window | FlatList initialNumToRender and render window from measured initial viewport and memory; retain stable identity, never fixed source counts |
| Boundary | T03/T04/T12; stable-identity; actual large list and keyboard/input proof |
| Out | viewport-bounded collection |

## route-state

| Key | Value |
| --- | --- |
| In | route identity + typed arguments |
| flutter | `Navigator`/`Router` or selected `go_router`; named routes only where suitable; typed args |
| swiftui | `NavigationStack` or `NavigationSplitView`; `.navigationDestination(for:)` on supported targets |
| compose | typed routes / sealed route model; owner event: Channel + receiveAsFlow for suitable one-shot delivery; durable route state when recreation/loss matters |
| Data (SwiftUI) | [swiftui-api-versions](../quarks/swiftui-api-versions.json) → applicable API |
| React Native | selected React Navigation typed param list; configured linking + validated params |
| Next.js | existing App/Pages Router; app/page.tsx, layout.tsx, [param], route groups; next/link href; prefetch/scroll only by actual task |
| Vue / Nuxt | useRouter/useRoute; Nuxt pages/[id].vue and [...slug].vue in actual version's app/ or root; definePageMeta layout/validate/middleware; NuxtLink to + prefetchOn if supported; router.push/navigateTo with returned result |
| Data (Nuxt UI) | [nuxt-ui-navigation-controls](../quarks/nuxt-ui-navigation-controls.json) → selected role; preserve navigation semantics |
| Angular | ActivatedRoute.paramMap to typed/validated ID; nested routes with RouterOutlet for layouts; provideRouter; optional preloading strategy by actual route cost |
| SvelteKit | src/routes/+page.svelte; $app/state page on supported version, legacy $app/stores only on legacy path |
| Astro | src/pages/*.astro and [slug].astro; getStaticPaths for static dynamic routes; canonical validated params; prefetch config or data-astro-prefetch only where useful |
| Data (Svelte) | [svelte-mode-api](../quarks/svelte-mode-api.json) → actual component mode |
| Laravel / Inertia | controller Inertia::render with scoped props; adapter Link for internal navigation; persistent layout only where state should survive; ordinary anchors for external links |
| RN screen retention | navigation.goBack or active navigator route; keep intended screen state through mounting or scoped persistence; bottom tabs limited by actual roles, not hard 3–5 or forced More |
| Boundary | T11; validated params; restore actual route/back state |
| Out | navigation result |

## back-dismiss

| Key | Value |
| --- | --- |
| In | active route/modal + back permission |
| flutter | `PopScope(canPop:, onPopInvokedWithResult:)` on supported version |
| swiftui | `@Environment(\.dismiss)` for current presentation |
| React Native | BackHandler subscription in useFocusEffect; return true only if handled; remove on blur/cleanup |
| RN modal | visible meaningful dismiss action and supported native onRequestClose/system swipe, route same owner; preserve focus and no false commitment |
| Boundary | honor cancelled pop; no second navigation; preserve focus/task |
| Out | actual pop/dismiss result |

## future-view

| Key | Value |
| --- | --- |
| In | stable future + owner identity |
| flutter | `FutureBuilder(future: storedFuture, builder: ...)`, create future before build |
| Svelte | {#await stablePromise} pending {:then value} content {:catch error}; bind current request identity and avoid stale result |
| Boundary | T07/T14; loading/data/error; stale future cannot replace current state |
| Out | async snapshot view |

## stream-view

| Key | Value |
| --- | --- |
| In | stable stream + owner identity |
| flutter | `StreamBuilder(stream: storedStream, builder: ...)`, manage external subscriptions at owner |
| Angular | async pipe or toSignal(observable) at actual owner edge; avoid repeated conversion/subscription; handle initial value/error/completion |
| Svelte | readable(initial, start) with stop callback; $store auto-subscription in component; manual subscribe only with unsubscribe |
| Boundary | T07/T14; connection/error/data state; no duplicate subscription |
| Out | stream snapshot view |

## ui-dispatch

| Key | Value |
| --- | --- |
| In | async result + live owner |
| swiftui | `@MainActor` owner model; hop to main actor for UI-owned result |
| compose | UI scope / `Dispatchers.Main.immediate` where needed; lifecycle-aware event collector |
| flutter | UI isolate state update after mounted/job identity check |
| Boundary | no heavy blocking work; cancellation/stale result handling |
| Out | owner state update |

## theme-role

| Key | Value |
| --- | --- |
| In | theme owner + semantic token |
| flutter | `ThemeData`, `ColorScheme`, `Theme.of(context)`, `MaterialApp(theme:, darkTheme:, themeMode:)` |
| compose | `MaterialTheme.colorScheme` / `typography`; selected light/dark scheme |
| React Native | StyleSheet.create for reusable styles; role tokens and actual platform scheme; dynamic values allowed |
| Nuxt UI | semantic color/variant/size; app.config ui.colors and defaultVariants; CSS @theme static for complete custom palette and registration in ui.theme.colors where needed; owner tokens/fixed roles win |
| Angular | CSS custom properties; selected Angular Material M3 theming API appropriate to installed version; Tailwind utilities only if existing authorized stack |
| Svelte | CSS custom properties scoped to owner/theme |
| Astro | CSS custom properties and selected Tailwind 4 Vite integration if already authorized; owner theme tokens win |
| Tailwind / shadcn | semantic color variables; Tailwind v4 @theme and @theme inline for mapped vars; v3 config when applicable; :root/.dark complete foreground/background pairs; class/selector dark variant as configured; className/variant/size/cva use approved role tokens; no arbitrary palette |
| Data (Tailwind) | [tailwind-compiler-versions](../quarks/tailwind-compiler-versions.json) |
| Laravel | Tailwind v3 darkMode class or v4 configured custom variant; app owner sets html state; no duplicate fixed toggle |
| Boundary | T02/T05/T06; existing Tzaim tokens and user theme win; no forced provider |
| Out | resolved theme value |

## state-animation

| Key | Value |
| --- | --- |
| In | target state + owner motion policy |
| flutter | `AnimatedContainer`/`AnimatedOpacity` |
| swiftui | `withAnimation { ... }`, `.animation(curve, value: state)` |
| compose | `AnimatedVisibility`, state-driven UI animation |
| Nuxt UI | theme easing variables such as --ease-out only under selected motion policy; preserve final state and reduced-motion path |
| Svelte | transition:fade or separate in:fly/out:fade; local behavior by supported version (local default where applicable); reduced motion immediate final state |
| Tailwind | animate-pulse/spin/ping only on actual appropriate state, bounce sparingly; transition-colors/opacity/transform for affected properties; token duration, no transition-all default; motion-reduce variants |
| RN | Animated.timing with actual owner duration/easing; enter/exit easing only by effect, loop only when needed; stop decorative loop on hidden/dispose |
| Boundary | reduced motion → immediate target; no animation logic in business VM; T13 |
| Out | final state + motion observation |

## explicit-animation

| Key | Value |
| --- | --- |
| In | animation state + ticker owner |
| flutter | `AnimationController(vsync: ...)` + actual tween/listener; dispose-resource |
| Boundary | bounded duration and retrigger/cancel policy; T13 |
| Out | controller + terminal value |

## shared-transition

| Key | Value |
| --- | --- |
| In | source and destination identity |
| flutter | `Hero(tag: stableId, child: ...)` |
| Boundary | T11/T13; matching unique tags; ordinary fallback and reduced motion |
| Out | transition + destination |

## motion-preference

| Key | Value |
| --- | --- |
| In | actual platform setting |
| swiftui | `@Environment(\.accessibilityReduceMotion)` |
| CSS / Three.js | prefers-reduced-motion CSS media / Tailwind motion-reduce; matchMedia change listener for live JS preference, remove on teardown; gate decorative motion; essential state remains accessible |
| RN | AccessibilityInfo.isReduceMotionEnabled and supported reduceMotionChanged subscription; remove on teardown; immediate terminal state for reduced motion |
| Boundary | final state independent of decoration; T13 |
| Out | motion allowance |

## form-validation

| Key | Value |
| --- | --- |
| In | owner form + fields + constraints |
| flutter | `Form(key:)`, `GlobalKey<FormState>`, `currentState?.validate()` before submit |
| swiftui | `Form`/`Section`; validation state bound to `TextField` and actual submit |
| React | form onSubmit(event); preventDefault when client owns submit; validate actual values and retain errors; server action separately authorized |
| Vue / Nuxt UI | selected VeeValidate/FormKit only if warranted; UForm :schema :state, UFormField name, @submit, validateOn/eager per interaction; loadingAuto tied to actual Promise |
| Angular | typed FormGroup/FormBuilder/ReactiveFormsModule; FormControl and ValidatorFn; updateOn blur/submit for expensive validation; touched/submit error state with explicit associated errors; selected template-driven forms for simple cases |
| Example (Angular) | [angular-validator-example](../quarks/angular-validator-example.json) |
| Laravel | FormRequest rules() + authorize(); old(field) for nonsecret input, @error field message associated with control; Livewire #[Validate] and wire:model.live only if real-time validation warranted; Inertia useForm errors/processing; server validation authoritative |
| shadcn | selected React Hook Form Controller + Field/FieldLabel/Input/FieldError + schema resolver, or TanStack form.Field; explicit error association and authoritative server validation |
| RN validation | onBlur/onSubmit and corrective live recheck only under T14a; error message and semantic invalid association; keep entered value; summary only when useful |
| Boundary | T09/T14a; preserve entered value; no invalid commit |
| Out | valid/invalid + field errors |

## text-controller

| Key | Value |
| --- | --- |
| In | field value + editing owner |
| flutter | `TextEditingController` retained by State; dispose-resource |
| React | controlled value + onChange(e.target.value) |
| React Native | TextInput value + onChangeText; keyboardType by field semantics |
| Vue | v-model modifiers .lazy/.number/.trim only for intended commit/coercion; Vue modelValue/update:modelValue or supported defineModel |
| Data (Nuxt UI) | [nuxt-ui-input-controls](../quarks/nuxt-ui-input-controls.json) → selected field; preserve input semantics and owner validation |
| Svelte | bind:value; bind:group for radio/checkbox group; preserve intended type and selection; explicit ownership |
| HTML / Tailwind | native input type, label and value; h-* px-* and placeholder:* use approved size/color tokens; placeholder not label |
| RN field hints | keyboardType/inputMode appropriate to semantic field; secureTextEntry with user-controlled visibility and preserved value/focus; autoComplete and iOS textContentType compatible with actual credential flow; allow paste/password managers |
| Boundary | preserve text/selection on rebuild |
| Out | bound editing controller |

## field-focus

| Key | Value |
| --- | --- |
| In | focus target + owner |
| swiftui | `@FocusState` + `.focused(...)` |
| React | DOM ref.focus at explicit focus transition; modal initial focus/containment/restore via existing owner; no focus steal |
| Vue | template ref typed to actual element; onMounted for DOM access; await nextTick after state change for intended focus |
| RN form navigation | onSubmitEditing nextRef.current?.focus only for declared Next behavior; final action follows owner submit and IME policy; no forced initial focus |
| Boundary | explicit focus transition; no focus steal |
| Out | actual field focus |

## collection-command

| Key | Value |
| --- | --- |
| In | stable target + actual command |
| swiftui | `.onDelete(perform:)` / `.onMove(perform:)` on intended collection |
| RN reorder | selected-item local move controls and drag handle per T13a; buttons resolve stable IDs, boundary disabled; other drag effects need equivalent single-pointer path |
| Boundary | T04/T09; resolve offsets to stable IDs; preserve actual consequence and undo policy |
| Out | updated collection / error |

## render-isolation

| Key | Value |
| --- | --- |
| In | changing subtree + observed paint cost |
| flutter | `RepaintBoundary` around measured independent repaint |
| Web | content-visibility:auto with measured contain-intrinsic-size for suitable offscreen content; keep focus/search/accessibility correct; animate wrapper rather than complex SVG only if measured paint benefit; compare actual rendering |
| Boundary | no indiscriminate layers; compare actual frame/memory cost |
| Out | paint boundary |

## native-semantics

| Key | Value |
| --- | --- |
| In | control role + accessible value |
| flutter | `Semantics(label: ...)` only as needed; native control |
| swiftui | native `Button`/`Image`, `.accessibilityLabel`/traits where needed |
| compose | `contentDescription` for meaningful nontext content; `Modifier.semantics` for missing state/role |
| React | semantic HTML button/nav, label htmlFor + input id; aria-live for needed status |
| React Native | accessibilityLabel when needed, accessibilityRole; native semantics and no duplicate announcement |
| Vue / Nuxt UI | native button/nav/main; :aria-expanded bound to actual state; UFormField with real control association; overlay title/description or equivalent slots |
| Svelte | semantic button/nav/main; aria-live for actual necessary update; test native interaction |
| HTML / shadcn | button for action, anchor for navigation; explicit aria-label for icon-only control; sr-only meaningful text; native disabled semantics and accessible focus; actual focus management even with library |
| RN accessibility | accessibilityLabel/Role/State for actual control, Android accessibilityLiveRegion polite for appropriate updates; AccessibilityInfo.announceForAccessibility where supported and necessary; decorative subtree hidden using actual platform API, not merely accessible=false for all descendants |
| Boundary | T04/T05/T17; decorative content excluded; no duplicate announcement |
| Out | accessible tree |

## text-scale

| Key | Value |
| --- | --- |
| In | theme text role + platform scale |
| flutter | `MediaQuery.textScalerOf(context)` |
| swiftui | semantic `.font(.body)` / Dynamic Type; flexible layout |
| compose | `MaterialTheme.typography`, scalable text units |
| RN | Text allowFontScaling, useWindowDimensions().fontScale where layout needs it; native scale and actual glyph metrics, no arbitrary 14/16pt floor or scale cap |
| Boundary | T02/T12; avoid clipping or forced scale cap |
| Out | scaled text geometry |

## preview-fixture

| Key | Value |
| --- | --- |
| In | synthetic state + selected view |
| swiftui | `#Preview` on supported Xcode; multiple light/dark/error/data states |
| compose | `@Preview` variants; stateless inputs |
| Data (SwiftUI) | [swiftui-api-versions](../quarks/swiftui-api-versions.json) → applicable API |
| Boundary | preview data only; not live interaction or device proof |
| Out | preview output |

## native-test

| Key | Value |
| --- | --- |
| In | fixture + expected observation |
| flutter | `testWidgets`/`WidgetTester`; `integration_test` binding for device path |
| swiftui | XCTest; ViewInspector only if already selected; actual UI test for device behavior |
| compose | stateless UI fixture; Compose UI test APIs + `Modifier.testTag` where needed |
| React Native | React Native Testing Library render + behavior queries; actual iOS/Android devices; Detox if selected |
| Boundary | T17; actual assertion, failure and missing runner reported; preview ≠ runtime proof |
| Out | test result |

## profile-view

| Key | Value |
| --- | --- |
| In | real fixture + target profiler |
| flutter | Flutter DevTools performance view |
| swiftui | SwiftUI Instruments |
| compose | Layout Inspector / recomposition counts in supported debug tooling |
| React | React DevTools Profiler; actual commit/render cost before memoization |
| Boundary | actual target measurements; no inferred gain |
| Out | profile observation |

## screenreader-proof

| Key | Value |
| --- | --- |
| In | live view + applicable assistive input |
| flutter | TalkBack/VoiceOver by target |
| swiftui | actual platform AT and Dynamic Type |
| compose | TalkBack + semantic tree on target |
| React Native | actual TalkBack/VoiceOver on target |
| Boundary | T17; missing device UNKNOWN |
| Out | AT observation |

## dependency-boundary

| Key | Value |
| --- | --- |
| In | service interface + consumer lifetime |
| flutter | existing provider/constructor injection; Mockito/mocktail only if selected for tests |
| swiftui | `init(service: ServiceProtocol)`; XCTest model/service fixture |
| compose | constructor injection; `@HiltViewModel` only if selected; obtain VM at owner route |
| Vue / Nuxt | provide/inject scoped owner; defineNuxtPlugin and return { provide: ... }; .client/.server plugin suffix per actual environment |
| Angular | inject(Service) in valid injection context; InjectionToken<T> with provider scope/useValue or factory; existing constructor DI valid; test actual provider scope |
| Boundary | no dependency creation in rendering; existing owner lifecycle; scoped mock ≠ provider proof |
| Out | resolved service |

## platform-branch

| Key | Value |
| --- | --- |
| In | actual toolkit target + platform feature |
| flutter | `kIsWeb` / conditional imports before `dart:io Platform.isIOS/isAndroid`; supported platform APIs |
| React Native | Platform.select or .ios/.android modules; select installed target and supported APIs |
| Boundary | web build must not access unsupported IO; fallback/unknown |
| Out | target branch |

## package-choice

| Key | Value |
| --- | --- |
| In | required missing capability + package candidates |
| flutter | pub.dev metadata: maintained version, compatibility, license, API, security and actual need; source pub points/popularity as signals only |
| React | existing compiler/hooks lint/provider compatibility; package selection requires actual need; RSC security floor is historical reference only, verify actual patched installed versions against applicable advisories |
| React Native | bundled Hermes default; Expo only when selected and suitable; preserve existing native dependencies |
| Data | [react-version-boundaries](../quarks/react-version-boundaries.json) |
| Vue / Nuxt UI | choose existing SSR or UI package by actual project; Nuxt UI dependency/icon collections only when authorized; source version floors historical; check applicable current advisories before use |
| Data (Nuxt) | [nuxt-version-reference](../quarks/nuxt-version-reference.json) |
| Angular | specific standalone imports; optional @angular/ssr, Tailwind, Material, NgRx, Spectator only when selected and compatible |
| Astro | official installed integrations via astro.config integrations; astro add only for authorized install; compatible @tailwindcss/vite for Tailwind 4; no automatic integration/provider change |
| Tailwind / shadcn | selected compatible Tailwind forms/typography or shadcn registry/base; inspect installed version and license; no auto-install, template import or forced latest |
| Boundary | no automatic install or fixed popularity threshold |
| Out | dependency decision |

## module-boundary

| Key | Value |
| --- | --- |
| In | actual feature and caller |
| compose | feature module (e.g. `:feature:ui`) if scale warrants; public route/interface; implementation internal |
| React | colocate related files; typed props/interfaces, defaults and generic reusable inputs; separation of state/data owner and presentation as needed |
| Next.js | route-local _components and existing file layout |
| Vue / Nuxt | typed defineProps, PropType where runtime declaration needed; SFC generic when supported; intentional auto-import/#imports, configured imports.presets only for chosen packages |
| Angular | feature folder with component/service/routes; standalone imports, provideRouter/provideHttpClient only as needed; preserve existing NgModule integration when maintaining older code |
| Svelte | script lang=ts and typed Props; $props annotation or legacy export let typing; feature-local API |
| Astro | typed frontmatter Props and tsconfig Astro types/strict appropriate to project; colocate styles/feature components |
| Blade / shadcn | Blade::componentNamespace for actual package prefix; PHP match for distinct variant logic; shadcn explicit path aliases and direct component imports, preserve locally owned modifications |
| Boundary | no compulsory module split; no business authority in UI |
| Out | feature API |

## native-interop

| Key | Value |
| --- | --- |
| In | required native View + Compose owner |
| compose | `AndroidView`/supported interop; factory/update, reset/release where available; isolate lifecycle |
| React Native | existing native module interface; batch calls when measured; verify actual bridge/JSI/runtime and device lifecycle |
| Boundary | avoid unsupported assumptions; verify actual target focus/scroll/disposal |
| Out | owned native view |

