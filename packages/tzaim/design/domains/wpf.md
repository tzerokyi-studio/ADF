# wpf — domain effects (candidates)

Entry: confirmed consumer toolkit/version/platform and authorized effect. Select a single needed effect via the existing capability menu; use [Tzaim contract](../CONTRACT.md) and [context](../UX_CONTEXT.md) for common design rules. [Stack index](../stack-references.json) routes by toolkit; review audit is separate from execution. Optional libraries apply only when already selected or separately authorized. No external skill is loaded. Each effect returns the actual changed artifact/observation or error; required evidence stays with the mission. Recipes are agent instructions, not callable runtime implementations or proof.

## xaml-scope

x:Class and scoped x:Name; attached layout properties.

## data-context

DataContext at owning root.

## binding-update

Binding with appropriate explicit UpdateSourceTrigger.

## property-notify

INotifyPropertyChanged; owner property.

## collection-notify

ObservableCollection.

## value-converter

IValueConverter with actual conversion contract.

## dependency-property

Register DependencyProperty with actual owner metadata.

## canonical-command

ICommand.CanExecute and CommandParameter; RelayCommand/DelegateCommand only if selected.

## key-binding

KeyBinding/InputBindings on actual effective target.

## routed-event

Set e.Handled only if consumed; no duplicate dispatch.

## validation

INotifyDataErrorInfo or existing ObservableValidator/DataAnnotations; preserve actual field/input and dependent validation.

## grid-layout

Grid RowDefinitions/ColumnDefinitions Auto/* and measured minimum.

## stack-layout

StackPanel with owner spacing.

## dock-layout

DockPanel by role.

## scroll-viewport

ScrollViewer only for real overflow; keep virtualized viewport bounded.

## resource-dictionary

ResourceDictionary and pack://application:,,, assets.

## style-role

TargetType, x:Key, BasedOn.

## resource-binding

StaticResource for invariant value; DynamicResource for live theme.

## control-template

ControlTemplate retaining semantic behavior.

## data-template

DataTemplate with actual data context.

## freeze-resource

Freezable brush/pen Freeze only if CanFreeze and immutable.

## theme-mode

.NET 9+ Fluent ThemeMode only where supported and chosen.

## async-io

async/await; avoid blocking dispatcher.

## cpu-task

Task.Run with appropriate cancellation and terminal outcome.

## ui-dispatch

Dispatcher.InvokeAsync/BeginInvoke where needed; Dispatcher.CheckAccess.

## progress-context

IProgress<T>/Progress<T> created on UI context.

## async-command

Selected AsyncRelayCommand or existing async command; cancel/error/reentry and stale result identity.

## virtualized-list

VirtualizingStackPanel.IsVirtualizing=True; recycling where suitable; constrained ScrollViewer; verify grouping/template does not disable it; stable selection.

## exception-boundary

App.DispatcherUnhandledException; log actual error; e.Handled only for known recoverable safe continuation, else propagate/controlled shutdown.

## accessible-name

AutomationProperties.Name; native Button/CheckBox roles.

## keyboard-focus

TabIndex/KeyboardNavigation and visible focus.

## high-contrast

SystemColors/SystemFonts when supported.

## logical-dpi

Use device-independent geometry and vector ink.

## monitor-dpi

Manifest PerMonitorV2 where supported; test real monitor transition.

## startup

App.OnStartup; existing MVVM owner.

## service-lifetime

Generic Host/DI only if chosen; dispose on shutdown.

## message-scope

CommunityToolkit.Mvvm/WeakReferenceMessenger only if selected; unsubscribe/dispose as required.

## view-code

Code-behind for view-specific effects, not duplicate business owner.

## profile-render

Existing Visual Studio tools/PerfView with real fixture.

## model-test

xUnit/NUnit and service fakes as applicable; actual errors.

## automation-test

Actual UI Automation, e.g. authorized FlaUI/Appium Windows provider; no mocked appearance claim.


## shared-net-scope

The following existing candidate effects also apply to WinUI/UWP/Uno consumers using the same .NET primitive, not their WPF-specific UI APIs. Verify actual target/package/version; UI notifications and progress use the actual owner thread. Existing WPF IDs are retained (no duplicate family registrations).

- [property-notify](#property-notify)
- [collection-notify](#collection-notify)
- [async-io](#async-io)
- [cpu-task](#cpu-task)
- [progress-context](#progress-context)
- [async-command](#async-command)
- [service-lifetime](#service-lifetime)
- [model-test](#model-test)

For optional MVVM Toolkit, `[ObservableProperty]` and `[RelayCommand]`/`AsyncRelayCommand` are alternatives only when the toolkit is already selected; use cancellation token and actual terminal/error state. `IProgress<T>` uses the intended UI context; `ConfigureAwait(false)` applies to library continuation only when no UI affinity is needed. Existing `IServiceProvider`/host scope may use selected Microsoft.Extensions.DI; register lifetimes according to actual ownership. Unit tests can use xUnit/MSTest/NUnit when available.
