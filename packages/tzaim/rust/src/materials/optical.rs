use crate::{theme::mix_ink, tokens::FIELD_RADIUS};
use egui;

fn rounded_material(
    rect: egui::Rect,
    radius: f32,
    shade: impl Fn(f32, f32) -> egui::Color32,
) -> egui::Shape {
    let radius = radius.min(rect.width() * 0.5).min(rect.height() * 0.5);
    let mut mesh = egui::Mesh::default();
    const ROWS: u32 = 32;
    const COLS: u32 = 6;
    for row in 0..=ROWS {
        let fy = row as f32 / ROWS as f32;
        let y = egui::lerp(rect.top()..=rect.bottom(), fy);
        let distance = (y - rect.top()).min(rect.bottom() - y);
        let inset = if distance < radius {
            radius
                - (radius * radius - (radius - distance).powi(2))
                    .max(0.0)
                    .sqrt()
        } else {
            0.0
        };
        for col in 0..=COLS {
            let fx = col as f32 / COLS as f32;
            let x = egui::lerp(rect.left() + inset..=rect.right() - inset, fx);
            mesh.vertices.push(egui::epaint::Vertex::untextured(
                egui::pos2(x, y),
                shade(fx, fy),
            ));
        }
    }
    for row in 0..ROWS {
        for col in 0..COLS {
            let n = row * (COLS + 1) + col;
            mesh.indices.extend_from_slice(&[
                n,
                n + COLS + 1,
                n + 1,
                n + 1,
                n + COLS + 1,
                n + COLS + 2,
            ]);
        }
    }
    egui::Shape::mesh(mesh)
}

pub(crate) fn inset_glass(rect: egui::Rect, focus: f32) -> egui::Shape {
    let radius = FIELD_RADIUS;
    let base = egui::Color32::from_rgb(12, 15, 19);
    let shade = rounded_material(rect, radius, |x, y| {
        let depth = (1.0 - y).powi(12) * 0.45;
        let sheen = (0.012 + 0.027 * (1.0 - x) * y + 0.014 * y * y) + focus * 0.012;
        mix_ink(
            mix_ink(base, egui::Color32::BLACK, depth),
            egui::Color32::from_rgb(210, 225, 235),
            sheen,
        )
    });
    let rim = egui::Color32::from_white_alpha((34.0 + focus * 22.0) as u8);
    egui::Shape::Vec(vec![
        egui::Shape::rect_filled(rect, radius, base),
        shade,
        egui::Shape::rect_stroke(
            rect,
            radius,
            egui::Stroke::new(0.8, rim),
            egui::StrokeKind::Inside,
        ),
        egui::Shape::line_segment(
            [
                egui::pos2(rect.left() + radius, rect.bottom() - 1.0),
                egui::pos2(rect.right() - radius, rect.bottom() - 1.0),
            ],
            egui::Stroke::new(0.7, egui::Color32::from_white_alpha(42)),
        ),
    ])
}

pub(crate) fn paint_raised_glass(
    painter: &egui::Painter,
    rect: egui::Rect,
    radius: f32,
    hover: f32,
    opacity: f32,
) {
    painter.add(rounded_material(rect, radius, |_, y| {
        mix_ink(
            egui::Color32::from_rgb(51, 58, 64),
            egui::Color32::from_rgb(26, 31, 36),
            y,
        )
        .gamma_multiply(opacity * (0.85 + hover * 0.15))
    }));
    painter.rect_stroke(
        rect,
        radius,
        egui::Stroke::new(
            0.7,
            egui::Color32::from_white_alpha((38.0 + hover * 52.0) as u8).gamma_multiply(opacity),
        ),
        egui::StrokeKind::Inside,
    );
}

pub fn paint_flat_progress(painter: &egui::Painter, rect: egui::Rect, fraction: f32, opacity: f32) {
    if !rect.is_positive() || !fraction.is_finite() || opacity <= 0.0 {
        return;
    }
    crate::components::progress::paint(
        painter,
        rect,
        fraction,
        egui::Color32::from_black_alpha(112).gamma_multiply(opacity),
        egui::Color32::from_white_alpha(166).gamma_multiply(opacity),
    );
}

pub fn paint_classic_glass_selection(painter: &egui::Painter, rect: egui::Rect, opacity: f32) {
    if !rect.is_positive() || opacity <= 0.0 {
        return;
    }
    paint_classic_selection_radius(
        painter,
        rect,
        opacity,
        (rect.height() * 0.5).min(13.0),
        true,
    );
}

pub(super) fn paint_classic_selection_radius(
    painter: &egui::Painter,
    rect: egui::Rect,
    opacity: f32,
    radius: f32,
    shadow: bool,
) {
    let alpha = opacity.clamp(0.0, 1.0);
    let radius = radius.min(rect.width() * 0.5).min(rect.height() * 0.5);
    if shadow {
        painter.rect_filled(
            rect.translate(egui::vec2(0.0, 1.5)),
            radius,
            egui::Color32::from_black_alpha((83.0 * alpha) as u8),
        );
    }
    painter.rect_filled(
        rect,
        radius,
        egui::Color32::from_rgb(45, 52, 62).gamma_multiply(alpha),
    );
    let mut mesh = egui::Mesh::default();
    for row in 0..=16u32 {
        let fy = row as f32 / 16.0;
        let y = egui::lerp(rect.top()..=rect.bottom(), fy);
        let distance = (y - rect.top()).min(rect.bottom() - y);
        let inset = if distance < radius {
            radius
                - (radius * radius - (radius - distance).powi(2))
                    .max(0.0)
                    .sqrt()
        } else {
            0.0
        };
        let left = rect.left() + inset;
        let right = rect.right() - inset;
        for col in 0..=3u32 {
            let fx = col as f32 / 3.0;
            let brightness = ((1.0 - fy).powi(2) * (1.0 - fx * 0.7)).max(0.0);
            let strength = (5.0 + 26.0 * brightness) * alpha;
            mesh.vertices.push(egui::epaint::Vertex::untextured(
                egui::pos2(egui::lerp(left..=right, fx), y),
                egui::Color32::from_rgba_unmultiplied(239, 246, 255, strength as u8),
            ));
        }
    }
    for row in 0..16u32 {
        for col in 0..3u32 {
            let n = row * 4 + col;
            mesh.indices
                .extend_from_slice(&[n, n + 4, n + 1, n + 1, n + 4, n + 5]);
        }
    }
    painter.add(egui::Shape::mesh(mesh));
    painter.rect_stroke(
        rect,
        radius,
        egui::Stroke::new(0.8, egui::Color32::from_white_alpha((56.0 * alpha) as u8)),
        egui::StrokeKind::Inside,
    );
    if rect.width() > radius * 2.0 {
        painter.line_segment(
            [
                egui::pos2(rect.left() + radius, rect.top() + 0.8),
                egui::pos2(rect.right() - radius, rect.top() + 0.8),
            ],
            egui::Stroke::new(0.65, egui::Color32::from_white_alpha((88.0 * alpha) as u8)),
        );
    }
}

pub fn paint_glass_search(painter: &egui::Painter, rect: egui::Rect, focus: f32, alpha: f32) {
    if !rect.is_positive() {
        return;
    }
    let ppp = painter.ctx().pixels_per_point();
    let snap = |p: egui::Pos2| egui::pos2((p.x * ppp).round() / ppp, (p.y * ppp).round() / ppp);
    let rect = egui::Rect::from_min_max(snap(rect.min), snap(rect.max));
    let radius = rect.height() * 0.5;
    let fill = mix_ink(
        egui::Color32::from_rgba_unmultiplied(12, 16, 21, 234),
        egui::Color32::from_rgb(42, 50, 61),
        0.20 + focus * 0.18,
    );
    painter.rect_filled(rect, radius, fill.gamma_multiply(alpha));
    painter.rect_stroke(
        rect,
        radius,
        egui::Stroke::new(
            1.0 / ppp,
            egui::Color32::from_white_alpha(((30.0 + 28.0 * focus) * alpha) as u8),
        ),
        egui::StrokeKind::Inside,
    );
}

pub fn paint_glass_popup(painter: &egui::Painter, rect: egui::Rect) {
    for i in 1..=5 {
        painter.rect_filled(
            rect.expand(i as f32 * 1.5).translate(egui::vec2(0.0, 4.0)),
            12.0,
            egui::Color32::from_black_alpha(12),
        );
    }
    painter.add(rounded_material(rect, 10.0, |x, y| {
        mix_ink(
            egui::Color32::from_rgb(21, 25, 30),
            egui::Color32::from_rgb(65, 73, 84),
            (1.0 - y) * (0.65 - x * 0.20),
        )
    }));
    painter.rect_stroke(
        rect,
        10.0,
        egui::Stroke::new(0.8, egui::Color32::from_white_alpha(45)),
        egui::StrokeKind::Inside,
    );
}

fn listening_glass_tint(x: f32, y: f32) -> egui::Color32 {
    let horizontal = (2.0 * x - 1.0).abs();
    let vertical = (2.0 * y - 1.0).abs();
    let edge = (0.48 * horizontal.powi(2) + 0.52 * vertical.powi(2)).clamp(0.0, 1.0);
    let sheen = (1.0 - y).powi(2) * (1.0 - 0.65 * x);
    let alpha = (137.0 + 46.0 * edge).round() as u8;
    let tone = (10.0 + 13.0 * sheen).round() as u8;
    egui::Color32::from_rgba_unmultiplied(tone, tone + 2, tone + 5, alpha)
}

fn listening_glass_texture(ctx: &egui::Context) -> egui::TextureHandle {
    let id = egui::Id::unique("tzaim-listening-glass-tint");
    if let Some(texture) = ctx.data(|data| data.get_temp::<egui::TextureHandle>(id)) {
        return texture;
    }
    const SIZE: usize = 64;
    let pixels = (0..SIZE)
        .flat_map(|y| {
            (0..SIZE).map(move |x| {
                listening_glass_tint(x as f32 / (SIZE - 1) as f32, y as f32 / (SIZE - 1) as f32)
            })
        })
        .collect();
    let texture = ctx.load_texture(
        "listening-glass-tint",
        egui::ColorImage::new([SIZE, SIZE], pixels),
        egui::TextureOptions::LINEAR,
    );
    ctx.data_mut(|data| data.insert_temp(id, texture.clone()));
    texture
}

pub fn paint_listening_glass(painter: &egui::Painter, rect: egui::Rect, radius: f32) {
    if !rect.is_positive() {
        return;
    }
    let radius = egui::CornerRadius::from(radius.min(rect.height().min(rect.width()) * 0.5));
    painter.add(
        egui::epaint::Shadow {
            offset: [0, 3],
            blur: 12,
            spread: 0,
            color: egui::Color32::from_black_alpha(36),
        }
        .as_shape(rect, radius),
    );
    let texture = listening_glass_texture(painter.ctx());
    let uv = egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0));
    painter.add(
        egui::epaint::RectShape::filled(rect, radius, egui::Color32::WHITE)
            .with_texture(texture.id(), uv)
            .with_round_to_pixels(false),
    );
    painter.add(
        egui::epaint::RectShape::stroke(
            rect,
            radius,
            egui::Stroke::new(0.8, egui::Color32::from_white_alpha(45)),
            egui::StrokeKind::Inside,
        )
        .with_round_to_pixels(false),
    );
}

pub fn paint_listening_hover(painter: &egui::Painter, rect: egui::Rect, alpha: f32) {
    if !rect.is_positive() || alpha <= 0.0 {
        return;
    }
    painter.add(
        egui::epaint::RectShape::filled(
            rect,
            5.0,
            egui::Color32::from_white_alpha((18.0 * alpha.clamp(0.0, 1.0)) as u8),
        )
        .with_round_to_pixels(false),
    );
}

#[cfg(test)]
mod listening_material_tests {
    use super::*;

    #[test]
    fn glass_body_transmits_more_at_center_without_opaque_bands() {
        let center = listening_glass_tint(0.5, 0.5).a();
        assert!(center > 100 && center < 160);
        for (x, y) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
            let corner = listening_glass_tint(x, y).a();
            assert!(corner > center && corner < 200);
        }
        assert!(listening_glass_tint(0.5, 0.1).a() > center);
    }

    #[test]
    fn listening_glass_texture_is_shared_and_resolution_independent() {
        let ctx = egui::Context::default();
        let first = listening_glass_texture(&ctx);
        let second = listening_glass_texture(&ctx);
        assert_eq!(first.id(), second.id());
        assert_eq!(first.size(), [64, 64]);
    }
}
