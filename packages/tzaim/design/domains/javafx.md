# javafx — domain effects (candidates)

Entry: confirmed consumer toolkit/version/platform and authorized effect. Select a single needed effect via the existing capability menu; use [Tzaim contract](../CONTRACT.md) and [context](../UX_CONTEXT.md) for common design rules. [Stack index](../stack-references.json) routes by toolkit; review audit is separate from execution. Optional libraries apply only when already selected or separately authorized. No external skill is loaded. Each effect returns the actual changed artifact/observation or error; required evidence stays with the mission. Recipes are agent instructions, not callable runtime implementations or proof.

## stage-start

Application.start(Stage) and actual owner scene.

## fxml-load

FXMLLoader with getResource, explicit IOException; @FXML fx:id, view behavior owner.

## classpath-resource

Classpath getResource/getResourceAsStream.

## module-access

javafx.controls/javafx.fxml and opens controller package.

## package-app

jlink/jpackage if chosen; verify packaged launch.

## writable-path

Use actual platform user directories, not packaged resource path.

## css-role

CSS classes/looked-up colors on root; owner tokens and fixed roles; elevation by role.

## theme-switch

User-agent stylesheet + app CSS, centralized change and contrast. AtlantaFX/Primer only if selected.

## icon-provider

Ikonli only if chosen; fixed glyphs first.

## native-control

ControlsFX only if chosen and needed; retain owner role.

## shell-layout

BorderPane regions by task.

## form-layout

GridPane with column constraints, USE_COMPUTED_SIZE and shared Insets.

## group-layout

VBox/HBox with hgrow/vgrow and measured minimum.

## table-empty

TableView.setPlaceholder with relevant context.

## table-columns

TableView column roles and owner sorting/filtering.

## selection-summary

Derive from actual selection; owner-local context actions and meaningful sections.

## observable-list

FXCollections.observableArrayList.

## cell-value

TableColumn.cellValueFactory with typed property or ReadOnlyObjectWrapper.

## property-binding

Bind disabled/visible/text/progress to actual source; unbind before authority changes.

## listener-lifetime

Register listener with scoped removal on dispose.

## virtualized-collection

TableView/ListView native virtualization with bounded viewport.

## cell-reuse

Cell factory updateItem calls super; clear text/graphic/actions on empty or reused item.

## collection-bulk

setAll/addAll with actual item identity.

## paged-data

Server paging/filter only when measured and supported.

## restore-selection

Restore relevant item after bulk/filter/reorder.

## canonical-action

setOnAction/@FXML handler.

## key-binding

Scene accelerators/event filters to canonical effective target.

## label-for

Label.setLabelFor(field); unique mnemonic.

## accessible-name

accessibleText with visible keyboard focus and native roles.

## input-formatter

TextFormatter filter/converter; preserve paste/IME/boundary values.

## field-error

Actual owner validation/error state; tooltip only as owner policy permits.

## modal-owner

Dialog<T>/DialogPane or Stage; initOwner/initModality before show; showAndWait only with appropriate nested loop; return explicit result, T09/T11 safe route.

## background-task

Task/Service.call off FX thread via existing executor; actual terminal outcome.

## task-progress

updateProgress/updateMessage; bind progress/message properties.

## ui-dispatch

FX-thread handlers or Platform.runLater; Platform.isFxApplicationThread.

## background-image

Image backgroundLoading when appropriate; handle load error.

## cancel-task

Task.cancel; cooperative interruption, acknowledge actual terminal result.

## result-identity

Bind result to live job identity; ignore disposed/stale owner.

## scene-content

Reuse Scene for ordinary state updates; shell navigator owns content.

## view-cache

Cache only with valid state and disposal policy.

## role-navigation

Derive visible routes from authorized commands; UI not authorization.

## page-transition

Native transitions with bounded/reduced-motion fallback.

## workflow-state

Bind semantic row style and action enabled state to actual operation identity.

## retry-context

Reuse T14 and analyze.actionable-feedback; keep form/table data, actual failure and operation identity.

## screen-model

Use model properties with actual state owner.

## controller-factory

FXMLLoader controller factory or existing DI; no forced provider.

## service-owner

Actual service owns operation and applicable audit; UI does not grant authority.

## preferences

java.util.prefs.Preferences if suitable; separate endpoints/config.

## interaction-test

TestFX if authorized/available; actual form/dialog/navigation/theme fixture.

## service-test

Service fakes for bounded happy/failure paths; real OS/render proof separate.

