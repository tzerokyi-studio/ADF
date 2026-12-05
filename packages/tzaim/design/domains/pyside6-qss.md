# pyside6-qss — domain effects (candidates)

Entry: confirmed consumer toolkit/version/platform and authorized effect. Select a single needed effect via the existing capability menu; use [Tzaim contract](../CONTRACT.md) and [context](../UX_CONTEXT.md) for common design rules. [Stack index](../stack-references.json) routes by toolkit; review audit is separate from execution. Optional libraries apply only when already selected or separately authorized. No external skill is loaded. Each effect returns the actual changed artifact/observation or error; required evidence stays with the mission. Recipes are agent instructions, not callable runtime implementations or proof.

## theme-mode

With selected QFluentWidgets, setTheme(Theme.AUTO); retain per-widget QSS. Otherwise use QPalette.

## theme-accent

setThemeColor with selected ThemeColor preset; derive variants.

## label-role

BodyLabel/CaptionLabel or other selected library role; use owner role scale.

## fluent-layout

VBoxLayout/HBoxLayout/GridLayout if available; owner spacing wins.

## fluent-card

SimpleCardWidget/CardWidget/ElevatedCardWidget by actual role.

## fluent-page

FluentWindow.addSubInterface(page, icon, label) when selected.

## navigation-icon

FluentIcon if compatible with fixed Tzaim glyphs; use canonical icon family.

## content-height

QBoxLayout.addWidget without stretch; QSizePolicy.Preferred or Expanding horizontally, Maximum vertically; trailing addStretch absorbs surplus.

## layout-spacing

layout.setSpacing(owner token).

## scroll-viewport

QScrollArea.setWidgetResizable(True); match viewport background.

## retained-page

QStackedWidget with owned pages.

## minimum-window

setMinimumSize from layout and content.

## layout-weight

QBoxLayout.setStretch by task priority; card/table choice and body/caption weight use Tzaim context.

## property-animation

Retain QPropertyAnimation as attribute/child; bind actual maximumWidth, pos or opacity effect; owner motion values.

## easing-curve

QEasingCurve.OutCubic for entering panels, OutQuart for counters; selected owner motion policy.

## animation-retrigger

Guard isRunning for ignored repeats or retarget from current value for allowed reversal; no stale start.

## reduced-motion

Use actual OS preference; immediate target; animate meaningful user changes only.

## worker-one-shot

Subclass QThread.run; emit result/error signals; retain thread until finished.

## worker-affinity

QObject.moveToThread(thread) before starting; retain worker/thread ownership.

## worker-start

Connect thread.started to worker.run, then thread.start(); check affinity.

## queued-result

Declare Signal; connect to QObject @Slot with Qt.ConnectionType.QueuedConnection; no QWidget mutation in worker.

## defer-ui

QTimer.singleShot(ms, owner callback); guard lifetime; no sleep/processEvents in GUI.

## progress-throttle

Use monotonic interval; reference 100 ms only if measured; emit terminal result regardless.

## progress-display

QProgressBar.setRange/setValue; 0,0 if total unknown; truthful count/ETA; no setFocus.

## cancel-worker

Thread-safe event or requestInterruption checked by worker; mark stopping until actual acknowledgment.

## result-identity

Tag Signal result with job identity; compare live owner job, mark stale snapshots.

## worker-quit

worker.finished.connect(thread.quit); quit is not interruption of blocking work.

## worker-dispose

thread.finished.connect(worker.deleteLater); retain thread/worker until finished; release references after completion.

## close-pending

Request cooperative cancellation; keep close pending until finished; bounded wait only when safe, no GUI-callback deadlock or terminate.

## model-view

QAbstractListModel/QAbstractItemModel rowCount/data with Qt.ItemDataRole and stable IDs; QListView/QTableView.setModel.

## delegate-paint

QStyledItemDelegate.paint/sizeHint; QStyle selected stronger than hover.

## model-reset

beginResetModel/endResetModel around replacement.

## model-delta

beginInsertRows/endInsertRows or dataChanged; matching valid indexes.

## restore-selection

Resolve stable ID to current model index after filter/reorder/reset.

## dialog-owner

Parent QMessageBox to actual owner; target/consequence/count/size and explicit destructive activation; T09/T11 decide if confirmation needed.

## safe-default

QMessageBox.setDefaultButton(cancel); preserve Escape and owner focus return.

## accessible-name

setAccessibleName(semantic label); owner-sized hit area and canonical icon.

## keyboard-focus

setFocusPolicy(Qt.StrongFocus), QWidget.setTabOrder; visible focus.

## label-buddy

QLabel.setBuddy(field).

## search-control

SearchLineEdit if supplied by chosen toolkit; otherwise owner input.

## input-validator

QLineEdit.setValidator(QIntValidator/QDoubleValidator); specific inline correction; preserve paste/IME.

## spin-range

Use native spinbox setRange/validation; not QLineEdit-only API.

## antialias

QPainter.RenderHint.Antialiasing.

## dpr-buffer

QImage/QPixmap physical size = logical size × devicePixelRatioF; setDevicePixelRatio.

## paint-cache

Key/invalidate by geometry/theme/DPR/content; measure cost.

## hidden-paint

Avoid hidden repaint, retain authoritative state and resume rendering.

## worker-dispatch

Managed worker molecule (new unparented QObject, live GUI owner, one QThread; result: started worker plus bound GUI result path):

1. [worker-affinity](#worker-affinity) → worker bound to thread.
2. [queued-result](#queued-result) → GUI receiver bound before start.
3. [worker-quit](#worker-quit) and [worker-dispose](#worker-dispose) → finished cleanup wired before start.
4. [worker-start](#worker-start) → start and retain handles until finished.

Cancellation and close policy are conditional caller obligations; no synchronous wait on GUI callbacks. Return partial setup/error without starting on failed binding.

## async-job

[Conditional route Quark](pyside6-async-job.json). Managed-worker, one-shot and GUI-delay routes are alternatives for the actual operation; select only missing effects. For one-shot, bind the queued result and finished lifecycle before thread start; for managed worker use [worker-dispatch](#worker-dispatch). Progress, cancellation, job identity and close are selected when applicable. Cancel/close precedes disposal; return actual job/terminal state and runtime evidence, or unresolved state. Existing route selects effects, not execution order or authority.
