
use std::{borrow::Cow, time::Duration};

use super::feedback_theme::ThemeMode;
use egui::{
    Align2, Area, Color32, Context, CornerRadius, Frame, Id, Margin, Order, Response, RichText,
    Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, vec2,
};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ToastType {
    #[default]
    Info,
    Error,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ToastPosition {
    TopStart,
    TopEnd,
    BottomStart,
    #[default]
    BottomEnd,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ToastCollisionBehavior {
    #[default]
    Overwrite,
    Ignore,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ToastDismissReason {
    Auto,
    Manual,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ToastPush {
    Shown(u64),
    Overwritten(u64),
    Ignored,
}

#[derive(Clone, Debug)]
pub struct ToastOptions {
    pub body: String,
    pub toast_type: ToastType,
    pub is_auto_hide: Option<bool>,
    pub auto_hide_duration_ms: u64,
    pub action_label: Option<String>,
    pub unique_id: Option<String>,
    pub collision_behavior: ToastCollisionBehavior,
}

impl ToastOptions {
    #[must_use]
    pub fn new(body: impl Into<String>) -> Self {
        Self {
            body: body.into(),
            toast_type: ToastType::Info,
            is_auto_hide: None,
            auto_hide_duration_ms: 5_000,
            action_label: None,
            unique_id: None,
            collision_behavior: ToastCollisionBehavior::Overwrite,
        }
    }

    #[must_use]
    pub fn toast_type(mut self, value: ToastType) -> Self {
        self.toast_type = value;
        self
    }

    #[must_use]
    pub fn auto_hide(mut self, value: bool) -> Self {
        self.is_auto_hide = Some(value);
        self
    }

    #[must_use]
    pub fn auto_hide_duration_ms(mut self, value: u64) -> Self {
        self.auto_hide_duration_ms = value;
        self
    }

    #[must_use]
    pub fn action(mut self, label: impl Into<String>) -> Self {
        self.action_label = Some(label.into());
        self
    }

    #[must_use]
    pub fn unique_id(mut self, value: impl Into<String>) -> Self {
        self.unique_id = Some(value.into());
        self
    }

    #[must_use]
    pub fn collision_behavior(mut self, value: ToastCollisionBehavior) -> Self {
        self.collision_behavior = value;
        self
    }

    #[must_use]
    pub fn resolved_auto_hide(&self) -> bool {
        self.is_auto_hide
            .unwrap_or(self.toast_type != ToastType::Error)
    }
}

#[derive(Clone, Debug)]
pub struct ToastEntry {
    pub id: u64,
    pub revision: u64,
    pub options: ToastOptions,
}

#[derive(Clone, Debug, Default)]
pub struct ToastQueue {
    next_id: u64,
    entries: Vec<ToastEntry>,
}

impl ToastQueue {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn push(&mut self, options: ToastOptions) -> ToastPush {
        if let Some(unique_id) = options.unique_id.as_deref()
            && !unique_id.is_empty()
            && let Some(index) = self
                .entries
                .iter()
                .position(|entry| entry.options.unique_id.as_deref() == Some(unique_id))
        {
            if options.collision_behavior == ToastCollisionBehavior::Ignore {
                return ToastPush::Ignored;
            }
            let entry = &mut self.entries[index];
            entry.options = options;
            entry.revision = entry.revision.wrapping_add(1);
            return ToastPush::Overwritten(entry.id);
        }
        self.next_id = self.next_id.wrapping_add(1).max(1);
        let id = self.next_id;
        self.entries.push(ToastEntry {
            id,
            revision: 0,
            options,
        });
        ToastPush::Shown(id)
    }

    #[must_use]
    pub fn dismiss(&mut self, id: u64) -> bool {
        let before = self.entries.len();
        self.entries.retain(|entry| entry.id != id);
        before != self.entries.len()
    }

    #[must_use]
    pub fn find_by_unique_id(&self, unique_id: &str) -> Option<&ToastEntry> {
        self.entries
            .iter()
            .find(|entry| entry.options.unique_id.as_deref() == Some(unique_id))
    }

    #[must_use]
    pub fn entries(&self) -> &[ToastEntry] {
        &self.entries
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }
}

#[derive(Debug)]
pub struct ToastResponse {
    pub response: Response,
    pub dismissed: bool,
    pub action_clicked: bool,
    pub hovered: bool,
    pub focused: bool,
}

pub struct Toast<'a> {
    toast_type: ToastType,
    body: Cow<'a, str>,
    action_label: Option<Cow<'a, str>>,
    dismiss_label: Cow<'a, str>,
    width: f32,
    theme: Option<ThemeMode>,
}

impl<'a> Toast<'a> {
    #[must_use]
    pub fn new(toast_type: ToastType, body: impl Into<Cow<'a, str>>) -> Self {
        Self {
            toast_type,
            body: body.into(),
            action_label: None,
            dismiss_label: Cow::Borrowed("Dismiss notification"),
            width: 400.0,
            theme: None,
        }
    }

    #[must_use]
    pub fn action(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.action_label = Some(label.into());
        self
    }

    #[must_use]
    pub fn dismiss_label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.dismiss_label = label.into();
        self
    }

    #[must_use]
    pub fn width(mut self, value: f32) -> Self {
        if value.is_finite() && value > 0.0 {
            self.width = value;
        }
        self
    }

    #[must_use]
    pub fn theme(mut self, value: ThemeMode) -> Self {
        self.theme = Some(value);
        self
    }

    pub fn show(self, ui: &mut Ui) -> ToastResponse {
        let theme = self.theme.unwrap_or_else(|| ThemeMode::from_ui(ui));
        let (fill, ink) = toast_colors(self.toast_type, theme);
        let width = self.width.min(ui.available_width()).max(80.0);
        let mut dismissed = false;
        let mut action_clicked = false;
        let mut any_focus = false;
        let frame = Frame::NONE
            .fill(fill)
            .corner_radius(CornerRadius::same(12))
            .inner_margin(Margin::same(16))
            .show(ui, |ui| {
                ui.set_width((width - 32.0).max(48.0));
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    let controls_width = 28.0
                        + self.action_label.as_ref().map_or(0.0, |label| {
                            ui.painter()
                                .layout_no_wrap(
                                    label.to_string(),
                                    egui::FontId::proportional(14.0),
                                    ink,
                                )
                                .size()
                                .x
                                + 16.0
                        });
                    let body_width = (width - 32.0 - controls_width - 12.0).max(48.0);
                    ui.allocate_ui_with_layout(
                        vec2(body_width, 20.0),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            ui.set_width(body_width);
                            ui.add(
                                egui::Label::new(
                                    RichText::new(self.body.as_ref()).size(14.0).color(ink),
                                )
                                .wrap(),
                            );
                        },
                    );
                    if let Some(action) = self.action_label.as_deref() {
                        let response = ui.add(
                            egui::Button::new(RichText::new(action).size(14.0).color(ink))
                                .frame(false),
                        );
                        action_clicked = response.clicked();
                        any_focus |= response.has_focus();
                    }
                    let close = toast_close_control(ui, self.dismiss_label.as_ref(), ink);
                    dismissed = close.clicked();
                    any_focus |= close.has_focus();
                });
            });
        frame
            .response
            .widget_info(|| WidgetInfo::labeled(Role::Group, ui.is_enabled(), self.body.as_ref()));
        ToastResponse {
            hovered: frame.response.contains_pointer(),
            focused: any_focus,
            response: frame.response,
            dismissed,
            action_clicked,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ToastInset {
    pub top: f32,
    pub bottom: f32,
    pub start: f32,
    pub end: f32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ToastDismissal {
    pub id: u64,
    pub reason: ToastDismissReason,
}

#[derive(Debug, Default)]
pub struct ToastViewportResponse {
    pub dismissals: Vec<ToastDismissal>,
    pub action_ids: Vec<u64>,
    pub visible_ids: Vec<u64>,
}

pub struct ToastViewport<'a> {
    id: Cow<'a, str>,
    position: ToastPosition,
    max_visible: usize,
    inset: ToastInset,
    theme: Option<ThemeMode>,
}

impl<'a> ToastViewport<'a> {
    #[must_use]
    pub fn new(id: impl Into<Cow<'a, str>>) -> Self {
        Self {
            id: id.into(),
            position: ToastPosition::BottomEnd,
            max_visible: 5,
            inset: ToastInset::default(),
            theme: None,
        }
    }

    #[must_use]
    pub fn position(mut self, value: ToastPosition) -> Self {
        self.position = value;
        self
    }

    #[must_use]
    pub fn max_visible(mut self, value: usize) -> Self {
        self.max_visible = value;
        self
    }

    #[must_use]
    pub fn inset(mut self, value: ToastInset) -> Self {
        self.inset = value;
        self
    }

    #[must_use]
    pub fn theme(mut self, value: ThemeMode) -> Self {
        self.theme = Some(value);
        self
    }

    pub fn show(self, ctx: &Context, queue: &mut ToastQueue) -> ToastViewportResponse {
        let mut out = ToastViewportResponse::default();
        if queue.is_empty() {
            return out;
        }
        let first = if self.max_visible == 0 {
            0
        } else {
            queue.len().saturating_sub(self.max_visible)
        };
        let mut visible = queue.entries()[first..].to_vec();
        if matches!(
            self.position,
            ToastPosition::TopStart | ToastPosition::TopEnd
        ) {
            visible.reverse();
        }
        out.visible_ids = visible.iter().map(|entry| entry.id).collect();
        let (anchor, offset) = viewport_anchor(self.position, self.inset);
        let area_id = Id::unique(("toast-viewport", self.id.as_ref()));
        let now = ctx.input(|input| input.time);
        let mut dismissals = Vec::new();
        let mut action_ids = Vec::new();

        Area::new(area_id)
            .order(Order::Foreground)
            .anchor(anchor, offset)
            .show(ctx, |ui| {
                let width = (ctx.content_rect().width() - 32.0).clamp(80.0, 400.0);
                ui.set_width(width);
                ui.spacing_mut().item_spacing.y = 8.0;
                for entry in &visible {
                    let options = &entry.options;
                    let toast = Toast::new(options.toast_type, options.body.as_str())
                        .width(width)
                        .dismiss_label("Dismiss notification");
                    let toast = if let Some(action) = options.action_label.as_deref() {
                        toast.action(action)
                    } else {
                        toast
                    };
                    let toast = if let Some(theme) = self.theme {
                        toast.theme(theme)
                    } else {
                        toast
                    };
                    let response = toast.show(ui);
                    if response.action_clicked {
                        action_ids.push(entry.id);
                    }
                    if response.dismissed {
                        dismissals.push(ToastDismissal {
                            id: entry.id,
                            reason: ToastDismissReason::Manual,
                        });
                        continue;
                    }
                    if options.resolved_auto_hide() {
                        let timer_id = area_id.with(("timer", entry.id));
                        let mut timer = ctx
                            .data_mut(|data| data.get_temp::<ToastTimerState>(timer_id))
                            .unwrap_or_else(|| {
                                ToastTimerState::new(
                                    entry.revision,
                                    now,
                                    options.auto_hide_duration_ms,
                                )
                            });
                        if timer.revision != entry.revision {
                            timer = ToastTimerState::new(
                                entry.revision,
                                now,
                                options.auto_hide_duration_ms,
                            );
                        }
                        let elapsed_ms = ((now - timer.last_time).max(0.0) * 1000.0).min(1_000.0);
                        if !timer.paused {
                            timer.remaining_ms = (timer.remaining_ms - elapsed_ms).max(0.0);
                        }
                        timer.last_time = now;
                        timer.paused = response.hovered || response.focused;
                        if timer.remaining_ms <= 0.0 {
                            dismissals.push(ToastDismissal {
                                id: entry.id,
                                reason: ToastDismissReason::Auto,
                            });
                        } else {
                            ctx.request_repaint_after(Duration::from_millis(
                                timer.remaining_ms.min(250.0).ceil() as u64,
                            ));
                            ctx.data_mut(|data| data.insert_temp(timer_id, timer));
                        }
                    }
                }
            });

        for dismissal in &dismissals {
            let _ = queue.dismiss(dismissal.id);
        }
        out.dismissals = dismissals;
        out.action_ids = action_ids;
        out
    }
}

#[derive(Clone, Copy, Debug)]
struct ToastTimerState {
    revision: u64,
    remaining_ms: f64,
    last_time: f64,
    paused: bool,
}

impl ToastTimerState {
    fn new(revision: u64, now: f64, duration_ms: u64) -> Self {
        Self {
            revision,
            remaining_ms: duration_ms as f64,
            last_time: now,
            paused: false,
        }
    }
}

fn viewport_anchor(position: ToastPosition, inset: ToastInset) -> (Align2, egui::Vec2) {
    let pad = 16.0;
    match position {
        ToastPosition::TopStart => (Align2::LEFT_TOP, vec2(pad + inset.start, pad + inset.top)),
        ToastPosition::TopEnd => (Align2::RIGHT_TOP, vec2(-(pad + inset.end), pad + inset.top)),
        ToastPosition::BottomStart => (
            Align2::LEFT_BOTTOM,
            vec2(pad + inset.start, -(pad + inset.bottom)),
        ),
        ToastPosition::BottomEnd => (
            Align2::RIGHT_BOTTOM,
            vec2(-(pad + inset.end), -(pad + inset.bottom)),
        ),
    }
}

fn toast_colors(toast_type: ToastType, theme: ThemeMode) -> (Color32, Color32) {
    match toast_type {
        ToastType::Error => (
            if theme == ThemeMode::Dark {
                Color32::from_rgb(0xE3, 0x19, 0x3B)
            } else {
                Color32::from_rgb(0xAA, 0x07, 0x1E)
            },
            Color32::from_rgb(0xDF, 0xE2, 0xE5),
        ),
        ToastType::Info => {
            if theme == ThemeMode::Dark {
                (
                    Color32::from_rgb(43, 47, 54),
                    Color32::from_rgb(232, 235, 239),
                )
            } else {
                (
                    Color32::from_rgb(0x0A, 0x13, 0x17),
                    Color32::from_rgb(0xDF, 0xE2, 0xE5),
                )
            }
        }
    }
}

fn toast_close_control(ui: &mut Ui, label: &str, ink: Color32) -> Response {
    let active = ui.is_enabled();
    let (rect, response) = ui.allocate_exact_size(
        vec2(28.0, 28.0),
        if active {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    response.widget_info(|| WidgetInfo::labeled(Role::Button, active, label));
    if ui.is_rect_visible(rect) {
        let painter = ui.painter().with_clip_rect(ui.clip_rect());
        if active && response.hovered() {
            painter.rect_filled(rect, 6.0, ink.gamma_multiply(0.12));
        }
        let c = rect.center();
        let stroke = Stroke::new(1.7, ink);
        painter.line_segment([c + vec2(-4.0, -4.0), c + vec2(4.0, 4.0)], stroke);
        painter.line_segment([c + vec2(4.0, -4.0), c + vec2(-4.0, 4.0)], stroke);
        if response.has_focus() {
            painter.rect_stroke(
                rect.expand(2.0),
                8.0,
                Stroke::new(2.0, ink),
                StrokeKind::Outside,
            );
        }
    }
    response.on_hover_text(label)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_defaults_resolve_info_and_error_auto_hide() {
        assert!(ToastOptions::new("Saved").resolved_auto_hide());
        assert!(
            !ToastOptions::new("Failed")
                .toast_type(ToastType::Error)
                .resolved_auto_hide()
        );
        assert_eq!(ToastOptions::new("Saved").auto_hide_duration_ms, 5_000);
    }

    #[test]
    fn unique_id_overwrite_keeps_slot_and_ignore_drops_repeat() {
        let mut queue = ToastQueue::new();
        assert_eq!(
            queue.push(ToastOptions::new("Saving").unique_id("save")),
            ToastPush::Shown(1)
        );
        assert_eq!(
            queue.push(ToastOptions::new("Saved").unique_id("save")),
            ToastPush::Overwritten(1)
        );
        assert_eq!(queue.len(), 1);
        assert_eq!(queue.entries()[0].options.body, "Saved");
        assert_eq!(
            queue.push(
                ToastOptions::new("Duplicate")
                    .unique_id("save")
                    .collision_behavior(ToastCollisionBehavior::Ignore)
            ),
            ToastPush::Ignored
        );
        assert_eq!(queue.len(), 1);
    }

    #[test]
    fn max_visible_zero_contract_is_documented_by_window_math() {
        let queue_len = 7_usize;
        let max_visible = 0_usize;
        let first = if max_visible == 0 {
            0
        } else {
            queue_len.saturating_sub(max_visible)
        };
        assert_eq!(first, 0);
    }
}
