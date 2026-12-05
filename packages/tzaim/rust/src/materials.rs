pub(crate) mod optical;
pub mod paper;
pub mod skeuomorphic;
pub use optical::{
    paint_classic_glass_selection, paint_flat_progress, paint_glass_popup, paint_glass_search,
    paint_listening_glass, paint_listening_hover,
};

use crate::{
    Theme,
    motion::{Bounds, RailMotion},
    tokens,
};
use egui::{Color32, Id, Mesh, Painter, Rect, Shape, Stroke, StrokeKind, Ui, pos2, vec2};

pub fn capsule_radius(rect: Rect) -> f32 {
    rect.width().min(rect.height()).max(0.0) * 0.5
}

pub fn rail_bounds(first: Rect, last: Rect) -> Rect {
    rail_face(first)
        .union(rail_face(last))
        .expand(tokens::RAIL_INSET_X)
}

fn rail_face(rect: Rect) -> Rect {
    Rect::from_center_size(
        rect.center(),
        vec2(rect.width().max(rect.height()), rect.height()),
    )
}

fn rounded_highlight(rect: Rect, radius: f32, color: Color32) -> Mesh {
    let mut mesh = Mesh::default();
    const BANDS: u32 = 16;
    for row in 0..=BANDS {
        let t = row as f32 / BANDS as f32;
        let y = rect.top() + rect.height() * t;
        let edge_distance = (y - rect.top()).min(rect.bottom() - y);
        let dy = (radius - edge_distance).max(0.0);
        let inset = radius - (radius * radius - dy * dy).max(0.0).sqrt();
        for fraction in [0.0, 1.0] {
            let x = rect.left() + inset + (rect.width() - 2.0 * inset) * fraction;
            let light = (0.06 + 0.30 * (1.0 - t).powi(2)) * (1.0 - 0.55 * fraction);
            mesh.vertices.push(egui::epaint::Vertex::untextured(
                pos2(x, y),
                color.gamma_multiply(light),
            ));
        }
        if row != 0 {
            let i = (row - 1) * 2;
            mesh.indices.extend([i, i + 2, i + 1, i + 1, i + 2, i + 3]);
        }
    }
    mesh
}

pub fn paint_glass_selection(painter: &Painter, rect: Rect, theme: Theme, opacity: f32) {
    if !rect.is_positive() || !opacity.is_finite() || opacity <= 0.0 {
        return;
    }
    paint_glass_selection_radius(
        painter,
        rect,
        theme,
        opacity,
        tokens::SELECTION_RADIUS,
        true,
    );
}

fn paint_glass_selection_radius(
    painter: &Painter,
    rect: Rect,
    theme: Theme,
    opacity: f32,
    radius: f32,
    shadow: bool,
) {
    let alpha = opacity.clamp(0.0, 1.0);
    let radius = radius.min(rect.height() / 2.0).min(rect.width() / 2.0);
    if shadow {
        painter.rect_filled(
            rect.translate(vec2(0.0, 1.5)),
            radius,
            theme.shadow.gamma_multiply(alpha),
        );
    }
    painter.rect_filled(rect, radius, theme.selection.gamma_multiply(alpha));
    painter.add(Shape::mesh(rounded_highlight(
        rect,
        radius,
        theme.highlight.gamma_multiply(alpha),
    )));
    painter.rect_stroke(
        rect,
        radius,
        Stroke::new(0.8, theme.selection_rim.gamma_multiply(alpha)),
        StrokeKind::Inside,
    );
    if rect.width() > 2.0 * radius {
        painter.line_segment(
            [
                pos2(rect.left() + radius, rect.top() + 0.8),
                pos2(rect.right() - radius, rect.top() + 0.8),
            ],
            Stroke::new(0.65, theme.highlight.gamma_multiply(alpha)),
        );
    }
}

pub fn paint_segment_rail(
    ui: &Ui,
    id: Id,
    rail: Rect,
    selection: Option<(Id, Rect)>,
    theme: Theme,
    opacity: f32,
    reduced_motion: bool,
) {
    paint_rail(
        ui,
        id,
        rail,
        selection,
        opacity,
        reduced_motion,
        Some(theme),
    );
}

pub fn paint_classic_segment_rail(
    ui: &Ui,
    id: Id,
    rail: Rect,
    selection: Option<(Id, Rect)>,
    opacity: f32,
    reduced_motion: bool,
) {
    paint_rail(ui, id, rail, selection, opacity, reduced_motion, None);
}

fn paint_rail(
    ui: &Ui,
    id: Id,
    rail: Rect,
    selection: Option<(Id, Rect)>,
    opacity: f32,
    reduced_motion: bool,
    theme: Option<Theme>,
) {
    if !rail.is_positive() || !opacity.is_finite() || opacity <= 0.0 {
        return;
    }
    let alpha = opacity.clamp(0.0, 1.0);
    let radius = capsule_radius(rail);
    let fill = theme.map_or_else(
        || Color32::from_black_alpha((116.0 * alpha) as u8),
        |t| t.rail.gamma_multiply(alpha),
    );
    let rim = theme.map_or_else(
        || Color32::from_white_alpha((17.0 * alpha) as u8),
        |t| t.rail_rim.gamma_multiply(alpha),
    );
    ui.painter().rect_filled(rail, radius, fill);
    ui.painter()
        .rect_stroke(rail, radius, Stroke::new(0.55, rim), StrokeKind::Inside);
    let Some((key, target)) = selection.filter(|(_, rect)| rect.is_positive()) else {
        ui.ctx().data_mut(|data| data.remove::<RailMotion>(id));
        return;
    };
    let target = rail_face(target);
    let now = ui.input(|input| input.time);
    let goal = Bounds {
        x: target.left() - rail.left(),
        width: target.width(),
    };
    let mut motion = ui
        .ctx()
        .data(|data| data.get_temp::<RailMotion>(id))
        .unwrap_or_else(|| RailMotion::new(key, goal, now));
    motion.update(
        key,
        goal,
        now,
        !reduced_motion && ui.style().animation_time > 0.0,
    );
    let bounds = motion.sample(now);
    if motion.active(now) {
        ui.ctx().request_repaint();
    }
    ui.ctx().data_mut(|data| data.insert_temp(id, motion));
    let capsule = Rect::from_min_size(
        pos2(rail.left() + bounds.x, target.top()),
        vec2(bounds.width, target.height()),
    );
    let painter = ui.painter().with_clip_rect(rail);
    if let Some(theme) = theme {
        paint_glass_selection_radius(
            &painter,
            capsule,
            theme,
            alpha,
            capsule_radius(capsule),
            false,
        );
    } else {
        optical::paint_classic_selection_radius(
            &painter,
            capsule,
            alpha,
            capsule_radius(capsule),
            false,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_capsules_match_at_both_ends_and_fractional_dpi() {
        for width in [26.0, 40.0, 76.0] {
            let first = Rect::from_min_size(pos2(10.0, 20.0), vec2(width, 28.0));
            let last = first.translate(vec2(120.0, 0.0));
            let rail = rail_bounds(first, last);
            for face in [first, last] {
                let face = rail_face(face);
                let r = capsule_radius(face);
                let left_inset = face.left() - rail.left();
                if face.center().x == first.center().x {
                    assert_eq!(left_inset, 2.0);
                    assert_eq!(capsule_radius(rail) - r, 2.0);
                    assert_eq!(face.left() + r, rail.left() + capsule_radius(rail));
                }
                for scale in [1.0, 1.25, 1.5, 2.0] {
                    assert!(r * scale <= face.width() * scale * 0.5);
                }
            }
        }
    }
    #[test]
    fn optical_mesh_stays_inside_a_small_capsule() {
        let rect = Rect::from_min_size(pos2(20.0, 40.0), vec2(8.0, 28.0));
        let mesh = rounded_highlight(rect, 4.0, Color32::WHITE);
        assert!(mesh.vertices.iter().all(|vertex| rect.contains(vertex.pos)));
        assert!(
            mesh.indices
                .iter()
                .all(|index| (*index as usize) < mesh.vertices.len())
        );
    }
}
