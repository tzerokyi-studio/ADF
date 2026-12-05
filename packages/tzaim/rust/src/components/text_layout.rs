use egui::{Color32, FontId, Galley, Ui};
use std::sync::Arc;

pub(crate) fn ellipsize(
    ui: &Ui,
    text: &str,
    font: FontId,
    color: Color32,
    allowed: f32,
) -> Arc<Galley> {
    let full = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font.clone(), color);
    if full.size().x <= allowed {
        return full;
    }
    let ending = "…";
    let ellipsis = ui
        .painter()
        .layout_no_wrap(ending.to_owned(), font.clone(), color);
    if allowed < ellipsis.size().x {
        return ui.painter().layout_no_wrap(String::new(), font, color);
    }
    let mut boundaries = text.char_indices().map(|(idx, _)| idx).collect::<Vec<_>>();
    boundaries.push(text.len());
    let mut left = 0;
    let mut right = boundaries.len();
    while left + 1 < right {
        let middle = (left + right) / 2;
        let candidate = format!("{}{}", &text[..boundaries[middle]], ending);
        let width = ui
            .painter()
            .layout_no_wrap(candidate, font.clone(), color)
            .size()
            .x;
        if width <= allowed {
            left = middle;
        } else {
            right = middle;
        }
    }
    ui.painter().layout_no_wrap(
        format!("{}{}", &text[..boundaries[left]], ending),
        font,
        color,
    )
}

pub(crate) fn caption_y(galley: &egui::Galley, center_y: f32) -> f32 {
    let korean = galley
        .job
        .text
        .chars()
        .any(|c| matches!(c as u32, 0x1100..=0x11ff | 0x3130..=0x318f | 0xac00..=0xd7af));
    let bounds = galley.mesh_bounds;
    if korean && bounds.is_finite() && bounds.height() > 0.0 {
        center_y - bounds.center().y
    } else {
        center_y - galley.size().y * 0.5
    }
}
