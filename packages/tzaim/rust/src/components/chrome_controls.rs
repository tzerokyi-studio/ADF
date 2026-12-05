use egui::{Rect, Response, Sense, Stroke, StrokeKind, Ui, WidgetInfo, pos2, vec2};
use egui_lucide::Lucide;

use crate::{
    Theme,
    theme::{ControlState, state_progress},
};

const HIT: f32 = 36.0;
const SWITCH_WIDTH: f32 = 64.0;
const THUMB: f32 = 28.0;
const INK: f32 = 18.0;

fn paint_icon(ui: &Ui, icon: Lucide, rect: Rect, ink: egui::Color32) {
    egui_extras::install_image_loaders(ui.ctx());
    icon.size(INK)
        .stroke_width(1.75)
        .color(ink)
        .image()
        .paint_at(ui, rect);
}

pub fn settings_button(ui: &mut Ui, accessible_name: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(HIT, HIT), Sense::click());
    let theme = Theme::from_ui(ui);
    let state = ControlState::from_response(ui, &response, false);
    if let Some(fill) = super::controls::quiet_icon_fill(state, theme) {
        ui.painter().rect_filled(rect, HIT * 0.5, fill);
    }
    if state.enabled && response.has_focus() {
        ui.painter().rect_stroke(
            rect,
            HIT * 0.5,
            Stroke::new(1.0, theme.focus),
            StrokeKind::Inside,
        );
    }
    response
        .widget_info(|| WidgetInfo::labeled(egui::Role::Button, state.enabled, accessible_name));
    paint_icon(
        ui,
        Lucide::Settings,
        Rect::from_center_size(rect.center(), vec2(INK, INK)),
        state.ink(theme),
    );
    response.on_hover_text(accessible_name)
}

fn thumb_rect(rect: Rect, phase: f32) -> Rect {
    let left = rect.left() + HIT * 0.5;
    let right = rect.right() - HIT * 0.5;
    let x = egui::lerp(left..=right, phase.clamp(0.0, 1.0));
    Rect::from_center_size(pos2(x, rect.center().y), vec2(THUMB, THUMB))
}

fn mode_icon(dark: bool) -> Lucide {
    if dark { Lucide::Moon } else { Lucide::Sun }
}

pub fn theme_toggle(ui: &mut Ui, dark: &mut bool, accessible_name: &str) -> Response {
    let (rect, mut response) = ui.allocate_exact_size(vec2(SWITCH_WIDTH, HIT), Sense::click());
    let enabled = ui.is_enabled() && response.enabled();
    if enabled && response.clicked() {
        *dark = !*dark;
        response.mark_changed();
    }
    let theme = if *dark { Theme::dark() } else { Theme::light() };
    let phase = state_progress(ui, response.id.with("theme-thumb"), *dark, false);
    let thumb = thumb_rect(rect, phase);
    let opacity = if enabled { 1.0 } else { 0.5 };
    ui.painter()
        .rect_filled(rect, HIT * 0.5, theme.rail.gamma_multiply(opacity));
    ui.painter()
        .rect_filled(thumb, THUMB * 0.5, theme.selection.gamma_multiply(opacity));
    if enabled && response.has_focus() {
        ui.painter().rect_stroke(
            rect,
            HIT * 0.5,
            Stroke::new(1.0, theme.focus),
            StrokeKind::Inside,
        );
    }
    let icon_rect = Rect::from_center_size(thumb.center(), vec2(INK, INK));
    paint_icon(
        ui,
        mode_icon(*dark),
        icon_rect,
        if enabled { theme.ink } else { theme.disabled },
    );
    response.widget_info(|| {
        WidgetInfo::selected(egui::Role::CheckBox, enabled, *dark, accessible_name)
    });
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_thumb_contains_one_current_mode_icon_at_all_phases() {
        let rect = Rect::from_min_size(pos2(10.0, 20.0), vec2(SWITCH_WIDTH, HIT));
        for phase in [0.0, 0.25, 0.5, 0.75, 1.0] {
            let thumb = thumb_rect(rect, phase);
            assert!(rect.contains_rect(thumb));
            assert_eq!(thumb.size(), vec2(THUMB, THUMB));
            assert!(thumb.contains_rect(Rect::from_center_size(thumb.center(), vec2(INK, INK))));
        }
        assert!(thumb_rect(rect, 0.0).center().x < rect.center().x);
        assert!(thumb_rect(rect, 1.0).center().x > rect.center().x);
        assert!(matches!(mode_icon(false), Lucide::Sun));
        assert!(matches!(mode_icon(true), Lucide::Moon));
    }

    #[test]
    fn fixed_hit_and_disabled_value_in_both_themes() {
        let ctx = egui::Context::default();
        for initial in [false, true] {
            let mut dark = initial;
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                let gear = settings_button(ui, "Settings");
                let toggle = ui
                    .add_enabled_ui(false, |ui| theme_toggle(ui, &mut dark, "Theme"))
                    .inner;
                assert_eq!(gear.rect.size(), vec2(HIT, HIT));
                assert_eq!(toggle.rect.size(), vec2(SWITCH_WIDTH, HIT));
                assert!(!toggle.enabled());
                assert!(!toggle.changed());
            });
            output.textures_delta.clear();
            assert_eq!(dark, initial);
        }
    }
}
