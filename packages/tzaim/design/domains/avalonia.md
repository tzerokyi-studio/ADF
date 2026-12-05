# avalonia — domain effects (candidates)

Entry: confirmed consumer toolkit/version/platform and authorized effect. Select a single needed effect via the existing capability menu; use [Tzaim contract](../CONTRACT.md) and [context](../UX_CONTEXT.md) for common design rules. [Stack index](../stack-references.json) routes by toolkit; review audit is separate from execution. Optional libraries apply only when already selected or separately authorized. No external skill is loaded. Each effect returns the actual changed artifact/observation or error; required evidence stays with the mission. Recipes are agent instructions, not callable runtime implementations or proof.

## typed-binding

Avalonia xmlns; x:DataType on view/template; enable compiled binding supported by version.

## namescope-binding

#ElementName.Property within actual NameScope.

## value-converter

FuncValueConverter or existing converter contract; preserve ConvertBack when applicable.

## aot-roots

Use project-supported trimmer roots; test actual PublishAot launch.

## state-selector

Control/class, :pointerover/:pressed/:focus and child/descendant selectors.

## style-resource

StyleInclude with actual resource URI.

## theme-variant

RequestedThemeVariant and DynamicResource; Fluent/Simple only if selected.

## data-grid

DataGrid with existing matching package/theme; actual tabular task.

## tree-view

TreeView/TreeDataTemplate ItemsSource.

## native-menu

NativeMenu for supported platform and owner commands.

## autocomplete

AutoCompleteBox with owner items and selection.

## tab-view

TabControl with bound selection/content.

## split-view

SplitView with actual pane state.

## flyout

Flyout/MenuFlyout owner-local commands and focus.

## accessible-name

AutomationProperties.Name and native semantics.

## keyboard-focus

TabIndex/KeyboardNavigation; visible focus.

## key-binding

HotKey/KeyBinding with same effective target.

## property-notify

INotifyPropertyChanged or existing MVVM toolkit; notify changing properties.

## collection-notify

ObservableCollection on required UI thread.

## restore-selection

Resolve selected stable key after membership changes.

## platform-service

Interface/platform implementation only for actual platform variation.

## storage-path

Path.Combine + Environment.SpecialFolder.

## asset-uri

avares:// resource URI.

## file-picker

TopLevel.StorageProvider.OpenFilePickerAsync; preserve cancel/denied result.

## tray-icon

TrayIcon/NativeMenu only when supported and requested.

## platform-variant

OnPlatform/OnFormFactor when supported.

## virtualized-list

ListBox or ItemsRepeater with virtualizing layout and constrained viewport; avoid nested unbounded scroll; use restore-selection.

## bitmap-scaling

RenderOptions.SetBitmapInterpolationMode if supported; nearest for pixel art, smoothing for photo.

## view-resolution

Existing MVVM/ViewLocator/UserControl by actual scope.

## app-lifetime

AppBuilder.UsePlatformDetect; OnFrameworkInitializationCompleted and IClassicDesktopStyleApplicationLifetime before MainWindow.

## service-lifetime

If selected, build one provider at composition root and dispose with host; no compulsory toolkit.

## navigation-route

Existing router/back stack or selected ReactiveUI RoutingState; RoutedViewHost or ContentControl.

## page-transition

CrossFade/PageSlide/CompositePageTransition; reduced-motion/rapid reversal.

## property-animation

Animation/KeyFrame/Setter or Transitions; bounded/reduced motion.

## ui-dispatch

Dispatcher.UIThread.Post or InvokeAsync.

## async-command

Selected AsyncRelayCommand/ReactiveCommand.CreateFromTask or existing async command; cancellation/reentry/error and job identity.

## window-chrome

ExtendClientAreaToDecorationsHint and supported ElementRole=TitleBar on draggable region; native resize/menu/non-drag controls.

## inspect-bindings

DevTools and applicable diagnostics.

## headless-interaction

Avalonia.Headless supported fixture; no desktop-render/OS claim.

## viewmodel-test

Actual unit tests for view model and Convert/ConvertBack.

## target-platform-test

Run actual target matrix; missing runtime UNKNOWN.

