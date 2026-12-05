use egui::{
    Align2, Color32, FontId, Pos2, Rect, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, pos2,
    vec2,
};

pub const DENSE_ROW_HEIGHT: f32 = 28.0;
pub const DENSE_ROW_GAP: f32 = 2.0;
pub const DENSE_ICON_OFFSET: f32 = 20.0;
pub const DENSE_NAME_INSET: f32 = 40.0;

pub fn dense_list_name_rect(rect: Rect) -> Rect {
    Rect::from_min_max(
        pos2(rect.left() + DENSE_NAME_INSET, rect.top()),
        pos2(
            (rect.right() - 12.0).max(rect.left() + DENSE_NAME_INSET),
            rect.bottom(),
        ),
    )
}

fn selected_specular(painter: &egui::Painter, rect: Rect, alpha: f32) {
    let amount = (47.0 * alpha).clamp(0.0, 255.0) as u8;
    let top = Color32::from_white_alpha(amount);
    let side = Color32::from_white_alpha((f32::from(amount) * 0.58) as u8);
    painter.line_segment(
        [
            pos2(rect.left() + 9.0, rect.top() + 0.85),
            pos2(
                rect.left() + (rect.width() * 0.57).min(96.0),
                rect.top() + 0.85,
            ),
        ],
        Stroke::new(0.8, top),
    );
    painter.line_segment(
        [
            pos2(rect.left() + 0.85, rect.top() + 9.0),
            pos2(rect.left() + 0.85, rect.top() + rect.height() * 0.33),
        ],
        Stroke::new(0.7, side),
    );
}

pub fn paint_dense_list_row(
    ui: &Ui,
    rect: Rect,
    name: &str,
    selected: bool,
    hovered: bool,
    alpha: f32,
    paint_icon: impl FnOnce(&Ui, Pos2, f32, Color32),
) {
    if !rect.is_positive() || alpha <= 0.0 {
        return;
    }
    let alpha = alpha.clamp(0.0, 1.0);
    let painter = ui.painter();
    if selected {
        painter.rect_filled(
            rect,
            7.0,
            Color32::from_rgb(45, 51, 59).gamma_multiply(alpha),
        );
        painter.rect_stroke(
            rect,
            7.0,
            Stroke::new(0.75, Color32::from_white_alpha((49.0 * alpha) as u8)),
            StrokeKind::Inside,
        );
        selected_specular(painter, rect, alpha);
    } else if hovered {
        painter.rect_filled(rect, 6.0, Color32::from_white_alpha((13.0 * alpha) as u8));
    }
    paint_icon(
        ui,
        pos2(rect.left() + DENSE_ICON_OFFSET, rect.center().y),
        15.0,
        Color32::from_gray(if selected {
            236
        } else if hovered {
            209
        } else {
            164
        })
        .gamma_multiply(alpha),
    );
    let text_rect = dense_list_name_rect(rect);
    ui.painter().with_clip_rect(text_rect).text(
        text_rect.left_center(),
        Align2::LEFT_CENTER,
        name,
        FontId::proportional(12.0),
        Color32::from_gray(if selected {
            246
        } else if hovered {
            229
        } else {
            200
        })
        .gamma_multiply(alpha),
    );
}

pub fn dense_list_row(
    ui: &mut Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    name: &str,
    selected: bool,
    paint_icon: impl FnOnce(&Ui, Pos2, f32, Color32),
) -> bool {
    ui.push_id(id, |ui| {
        let (rect, response) = ui.allocate_exact_size(
            vec2(ui.available_width().max(1.0), DENSE_ROW_HEIGHT),
            Sense::click(),
        );
        response.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), name));
        paint_dense_list_row(
            ui,
            rect,
            name,
            selected,
            response.hovered() || response.has_focus(),
            if ui.is_enabled() { 1.0 } else { 0.42 },
            paint_icon,
        );
        ui.is_enabled()
            && (response.clicked()
                || (response.has_focus()
                    && ui.input(|i| {
                        i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Space)
                    })))
    })
    .inner
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_reserves_icon_slot_and_right_text_margin() {
        let row = Rect::from_min_size(Pos2::ZERO, vec2(250.0, 28.0));
        let text = dense_list_name_rect(row);
        assert_eq!(text.left(), 40.0);
        assert_eq!(text.right(), 238.0);
        assert_eq!(text.height(), 28.0);
        assert_eq!(DENSE_ROW_HEIGHT, 28.0);
        assert_eq!(DENSE_ROW_GAP, 2.0);
    }

    #[test]
    fn narrow_rows_keep_nonnegative_text_clip() {
        let row = Rect::from_min_size(Pos2::ZERO, vec2(28.0, 28.0));
        assert!(dense_list_name_rect(row).width() >= 0.0);
    }

    #[test]
    fn headless_list_row_paints_and_icon_callback_runs_once() {
        let ctx = egui::Context::default();
        let mut painted_icons = 0;
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            dense_list_row(ui, "first", "One", true, |ui, center, radius, ink| {
                painted_icons += 1;
                ui.painter()
                    .circle_stroke(center, radius * 0.3, Stroke::new(1.0, ink));
            });
            dense_list_row(ui, "second", "Two", false, |_, _, _, _| {});
        });
        assert_eq!(painted_icons, 1);
        assert!(!output.shapes.is_empty());
        output.textures_delta.clear();
    }
}
