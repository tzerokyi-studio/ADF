use crate::{
    Theme,
    tokens::{space, text},
};
use egui::{
    self, Align2, Button, Color32, FontId, Frame, Margin, Response, Stroke, StrokeKind, TextEdit,
    Ui, WidgetText, vec2,
};

pub const ACTION_HEIGHT: f32 = 32.0;
pub const ACTION_PADDING: f32 = space::MD;
pub const INPUT_HEIGHT: f32 = 32.0;
pub const INPUT_RADIUS: u8 = 8;

pub fn action(ui: &mut Ui, label: impl Into<WidgetText>, theme: Theme) -> Response {
    capsule_action(ui, label, None, theme)
}

fn capsule_action(
    ui: &mut Ui,
    label: impl Into<WidgetText>,
    selected: Option<bool>,
    theme: Theme,
) -> Response {
    ui.scope(|ui| {
        let style = ui.style_mut();
        style.spacing.button_padding = vec2(ACTION_PADDING, space::XS);
        style.spacing.interact_size.y = ACTION_HEIGHT;
        text::install(style);
        for (state, fill) in [
            (&mut style.visuals.widgets.inactive, theme.rail),
            (&mut style.visuals.widgets.hovered, theme.selection),
            (&mut style.visuals.widgets.active, theme.selection),
        ] {
            state.bg_fill = fill;
            state.weak_bg_fill = fill;
            state.bg_stroke = Stroke::NONE;
            state.fg_stroke.color = theme.ink;
        }
        style.visuals.selection.bg_fill = theme.selection;
        style.visuals.selection.stroke.color = theme.ink;
        if !ui.is_enabled() {
            ui.style_mut().visuals.override_text_color = Some(theme.disabled);
        }
        let button = match selected {
            Some(value) => Button::selectable(value, label),
            None => Button::new(label),
        };
        let response = ui.add(
            button
                .min_size(vec2(ACTION_HEIGHT, ACTION_HEIGHT))
                .corner_radius((ACTION_HEIGHT * 0.5) as u8),
        );
        if response.has_focus() && ui.is_enabled() {
            ui.painter().rect_stroke(
                response.rect,
                response.rect.height() * 0.5,
                Stroke::new(1.0, theme.focus),
                StrokeKind::Inside,
            );
        }
        response
    })
    .inner
}

fn input_frame(theme: Theme) -> Frame {
    Frame::new()
        .fill(theme.rail)
        .corner_radius(INPUT_RADIUS)
        .inner_margin(Margin::symmetric(space::SM as i8, space::XS as i8))
}

pub fn singleline<'a>(value: &'a mut dyn egui::TextBuffer, theme: Theme) -> TextEdit<'a> {
    TextEdit::singleline(value)
        .font(FontId::proportional(text::BODY))
        .align(Align2::LEFT_CENTER)
        .min_size(vec2(0.0, INPUT_HEIGHT))
        .frame(input_frame(theme))
}

pub fn multiline<'a>(value: &'a mut dyn egui::TextBuffer, theme: Theme) -> TextEdit<'a> {
    TextEdit::multiline(value)
        .font(FontId::proportional(text::BODY))
        .align(Align2::LEFT_TOP)
        .frame(input_frame(theme))
}

pub fn switch(ui: &mut Ui, value: &mut bool, label: &str, theme: Theme) -> Response {
    const TRACK_W: f32 = 36.0;
    const TRACK_H: f32 = 20.0;
    let font = FontId::proportional(text::BODY);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), theme.ink);
    let width = (galley.size().x + space::MD + TRACK_W).min(ui.available_width().max(TRACK_W));
    let (rect, mut response) =
        ui.allocate_exact_size(vec2(width, ACTION_HEIGHT), egui::Sense::click());
    let enabled = ui.is_enabled();
    if enabled && response.clicked() {
        *value = !*value;
        response.mark_changed();
    }
    response
        .widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, enabled, *value, label));
    let track = egui::Rect::from_center_size(
        rect.right_center() - vec2(TRACK_W * 0.5, 0.0),
        vec2(TRACK_W, TRACK_H),
    );
    let painter = ui.painter();
    painter
        .with_clip_rect(
            egui::Rect::from_min_max(
                rect.min,
                egui::pos2(track.left() - space::XS, rect.bottom()),
            )
            .intersect(ui.clip_rect()),
        )
        .text(
            rect.left_center(),
            Align2::LEFT_CENTER,
            label,
            font,
            if enabled { theme.ink } else { theme.disabled },
        );
    let t = crate::theme::state_progress(ui, response.id.with("switch"), *value, false);
    let opacity = if enabled { 1.0 } else { 0.5 };
    painter.rect_filled(
        track,
        TRACK_H * 0.5,
        crate::theme::mix_ink(theme.rail, theme.focus, t).gamma_multiply(opacity),
    );
    let x = egui::lerp(
        track.left() + TRACK_H * 0.5..=track.right() - TRACK_H * 0.5,
        t,
    );
    painter.circle_filled(
        egui::pos2(x, track.center().y),
        TRACK_H * 0.35,
        Color32::WHITE.gamma_multiply(opacity),
    );
    if enabled && (response.has_focus() || response.hovered()) {
        painter.rect_stroke(
            track,
            TRACK_H * 0.5,
            Stroke::new(1.0, theme.focus),
            StrokeKind::Inside,
        );
    }
    response
}

pub fn swatch(ui: &mut Ui, color: Color32, selected: bool, label: &str, theme: Theme) -> Response {
    let (rect, response) =
        ui.allocate_exact_size(vec2(ACTION_HEIGHT, ACTION_HEIGHT), egui::Sense::click());
    let enabled = ui.is_enabled();
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::RadioButton, enabled, selected, label)
    });
    let painter = ui.painter();
    let radius = rect.height() * 0.30;
    painter.circle_filled(
        rect.center(),
        radius,
        color.gamma_multiply(if enabled { 1.0 } else { 0.5 }),
    );
    painter.circle_stroke(rect.center(), radius, Stroke::new(1.0, theme.muted));
    if selected || (enabled && (response.hovered() || response.has_focus())) {
        painter.circle_stroke(
            rect.center(),
            radius + space::XS,
            Stroke::new(if selected { 2.0 } else { 1.0 }, theme.focus),
        );
    }
    response
}

pub fn selection_row(
    ui: &mut Ui,
    selected: bool,
    label: impl Into<WidgetText>,
    theme: Theme,
) -> Response {
    capsule_action(ui, label, Some(selected), theme)
}

pub fn selection_tile(
    ui: &mut Ui,
    size: egui::Vec2,
    selected: bool,
    label: impl Into<WidgetText>,
    theme: Theme,
) -> Response {
    let fill = if selected {
        theme.selection
    } else {
        theme.rail
    };
    ui.add_sized(
        size,
        Button::new(label).fill(fill).corner_radius(INPUT_RADIUS),
    )
}

pub fn collection_choice<T: Copy + PartialEq>(
    ui: &mut Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    current: &str,
    value: &mut T,
    items: &[(T, &str)],
) -> bool {
    let before = *value;
    egui::ComboBox::from_id_salt(id)
        .selected_text(current)
        .show_ui(ui, |ui| {
            for &(item, label) in items {
                ui.selectable_value(value, item, label);
            }
        });
    *value != before
}

fn completion_scale(ui: &Ui, response: &Response) -> f32 {
    if !ui.is_enabled() || !response.enabled() || ui.style().animation_time <= 0.0 {
        return 1.0;
    }
    let hover = crate::theme::state_progress(
        ui,
        response.id.with("action-motion"),
        response.hovered() || response.has_focus(),
        false,
    );
    let press = crate::theme::state_progress(
        ui,
        response.id.with("action-press"),
        response.is_pointer_button_down_on(),
        false,
    );
    1.0 + 0.12 * hover - 0.08 * press
}

pub const COMPLETION_HIT: f32 = 36.0;
pub const COMPLETION_DIAMETER: f32 = 18.0;
pub const COMPLETION_GAP: f32 = space::MD;

pub fn completion(ui: &mut Ui, value: &mut bool, label: &str, theme: Theme) -> Response {
    completion_with_mark(ui, value, label, theme, None)
}

pub fn completion_with_mark(
    ui: &mut Ui,
    value: &mut bool,
    label: &str,
    theme: Theme,
    mark: Option<Color32>,
) -> Response {
    let font = FontId::proportional(text::BODY);
    let label_width = (ui.available_width() - COMPLETION_HIT - COMPLETION_GAP).max(1.0);
    let galley = ui
        .painter()
        .layout(label.to_owned(), font, Color32::PLACEHOLDER, label_width);
    let size = vec2(
        COMPLETION_HIT + COMPLETION_GAP + galley.size().x,
        COMPLETION_HIT.max(galley.size().y),
    );
    let (rect, layout) = ui.allocate_exact_size(size, egui::Sense::hover());
    let hit = egui::Rect::from_min_size(rect.min, vec2(COMPLETION_HIT, rect.height()));
    let mut response = ui.interact(
        hit,
        layout.id.with("completion-circle"),
        egui::Sense::click(),
    );
    let enabled = ui.is_enabled() && response.enabled();
    if enabled && response.clicked() {
        *value = !*value;
        response.mark_changed();
    }
    response
        .widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, enabled, *value, label));
    let scale = completion_scale(ui, &response);
    let selected =
        crate::theme::state_progress(ui, response.id.with("completion-selected"), *value, false);
    let center = rect.left_center() + vec2(COMPLETION_HIT * 0.5, 0.0);
    let radius = COMPLETION_DIAMETER * 0.5 * scale;
    let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    painter.circle_filled(
        center + vec2(0.0, 2.0),
        radius + 1.0,
        Color32::from_black_alpha(40),
    );
    let fill = if mark.is_some() {
        crate::theme::mix_ink(theme.muted, theme.rail, selected)
    } else {
        crate::theme::mix_ink(theme.muted, theme.focus, selected)
    };
    painter.circle_filled(
        center,
        radius,
        fill.gamma_multiply(if enabled { 1.0 } else { 0.5 }),
    );
    if let Some(color) = mark
        && selected > 0.001
    {
        let k = 1.0 + 0.12 * selected;
        let color = color.gamma_multiply(selected * if enabled { 1.0 } else { 0.5 });
        let points = [
            center + vec2(-8.0, 0.0) * k * scale,
            center + vec2(-2.0, 6.0) * k * scale,
            center + vec2(10.0, -9.0) * k * scale,
        ];
        painter.add(egui::Shape::line(
            points.to_vec(),
            egui::Stroke::new(3.4 * scale, color),
        ));
    }
    let ink = if !enabled {
        theme.disabled
    } else if *value {
        theme.muted
    } else {
        theme.ink
    };
    painter.galley(
        egui::pos2(
            rect.left() + COMPLETION_HIT + COMPLETION_GAP,
            rect.center().y - galley.size().y * 0.5,
        ),
        galley,
        ink,
    );
    if enabled && response.has_focus() {
        painter.circle_stroke(
            center,
            COMPLETION_HIT * 0.5 - 2.0,
            Stroke::new(1.0, theme.focus),
        );
    }
    response
}

pub fn checkbox(
    ui: &mut Ui,
    value: &mut bool,
    label: impl Into<WidgetText>,
    theme: Theme,
) -> Response {
    ui.scope(|ui| {
        let style = ui.style_mut();
        text::install(style);
        style.spacing.interact_size.y = ACTION_HEIGHT;
        style.visuals.selection.bg_fill = theme.focus;
        style.visuals.selection.stroke.color = theme.highlight;
        style.visuals.widgets.inactive.bg_fill = theme.rail;
        style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, theme.muted);
        style.visuals.widgets.hovered.bg_fill = theme.hover;
        style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, theme.focus);
        ui.add(egui::Checkbox::new(value, label))
    })
    .inner
}

pub fn number<T: egui::emath::Numeric>(
    ui: &mut Ui,
    value: &mut T,
    range: std::ops::RangeInclusive<T>,
    suffix: &str,
    theme: Theme,
) -> Response {
    ui.scope(|ui| {
        let style = ui.style_mut();
        text::install(style);
        style.spacing.interact_size.y = INPUT_HEIGHT;
        style.spacing.button_padding = vec2(space::SM, space::XS);
        super::controls::quiet_number_style(style, theme);
        let response = ui.add(egui::DragValue::new(value).range(range).suffix(suffix));
        if response.has_focus() && ui.is_enabled() {
            ui.painter().rect_stroke(
                response.rect,
                INPUT_RADIUS,
                Stroke::new(1.0, theme.focus),
                StrokeKind::Inside,
            );
        }
        response
    })
    .inner
}

pub fn slider<T: egui::emath::Numeric>(
    ui: &mut Ui,
    value: &mut T,
    range: std::ops::RangeInclusive<T>,
    step: Option<f64>,
    label: &str,
    theme: Theme,
) -> Response {
    ui.scope(|ui| {
        let width = ui.available_width().max(1.0);
        let style = ui.style_mut();
        style.spacing.slider_width = width;
        style.spacing.slider_rail_height = space::XS;
        style.spacing.interact_size.y = ACTION_HEIGHT;
        style.visuals.handle_shape = egui::style::HandleShape::Circle;
        style.visuals.widgets.inactive.bg_fill = theme.rail;
        style.visuals.widgets.inactive.fg_stroke.color = theme.focus;
        style.visuals.widgets.hovered.fg_stroke.color = theme.focus;
        style.visuals.widgets.active.fg_stroke.color = theme.focus;
        style.visuals.selection.bg_fill = theme.focus;
        let mut slider = egui::Slider::new(value, range).show_value(false);
        if let Some(step) = step {
            slider = slider.step_by(step);
        }
        let response = ui.add(slider);
        response.widget_info(|| egui::WidgetInfo::slider(ui.is_enabled(), value.to_f64(), label));
        response
    })
    .inner
}

pub fn icon_action(
    ui: &mut Ui,
    id: &'static str,
    label: &str,
    paint_icon: impl FnOnce(&Ui, egui::Pos2, f32, Color32),
) -> Response {
    ui.push_id(id, |ui| {
        let theme = Theme::from_ui(ui);
        let (rect, response) =
            ui.allocate_exact_size(vec2(ACTION_HEIGHT, ACTION_HEIGHT), egui::Sense::click());
        let state = crate::theme::ControlState::from_response(ui, &response, false);
        if let Some(fill) = super::controls::quiet_icon_fill(state, theme) {
            ui.painter().rect_filled(rect, ACTION_HEIGHT * 0.5, fill);
        }
        if response.has_focus() && state.enabled {
            ui.painter().rect_stroke(
                rect,
                ACTION_HEIGHT * 0.5,
                Stroke::new(1.0, theme.focus),
                StrokeKind::Inside,
            );
        }
        paint_icon(ui, rect.center(), space::XL, state.ink(theme));
        response
            .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, state.enabled, label));
        response.on_hover_text(label)
    })
    .inner
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn completion_circle_has_fixed_native_hit_and_preserves_disabled_value() {
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let mut selected = true;
            let theme = Theme::from_ui(ui);
            let first = completion(ui, &mut selected, "Task", theme);
            let second = ui
                .add_enabled_ui(false, |ui| {
                    completion_with_mark(ui, &mut selected, "완료", theme, Some(theme.focus))
                })
                .inner;
            assert_eq!(first.rect.width(), COMPLETION_HIT);
            assert_eq!(second.rect.width(), COMPLETION_HIT);
            assert!(first.rect.height() >= COMPLETION_HIT);
            assert!(!second.enabled());
            assert!(!second.changed());
            assert!(selected);
        });
        output.textures_delta.clear();
    }

    #[test]
    fn native_actions_are_intrinsic_and_theme_independent() {
        let ctx = egui::Context::default();
        for theme in [Theme::light(), Theme::dark()] {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        vec2(600.0, 240.0),
                    )),
                    ..Default::default()
                },
                |ui| {
                    let short = action(ui, "OK", theme);
                    let long = action(ui, "A much longer translated action", theme);
                    assert!(short.rect.height() >= ACTION_HEIGHT);
                    assert!(long.rect.width() > short.rect.width());
                    let selected = selection_row(ui, true, "선택", theme);
                    assert!(selected.rect.height() >= ACTION_HEIGHT);
                    let disabled = ui
                        .add_enabled_ui(false, |ui| action(ui, "Disabled", theme))
                        .inner;
                    assert!(!disabled.clicked());
                    let mut value = true;
                    let response = switch(ui, &mut value, "설정", theme);
                    assert!(response.rect.height() >= ACTION_HEIGHT);
                    assert!(value);
                    let mut completed = false;
                    let check = checkbox(ui, &mut completed, "Task", theme);
                    assert!(!check.changed());
                    let mut number_value = 25u32;
                    let numeric = number(ui, &mut number_value, 1..=120, " min", theme);
                    assert!(!numeric.changed());
                    slider(ui, &mut number_value, 1..=120, Some(1.0), "Minutes", theme);
                    assert_eq!(number_value, 25);
                },
            );
            output.textures_delta.clear();
        }
    }
}
