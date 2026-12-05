use crate::{
    Theme,
    materials::{
        optical::{inset_glass, paint_raised_glass},
        paint_flat_progress, paint_glass_selection,
    },
    scroll::scroll_style,
    theme::mix_ink,
    tokens::{ACCENT, CANVAS, FIELD_HEIGHT, FIELD_RADIUS},
};
use egui;

pub(crate) fn quiet_icon_fill(
    state: crate::theme::ControlState,
    theme: Theme,
) -> Option<egui::Color32> {
    state.emphasized().then_some(theme.hover)
}

pub(crate) fn quiet_number_style(style: &mut egui::Style, theme: Theme) {
    let widgets = &mut style.visuals.widgets;
    widgets.inactive.bg_fill = egui::Color32::TRANSPARENT;
    widgets.inactive.weak_bg_fill = egui::Color32::TRANSPARENT;
    widgets.hovered.bg_fill = theme.hover;
    widgets.hovered.weak_bg_fill = theme.hover;
    widgets.active.bg_fill = theme.selection;
    widgets.active.weak_bg_fill = theme.selection;
    widgets.inactive.bg_stroke = egui::Stroke::NONE;
    widgets.hovered.bg_stroke = egui::Stroke::NONE;
    widgets.active.bg_stroke = egui::Stroke::NONE;
    style.visuals.extreme_bg_color = theme.selection;
}

fn icon_response(
    ui: &egui::Ui,
    rect: egui::Rect,
    response: &egui::Response,
    label: &str,
    paint_icon: impl FnOnce(&egui::Ui, egui::Pos2, f32, egui::Color32, f32),
    revealed: bool,
) -> bool {
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), label));
    let theme = Theme::from_ui(ui);
    let state = crate::theme::ControlState::from_response(ui, response, false);
    if revealed || state.emphasized() {
        if let Some(fill) = quiet_icon_fill(state, theme) {
            ui.painter()
                .circle_filled(rect.center(), rect.width().min(rect.height()) * 0.5, fill);
        }
        paint_icon(ui, rect.center(), 18.0, state.ink(theme), 1.8);
        if state.enabled && response.has_focus() {
            ui.painter().circle_stroke(
                rect.center(),
                rect.width().min(rect.height()) * 0.5 - 1.0,
                egui::Stroke::new(1.0, theme.focus),
            );
        }
    }
    response.clone().on_hover_text(label);
    state.enabled
        && (response.clicked()
            || (response.has_focus()
                && ui.input(|input| {
                    input.key_pressed(egui::Key::Enter) || input.key_pressed(egui::Key::Space)
                })))
}

pub fn icon_action(
    ui: &mut egui::Ui,
    id: &'static str,
    label: &str,
    paint_icon: impl FnOnce(&egui::Ui, egui::Pos2, f32, egui::Color32, f32),
) -> bool {
    ui.push_id(id, |ui| {
        let hit = crate::tokens::geometry::ICON_HIT;
        let (rect, response) = ui.allocate_exact_size(egui::vec2(hit, hit), egui::Sense::click());
        icon_response(ui, rect, &response, label, paint_icon, true)
    })
    .inner
}

pub fn glass_text_field(
    ui: &mut egui::Ui,
    text: &mut dyn egui::TextBuffer,
    id: impl std::hash::Hash + std::fmt::Debug,
    hint: &str,
    width: f32,
    rows: usize,
    label_width: f32,
) -> egui::Response {
    let label_width = if rows == 1 {
        label_width.min(width * 0.47).min(120.0)
    } else {
        0.0
    };
    if label_width <= 0.0 {
        return glass_input(ui, text, id, hint, width, rows);
    }

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        let (label_slot, _) =
            ui.allocate_exact_size(egui::vec2(label_width, FIELD_HEIGHT), egui::Sense::hover());
        let response = glass_input(ui, text, id, "", (width - label_width - 2.0).max(1.0), rows);
        let rect = egui::Rect::from_min_max(
            egui::pos2(label_slot.left(), response.rect.top()),
            egui::pos2(label_slot.right(), response.rect.bottom()),
        );
        let painter = ui.painter().with_clip_rect(rect);
        paint_raised_glass(&painter, rect, FIELD_RADIUS, 0.0, 1.0);
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            hint,
            egui::FontId::proportional(11.0),
            egui::Color32::from_gray(207),
        );
        response
    })
    .inner
}

fn glass_input(
    ui: &mut egui::Ui,
    text: &mut dyn egui::TextBuffer,
    id: impl std::hash::Hash + std::fmt::Debug,
    hint: &str,
    width: f32,
    rows: usize,
) -> egui::Response {
    let height = if rows == 1 {
        FIELD_HEIGHT
    } else {
        rows as f32 * 21.0 + 6.0
    };
    let background = ui.painter().add(egui::Shape::Noop);
    let widget = if rows == 1 {
        egui::TextEdit::singleline(text).align(egui::Align2::LEFT_CENTER)
    } else {
        egui::TextEdit::multiline(text)
            .desired_rows(rows)
            .align(egui::Align2::LEFT_TOP)
    };
    let response = ui.add_sized(
        [width, height],
        widget
            .id_salt(id)
            .hint_text(hint)
            .frame(egui::Frame::new().inner_margin(egui::Margin {
                left: 10,
                right: 10,
                top: 2,
                bottom: 2,
            }))
            .min_size(egui::vec2(width, height))
            .desired_width(width),
    );
    let strength = ui.ctx().animate_bool_with_time(
        response.id.with("inset-glass-focus"),
        response.hovered() || response.has_focus(),
        0.15,
    );
    ui.painter()
        .set(background, inset_glass(response.rect, strength));
    response
}

pub fn glass_button(ui: &mut egui::Ui, label: &str, enabled: bool) -> bool {
    let font = egui::FontId::proportional(12.0);
    let width = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), egui::Color32::WHITE)
        .rect
        .width()
        + 22.0;
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(width, 28.0),
        if enabled {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        },
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
    let hover = ui.ctx().animate_bool_with_time(
        response.id,
        enabled && (response.hovered() || response.has_focus()),
        0.12,
    );
    let opacity = if enabled { 1.0 } else { 0.44 };
    paint_raised_glass(ui.painter(), rect, FIELD_RADIUS, hover, opacity);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        font,
        egui::Color32::from_gray(226).gamma_multiply(opacity),
    );
    enabled
        && (response.clicked()
            || response.has_focus()
                && ui.input(|i| i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Space)))
}

pub fn icon_action_at(
    ui: &egui::Ui,
    rect: egui::Rect,
    id: &'static str,
    label: &str,
    paint_icon: impl FnOnce(&egui::Ui, egui::Pos2, f32, egui::Color32, f32),
    revealed: bool,
) -> bool {
    let response = ui.interact(rect, ui.make_persistent_id(id), egui::Sense::click());
    icon_response(ui, rect, &response, label, paint_icon, revealed)
}

const SETTINGS_ROW: f32 = 24.0;
const SETTINGS_VALUE: f32 = 56.0;

pub fn settings_style(ui: &mut egui::Ui) {
    let style = ui.style_mut();
    style.spacing.item_spacing = egui::vec2(6.0, 3.0);
    style.spacing.interact_size.y = SETTINGS_ROW;
    style.spacing.indent = 0.0;
    style.spacing.scroll = scroll_style();
    style.visuals.extreme_bg_color = CANVAS;
    style.visuals.selection.bg_fill = ACCENT;
    for widget in [
        &mut style.visuals.widgets.inactive,
        &mut style.visuals.widgets.hovered,
        &mut style.visuals.widgets.active,
    ] {
        widget.bg_stroke = egui::Stroke::NONE;
        widget.bg_fill = egui::Color32::from_gray(38);
    }
    style.visuals.widgets.hovered.bg_fill = egui::Color32::from_gray(55);
    style.visuals.widgets.active.bg_fill = egui::Color32::from_gray(67);
}

pub fn setting_slider(
    ui: &mut egui::Ui,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    label: &str,
    suffix: &str,
) -> bool {
    setting_slider_impl(ui, value, range, None, label, suffix)
}

pub fn setting_slider_centered(
    ui: &mut egui::Ui,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    default: f32,
    label: &str,
    suffix: &str,
) -> bool {
    let center = (*range.start() < default && default < *range.end()).then_some(default);
    setting_slider_impl(ui, value, range, center, label, suffix)
}

fn slider_fraction(value: f32, range: &std::ops::RangeInclusive<f32>, center: Option<f32>) -> f32 {
    let (min, max) = (*range.start(), *range.end());
    let fraction = match center {
        Some(mid) if value <= mid => 0.5 * (value - min) / (mid - min),
        Some(mid) => 0.5 + 0.5 * (value - mid) / (max - mid),
        None => (value - min) / (max - min),
    };
    fraction.clamp(0.0, 1.0)
}

fn slider_value(fraction: f32, range: &std::ops::RangeInclusive<f32>, center: f32) -> f32 {
    let (min, max) = (*range.start(), *range.end());
    if fraction <= 0.5 {
        egui::lerp(min..=center, fraction * 2.0)
    } else {
        egui::lerp(center..=max, (fraction - 0.5) * 2.0)
    }
}

fn setting_slider_impl(
    ui: &mut egui::Ui,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    center: Option<f32>,
    label: &str,
    suffix: &str,
) -> bool {
    let width = ui.available_width();
    let font = egui::FontId::proportional(12.0);
    let ink = ui.visuals().text_color();
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font, ink);
    let label_width = (galley.size().x + 2.0)
        .min((width * 0.43).min(146.0))
        .min((width - SETTINGS_VALUE - 36.0).max(1.0));
    let rail_width = (width - label_width - SETTINGS_VALUE - 12.0).max(1.0);
    let decimals = if suffix == "°" {
        0
    } else if range.end() - range.start() < 0.2 {
        3
    } else {
        2
    };
    ui.horizontal(|ui| {
        let (label_rect, label_response) =
            ui.allocate_exact_size(egui::vec2(label_width, SETTINGS_ROW), egui::Sense::hover());
        ui.painter().with_clip_rect(label_rect).galley(
            label_rect.left_center() - egui::vec2(0.0, galley.size().y * 0.5),
            galley,
            ink,
        );
        let label_response = label_response.on_hover_text(label);
        let slider = ui
            .scope(|ui| {
                let style = ui.style_mut();
                style.spacing.slider_width = rail_width;
                style.spacing.interact_size.y = 16.0;
                style.spacing.slider_rail_height = 4.0;
                style.visuals.handle_shape = egui::style::HandleShape::Circle;
                style.visuals.selection.bg_fill = egui::Color32::TRANSPARENT;
                for widget in [
                    &mut style.visuals.widgets.inactive,
                    &mut style.visuals.widgets.hovered,
                    &mut style.visuals.widgets.active,
                ] {
                    widget.bg_fill = egui::Color32::TRANSPARENT;
                    widget.fg_stroke = egui::Stroke::NONE;
                    widget.expansion = 0.0;
                }
                if let Some(mid) = center {
                    let mut fraction = slider_fraction(*value, &range, center);
                    let response = ui.add(
                        egui::Slider::new(&mut fraction, 0.0..=1.0)
                            .show_value(false)
                            .smart_aim(false),
                    );
                    if response.changed() {
                        *value = slider_value(fraction, &range, mid);
                    }
                    response
                } else {
                    ui.add(egui::Slider::new(value, range.clone()).show_value(false))
                }
            })
            .inner;
        slider.widget_info(|| egui::WidgetInfo::slider(ui.is_enabled(), f64::from(*value), label));
        let rail = egui::Rect::from_center_size(
            slider.rect.center(),
            egui::vec2(slider.rect.width(), 4.0),
        );
        let fraction = slider_fraction(*value, &range, center);
        paint_flat_progress(ui.painter(), rail, fraction, 1.0);
        let inset = slider.rect.height() / 2.5;
        let x = egui::lerp(
            slider.rect.left() + inset..=slider.rect.right() - inset,
            fraction,
        );
        let center = egui::pos2(x, rail.center().y);
        ui.painter().circle_filled(
            center + egui::vec2(0.0, 1.0),
            6.0,
            egui::Color32::from_black_alpha(75),
        );
        ui.painter().circle_filled(
            center,
            6.0,
            egui::Color32::from_gray(if slider.hovered() || slider.dragged() {
                245
            } else {
                209
            }),
        );
        if slider.has_focus() {
            ui.painter().rect_stroke(
                slider.rect,
                FIELD_RADIUS,
                egui::Stroke::new(0.7, egui::Color32::from_white_alpha(60)),
                egui::StrokeKind::Inside,
            );
        }
        let numeric = ui
            .scope(|ui| {
                let theme = Theme::from_ui(ui);
                quiet_number_style(ui.style_mut(), theme);
                ui.add_sized(
                    [SETTINGS_VALUE, SETTINGS_ROW],
                    egui::DragValue::new(value)
                        .range(range)
                        .fixed_decimals(decimals)
                        .suffix(suffix),
                )
            })
            .inner;
        let numeric = numeric.labelled_by(label_response.id);
        slider.changed() || numeric.changed()
    })
    .inner
}

pub fn setting_group(ui: &mut egui::Ui, label: &str, body: impl FnOnce(&mut egui::Ui)) {
    ui.scope(|ui| {
        ui.spacing_mut().indent = 20.0;
        ui.collapsing(label, |ui| {
            ui.spacing_mut().indent = 0.0;
            body(ui);
        });
    });
}

pub fn setting_binary_toggle(ui: &mut egui::Ui, value: &mut bool, left: &str, right: &str) -> bool {
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(94.0, SETTINGS_ROW), egui::Sense::click());
    let old = *value;
    if response.clicked() {
        *value = response
            .interact_pointer_pos()
            .map_or(!old, |p| p.x >= rect.center().x);
    } else if response.has_focus() {
        ui.input(|i| {
            if i.key_pressed(egui::Key::ArrowLeft) {
                *value = false;
            }
            if i.key_pressed(egui::Key::ArrowRight) {
                *value = true;
            }
            if i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Space) {
                *value = !old;
            }
        });
    }
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::Role::CheckBox,
            ui.is_enabled(),
            *value,
            format!("{left} / {right}"),
        )
    });
    let painter = ui.painter();
    painter.rect_filled(rect, 12.0, egui::Color32::from_black_alpha(100));
    let t = ui.ctx().animate_bool_with_time(response.id, *value, 0.15);
    let half = rect.width() * 0.5;
    let capsule = egui::Rect::from_min_size(
        rect.min + egui::vec2(half * t, 0.0),
        egui::vec2(half, rect.height()),
    )
    .shrink(2.0);
    painter.rect_filled(capsule, 10.0, egui::Color32::from_white_alpha(36));
    for (index, label) in [left, right].into_iter().enumerate() {
        painter.text(
            egui::pos2(rect.left() + half * (index as f32 + 0.5), rect.center().y),
            egui::Align2::CENTER_CENTER,
            label,
            egui::FontId::proportional(12.0),
            egui::Color32::from_gray(230),
        );
    }
    if response.has_focus() {
        painter.rect_stroke(
            rect,
            12.0,
            egui::Stroke::new(0.7, egui::Color32::from_white_alpha(55)),
            egui::StrokeKind::Inside,
        );
    }
    old != *value
}

pub fn setting_group_with_action(
    ui: &mut egui::Ui,
    label: &str,
    action: impl FnOnce(&mut egui::Ui),
    body: impl FnOnce(&mut egui::Ui),
) {
    ui.scope(|ui| {
        ui.spacing_mut().indent = 20.0;
        let id = ui.make_persistent_id(("settings-detail", label));
        egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, false)
            .show_header(ui, |ui| {
                ui.label(label);
                action(ui);
            })
            .body(|ui| {
                ui.spacing_mut().indent = 0.0;
                body(ui);
            });
    });
}

pub fn setting_switch(ui: &mut egui::Ui, value: &mut bool, label: &str) {
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), SETTINGS_ROW),
        egui::Sense::click(),
    );
    if response.clicked()
        || (response.has_focus()
            && ui.input(|i| i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Space)))
    {
        *value = !*value;
    }
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::CheckBox, ui.is_enabled(), *value, label)
    });
    let painter = ui.painter();
    painter.text(
        rect.left_center(),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(12.0),
        egui::Color32::from_gray(220),
    );
    let track = egui::Rect::from_center_size(
        rect.right_center() - egui::vec2(16.0, 0.0),
        egui::vec2(32.0, 16.0),
    );
    let t = ui.ctx().animate_bool_with_time(response.id, *value, 0.12);
    painter.rect_filled(
        track,
        8.0,
        mix_ink(egui::Color32::from_black_alpha(110), ACCENT, t),
    );
    let x = egui::lerp(track.left() + 8.0..=track.right() - 8.0, t);
    painter.circle_filled(
        egui::pos2(x, track.center().y + 1.0),
        6.0,
        egui::Color32::from_black_alpha(60),
    );
    painter.circle_filled(
        egui::pos2(x, track.center().y),
        6.0,
        egui::Color32::from_gray(232),
    );
    if response.has_focus() || response.hovered() {
        painter.rect_stroke(
            track.expand(1.0),
            9.0,
            egui::Stroke::new(0.7, egui::Color32::from_white_alpha(55)),
            egui::StrokeKind::Inside,
        );
    }
}

pub fn setting_choice(ui: &mut egui::Ui, label: &str, selected: bool) -> bool {
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 28.0), egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), label));
    if selected {
        paint_glass_selection(ui.painter(), rect, Theme::dark(), 0.85);
    } else if response.hovered() || response.has_focus() {
        ui.painter()
            .rect_filled(rect, FIELD_RADIUS, egui::Color32::from_white_alpha(18));
    }
    ui.painter().text(
        rect.left_center() + egui::vec2(9.0, 0.0),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(12.0),
        egui::Color32::from_gray(230),
    );
    response.clicked()
        || (response.has_focus()
            && ui.input(|i| i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Space)))
}

pub fn setting_selector(
    ui: &mut egui::Ui,
    width: f32,
    label: &str,
    paint_icon: impl FnOnce(&egui::Ui, egui::Pos2, f32, egui::Color32, f32),
) -> bool {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 28.0), egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), label));
    let hover = ui.ctx().animate_bool_with_time(
        response.id,
        response.hovered() || response.has_focus(),
        0.12,
    );
    paint_raised_glass(ui.painter(), rect, FIELD_RADIUS, hover, 1.0);
    let text =
        ui.painter()
            .with_clip_rect(rect.shrink2(egui::vec2(10.0, 0.0)).intersect(
                egui::Rect::from_min_max(rect.min, rect.max - egui::vec2(24.0, 0.0)),
            ));
    text.text(
        rect.left_center() + egui::vec2(10.0, 0.0),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(12.0),
        egui::Color32::from_gray(232),
    );
    paint_icon(
        ui,
        rect.right_center() - egui::vec2(14.0, 0.0),
        15.0,
        egui::Color32::from_gray(210),
        1.6,
    );
    response.clicked()
        || (response.has_focus()
            && ui.input(|i| i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Space)))
}

pub fn floating_icon_action(
    ui: &egui::Ui,
    rect: egui::Rect,
    id: &str,
    label: &str,
    ink_size: f32,
    enabled: bool,
    paint_icon: impl Fn(&egui::Ui, egui::Pos2, f32, egui::Color32, f32),
) -> bool {
    let response = ui.interact(
        rect,
        ui.make_persistent_id(id),
        if enabled {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        },
    );
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Button, enabled && ui.is_enabled(), label)
    });
    let active = enabled && ui.is_enabled();
    let hover = active && (response.hovered() || response.has_focus());
    if response.hovered() && active {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let size = ink_size * crate::motion::hover_lift(ui, response.id.with("lift"), hover);
    let opacity = if active { 1.0 } else { 0.4 };
    for (offset, alpha, stroke) in [
        (egui::vec2(0.0, 1.5), 130, 3.4),
        (egui::vec2(0.0, 0.5), 155, 2.8),
    ] {
        paint_icon(
            ui,
            rect.center() + offset,
            size,
            egui::Color32::from_black_alpha(alpha).gamma_multiply(opacity),
            stroke,
        );
    }
    paint_icon(
        ui,
        rect.center(),
        size,
        egui::Color32::from_gray(if hover { 255 } else { 231 }).gamma_multiply(opacity),
        1.9,
    );
    active
        && (response.clicked()
            || response.has_focus()
                && ui.input(|i| i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Space)))
}

#[cfg(test)]
mod quiet_surface_tests {
    use super::*;

    #[test]
    fn centered_rail_preserves_default_and_both_real_endpoints() {
        let range = 0.1..=10.0;
        let mid = 2.0;
        assert_eq!(slider_fraction(mid, &range, Some(mid)), 0.5);
        assert_eq!(slider_fraction(0.1, &range, Some(mid)), 0.0);
        assert_eq!(slider_fraction(10.0, &range, Some(mid)), 1.0);
        for fraction in [0.0, 0.2, 0.5, 0.8, 1.0] {
            let value = slider_value(fraction, &range, mid);
            assert!((slider_fraction(value, &range, Some(mid)) - fraction).abs() < 1e-6);
        }
    }

    #[test]
    fn resting_icon_and_number_have_no_plate_in_either_theme() {
        for theme in [Theme::dark(), Theme::light()] {
            let idle = crate::theme::ControlState {
                enabled: true,
                selected: false,
                hovered: false,
                focused: false,
                pressed: false,
            };
            assert_eq!(quiet_icon_fill(idle, theme), None);
            assert_eq!(
                quiet_icon_fill(
                    crate::theme::ControlState {
                        hovered: true,
                        ..idle
                    },
                    theme
                ),
                Some(theme.hover)
            );
            assert_eq!(
                quiet_icon_fill(
                    crate::theme::ControlState {
                        focused: true,
                        ..idle
                    },
                    theme
                ),
                Some(theme.hover)
            );
            assert_eq!(
                quiet_icon_fill(
                    crate::theme::ControlState {
                        enabled: false,
                        hovered: true,
                        ..idle
                    },
                    theme
                ),
                None
            );
            let mut style = egui::Style::default();
            quiet_number_style(&mut style, theme);
            let widgets = style.visuals.widgets;
            assert_eq!(widgets.inactive.bg_fill, egui::Color32::TRANSPARENT);
            assert_eq!(widgets.inactive.weak_bg_fill, egui::Color32::TRANSPARENT);
            assert_eq!(widgets.hovered.weak_bg_fill, theme.hover);
            assert_eq!(widgets.active.weak_bg_fill, theme.selection);
        }
    }
}
