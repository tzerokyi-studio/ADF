use crate::{
    Theme,
    tokens::{space, text},
};
use egui::{Align2, Color32, FontId, Pos2, Response, Sense, Stroke, StrokeKind, Ui, vec2};

pub const HEIGHT: f32 = space::XXL * 6.0;
pub const ICON: f32 = space::XXL + space::MD;

fn target_ink(theme: Theme, enabled: bool, active: bool) -> Color32 {
    if !enabled {
        theme.disabled
    } else if active {
        theme.ink
    } else {
        theme.muted
    }
}

pub fn file_target(
    ui: &mut Ui,
    label: &str,
    name: Option<&str>,
    paint_icon: impl FnOnce(&Ui, Pos2, f32, Color32),
) -> Response {
    let theme = Theme::from_ui(ui);
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), HEIGHT), Sense::click());
    let enabled = ui.is_enabled();
    let over = enabled
        && ui.input(|i| {
            !i.raw.hovered_files.is_empty()
                && i.pointer.hover_pos().is_some_and(|p| rect.contains(p))
        });
    let active = enabled && (response.hovered() || response.has_focus() || over);
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        space::MD,
        if active { theme.selection } else { theme.rail },
    );
    if enabled && (over || response.has_focus()) {
        painter.rect_stroke(
            rect,
            space::MD,
            Stroke::new(1.0, theme.focus),
            StrokeKind::Inside,
        );
    }
    let ink = target_ink(theme, enabled, active);
    let center = rect.center();
    let icon_center = center - vec2(0.0, space::LG);
    paint_icon(ui, icon_center, ICON, ink);
    let clip = rect.shrink(space::MD).intersect(ui.clip_rect());
    let painter = painter.with_clip_rect(clip);
    painter.text(
        center + vec2(0.0, space::LG),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(text::BODY),
        ink,
    );
    if let Some(name) = name {
        painter.text(
            center + vec2(0.0, space::LG + space::XL),
            Align2::CENTER_CENTER,
            name,
            FontId::proportional(text::CAPTION),
            ink,
        );
    }
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
    response
}

pub fn compact_slot(
    ui: &mut Ui,
    label: &str,
    name: Option<&str>,
    paint_icon: impl FnOnce(&Ui, Pos2, f32, Color32),
) -> Response {
    let theme = Theme::from_ui(ui);
    let hit = crate::tokens::geometry::ICON_HIT;
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), hit * 2.0), Sense::click());
    let enabled = ui.is_enabled() && response.enabled();
    let active = enabled && (response.hovered() || response.has_focus());
    let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    painter.rect_filled(
        rect,
        space::SM,
        if active { theme.selection } else { theme.rail },
    );
    if enabled && response.has_focus() {
        painter.rect_stroke(
            rect,
            space::SM,
            Stroke::new(1.0, theme.focus),
            StrokeKind::Inside,
        );
    }
    let ink = target_ink(theme, enabled, active);
    let center = rect.center();
    let icon_center = if name.is_some() {
        center - vec2(0.0, space::SM)
    } else {
        center
    };
    paint_icon(ui, icon_center, space::XL, ink);
    if let Some(name) = name {
        painter.text(
            center + vec2(0.0, space::LG),
            Align2::CENTER_CENTER,
            name,
            FontId::proportional(text::CAPTION),
            ink,
        );
    }
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
    response.on_hover_text(label)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_slot_preserves_bounds_and_name_is_optional() {
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let width = ui.available_width();
            for name in [None, Some("clip.mp4")] {
                let result = compact_slot(ui, "Source", name, |_, _, _, _| {});
                assert_eq!(result.rect.width(), width);
                assert_eq!(
                    result.rect.height(),
                    crate::tokens::geometry::ICON_HIT * 2.0
                );
            }
        });
        output.textures_delta.clear();
    }

    #[test]
    fn drop_zone_ink_is_quiet_until_interaction() {
        for theme in [Theme::light(), Theme::dark()] {
            assert_eq!(target_ink(theme, true, false), theme.muted);
            assert_eq!(target_ink(theme, true, true), theme.ink);
            assert_eq!(target_ink(theme, false, true), theme.disabled);
        }
    }

    #[test]
    fn drop_zone_keeps_full_clickable_geometry() {
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let width = ui.available_width();
            let response = file_target(ui, "File", Some("example.conf"), |_, _, _, _| {});
            assert_eq!(response.rect.height(), HEIGHT);
            assert_eq!(response.rect.width(), width);
            assert!(response.rect.height() >= space::XXL * 5.0);
        });
        output.textures_delta.clear();
    }
}
