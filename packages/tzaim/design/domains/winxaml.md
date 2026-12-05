# Windows XAML family — shared domain effect candidates

Input: actual WinUI 3 / UWP / Uno stack + installed version. [Stack index](../stack-references.json) for routing only; select referenced data by effect and stack. `ui-winxaml` is the shared navigation domain; toolkit-specific data are selected by the consumer stack ID. Common Tzaim contracts govern role/appearance/acceptance. Optional provider applies only if selected or authorized; no runtime or dependency installation. Return actual artifact/observation or error. Candidate instructions, not runtime proof.

Shared .NET effect reuse: [existing WPF owner entries](wpf.md#shared-net-scope) for toolkit-independent property/collection notification, asynchronous work, progress, command, DI and model tests. Do not use WPF-specific dispatcher, theme or window APIs outside WPF.

## compiled-binding

x:Bind with correct Mode; x:DataType for item DataTemplates; function binding for conversion; x:DefaultBindMode only for uniform update mode. Use runtime Binding for runtime-typed DataContext.

## defer-element

Named x:Load element, false until needed; UWP legacy x:DeferLoadStrategy=Lazy only on supported older targets. Preserve state/owner lifetime when unloading.

## phase-render

x:Phase on secondary DataTemplate content where supported; preserve complete accessible data and verify recycled rows.

## role-control

In: toolkit + semantic role + owner state/command.

Data: [winxaml-control-roles](../quarks/winxaml-control-roles.json) → role → toolkit.

Effect: instantiate matching native control; bind role/target and state. Missing mapping → actual toolkit lookup; fixed owner roles win (T04/T05/T07/T09/T11/T14).

Out: actual control / unsupported.

## modal

ContentDialog with actual owner XamlRoot where required, ShowAsync, CloseButtonText and safe DefaultButton; apply T09/T11, return explicit result, no destructive default.

## theme-resource

In: toolkit + semantic color role.

Data: [winxaml-theme-keys](../quarks/winxaml-theme-keys.json) → toolkit → role.

Effect: ThemeResource for live values, ThemeDictionaries Light/Dark/HighContrast; StaticResource for invariant values. System theme unless user override; verify contrast.

Out: resolved brush / missing key.

## lightweight-style

Control.Resources with applicable theme resource key for small changes; implicit Style TargetType for shared default; preserve native state/role.

## material-surface

Use supported Fluent/Mica/Acrylic or owner fallback; Mica for long-lived window and Acrylic for transient overlay where supported; respect contrast, reduced effects and T01.

## frame-route

Frame.Navigate(page type, supported typed parameter); resolve/validate OnNavigatedTo parameter, actual page state and back stack. Uno.Extensions.Navigation only if selected for complex routes.

## back-route

WinUI NavigationView.BackRequested; UWP supported SystemNavigationManager.BackRequested plus in-app back; Uno supported target or NavigationBar; handle only consumed event, preserve back stack.

## activation-route

Register required protocol; WinUI AppInstance.GetCurrent().GetActivatedEventArgs/ExtendedActivationKind.Protocol, UWP OnActivated/ActivationKind.Protocol, Uno supported protocol callback; validate URI/parameter, route without granting authority.

## collection-realize

ItemsRepeater with virtualizing layout for custom WinUI lists; UWP/Uno ListView/GridView with default virtualizing ItemsStackPanel as supported; retain stable item identity, avoid unbounded scroll and unnecessary visual nesting.

## incremental-load

ISupportIncrementalLoading with HasMoreItems and LoadMoreItemsAsync, bounded page/cancel/error, ObservableCollection; stop at actual end.

## collection-group

CollectionViewSource IsSourceGrouped and actual grouped data; preserve group/item identities.

## ui-dispatch

WinUI/Uno capture live GUI DispatcherQueue, TryEnqueue and handle false; UWP owner CoreDispatcher.RunAsync(CoreDispatcherPriority.Normal,...). Do not obtain GUI queue on worker; stale/disposed result guarded.

## adaptive-state

VisualStateManager, VisualStateGroup, setters, AdaptiveTrigger.MinWindowWidth; measured content/owner breakpoints. UWP RelativePanel if useful.

## accessible-semantics

AutomationProperties.Name for unnamed controls; WinUI HeadingLevel for heading role; preserve native control semantics and actual AT output.

## key-navigation

AccessKey, KeyboardAccelerator where supported; UWP XYFocus for gamepad, tab/focus reachability; same command and target, do not duplicate UI.

## platform-proof

In: actual toolkit/target + required observation.

Data: [winxaml-platform-proof](../quarks/winxaml-platform-proof.json) → target provider choices.

Effect: actual keyboard/AT/theme/render/automation trace; missing target UNKNOWN.

Out: observation / error.

## visual-profile

Use actual supported Application Timeline/Memory tools or platform-specific profilers; same fixture and measured bottleneck.

Data (Uno): [uno-profile-tools](../quarks/uno-profile-tools.json).

## app-activation

WinUI OnLaunched LaunchActivatedEventArgs; route authorized parsed args, create host once; UWP skip heavy initialization on PrelaunchActivated if supported; Uno existing host startup.

## single-instance

WinUI AppInstance.FindOrRegisterForKey, RedirectActivationToAsync when not current; bind existing primary activation handler and handle redirect failure.

## state-save

WinUI local settings only when available for packaging mode; actual window close/navigation. UWP/Uno suspend GetDeferral, try await SaveAsync finally Complete, restore on activation; Uno desktop Window.Closed for synchronous/bounded persistence or earlier save.

## extended-execution

UWP ExtendedExecutionSession with applicable reason, RequestExtensionAsync result and Revoked handling; denial does not imply task completion; dispose session.

## window-management

WinUI Window.Activate, AppWindow, owner tracks windows and close; UWP supported CoreApplication.CreateNewView + dispatcher and TryShowAsStandaloneAsync; verify target availability.

## window-chrome

WinUI ExtendsContentIntoTitleBar and SetTitleBar(element); native resize/menu/non-drag controls; use actual host.

## window-backdrop

WinUI Window.SystemBackdrop with MicaBackdrop when supported; otherwise owner fallback.

## resources-merge

App.Resources ResourceDictionary.MergedDictionaries; Uno XamlControlsResources when required and compatible; order shared theme overrides intentionally.

## package-app

WinAppSDK installed package/bootstrapper as required, MSIX vs unpackaged by distribution; WindowsPackageType=None or EnableMsixTooling only in matching project mode; build/launch actual target.

## platform-service

Use actual target-specific API implementation only as needed; keep core logic free from UI/provider references; mock service boundary for scoped tests.

## toolkit-compatibility

Data: [winxaml-toolkit-identity](../quarks/winxaml-toolkit-identity.json) → toolkit.

Compare actual installed namespace/SDK/version and per-target API support. Unsupported/unknown → residual. No automatic upgrade.

## platform-variant

Data: [uno-platform-variant](../quarks/uno-platform-variant.json) for Uno.

Use supported target XAML/partial class/compile symbol; Windows handle only on compatible Windows target; UWP DeviceFamily resource/view only if supported. Default path + target test.

## renderer-target

Actual Uno.Sdk target frameworks and feature flags, Skia vs native by required behavior and measurement; unified desktop target only for supported installed version. Use existing host builder and do not replace target matrix without approval.

Data (Uno): [uno-renderer-target](../quarks/uno-renderer-target.json).

## target-build

Uno desktop conditional PublishAot where supported; WASM trimming/AOT settings by actual SDK and measurement, keep compatibility and test published artifact; no universal flag.

Data (Uno): [uno-build-options](../quarks/uno-build-options.json).

## hot-reload

Use existing IDE/SDK Hot Reload for scoped layout iteration; rebuild for actual runtime proof.

## connected-motion

UWP ConnectedAnimationService.PrepareToAnimate(key,source); destination GetAnimation/TryStart with matching identity and safe ordinary transition on failure/reduced motion.

## asset-generation

Uno.Resizetizer UnoImage with SVG and actual BaseSize; use existing selected feature, preserve owner glyph.

## wasm-splash

Uno browser index.html splash overlay, remove via supported JS interop only after first successful XAML navigation; accessible failure/retry.

## browser-feature

JSImport feature detection on supported WASM target; fallback on unsupported/denied result; no native-only assumption.

## offline-cache

Uno supported PWA manifest/service worker; choose cache/invalidation scope, verify offline and update behavior; no sensitive data caching by default.

Data (Uno): [uno-pwa-manifest](../quarks/uno-pwa-manifest.json).

## localize

Uno x:Uid and Strings/{lang}/Resources.resw matching property keys; actual locale/fallback; preserve owner names.

## text-scale

Use owner theme text resource such as BodyTextBlockFontSize and actual platform scaling; test enlarged text.

Data (Uno): [uno-text-resource](../quarks/uno-text-resource.json).

## structured-log

Existing ILogger<T> and host logging configuration if selected; structured parameters, avoid sensitive values; actual error remains visible.

## migration-choice

Use actual owner requirements and supported WinAppSDK migration guidance; WinUI 3 candidate for new Windows apps, no automatic migration or unsupported blanket preference.

## scaffold-choice

Template Studio or Uno.Sdk only if appropriate for a new authorized project; preserve existing project structure and owner dependencies.

