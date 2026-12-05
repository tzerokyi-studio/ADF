use egui;

const ROWS: usize = 40;
const TOP_ALPHA: f32 = 0.82;

fn opacity(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let smooth = t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    TOP_ALPHA * (1.0 - smooth)
}

fn gradient(bar: egui::Rect, tint: egui::Color32, strength: f32, from_bottom: bool) -> egui::Mesh {
    let mut mesh = egui::Mesh::default();
    for i in 0..=ROWS {
        let progress = i as f32 / ROWS as f32;
        let y = bar.top() + bar.height() * progress;
        let fade = if from_bottom {
            opacity(1.0 - progress)
        } else {
            opacity(progress)
        };
        let tint = tint.gamma_multiply(fade * strength.clamp(0.0, 1.0));
        for x in [bar.left(), bar.right()] {
            mesh.vertices
                .push(egui::epaint::Vertex::untextured(egui::pos2(x, y), tint));
        }
    }
    for i in 0..ROWS as u32 {
        let top = 2 * i;
        mesh.indices
            .extend_from_slice(&[top, top + 1, top + 2, top + 1, top + 3, top + 2]);
    }
    mesh
}

pub fn paint_top(painter: &egui::Painter, bar: egui::Rect, tint: egui::Color32, strength: f32) {
    if !bar.is_positive() {
        return;
    }
    painter
        .with_clip_rect(bar)
        .add(egui::Shape::mesh(gradient(bar, tint, strength, false)));
}

pub fn paint_bottom(painter: &egui::Painter, bar: egui::Rect, tint: egui::Color32, strength: f32) {
    if !bar.is_positive() {
        return;
    }
    painter
        .with_clip_rect(bar)
        .add(egui::Shape::mesh(gradient(bar, tint, strength, true)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alpha_is_monotonic_and_ends_transparent() {
        let samples = [0.0, 0.25, 0.5, 0.75, 1.0].map(opacity);
        assert!(samples.windows(2).all(|w| w[0] > w[1]));
        assert!((samples[0] - TOP_ALPHA).abs() < 1e-6);
        assert_eq!(samples[4], 0.0);
    }

    #[test]
    fn bottom_veil_uses_full_width_without_any_panel_edges() {
        let bar = egui::Rect::from_min_size(egui::pos2(8.0, 430.0), egui::vec2(960.0, 112.0));
        let mesh = gradient(bar, egui::Color32::from_rgb(23, 24, 27), 0.8, true);
        assert_eq!(mesh.vertices.len(), 2 * (ROWS + 1));
        assert_eq!(mesh.indices.len(), 6 * ROWS);
        assert_eq!(mesh.vertices[0].pos, bar.left_top());
        assert_eq!(mesh.vertices[1].pos, bar.right_top());
        assert_eq!(mesh.vertices[2 * ROWS].pos, bar.left_bottom());
        assert_eq!(mesh.vertices[2 * ROWS + 1].pos, bar.right_bottom());
        assert_eq!(mesh.vertices[0].color.a(), 0);
        assert_eq!(mesh.vertices[1].color.a(), 0);
        let opacities: Vec<_> = (0..=ROWS)
            .map(|row| mesh.vertices[2 * row].color.a())
            .collect();
        assert!(opacities.windows(2).all(|window| window[0] <= window[1]));
        assert!(opacities[ROWS] > opacities[ROWS / 2]);
        let top = gradient(bar, egui::Color32::from_rgb(23, 24, 27), 0.8, false);
        assert_eq!(opacities[ROWS], top.vertices[0].color.a());
        let hidden = gradient(bar, egui::Color32::BLACK, 0.0, true);
        assert!(hidden.vertices.iter().all(|v| v.color.a() == 0));
    }

    #[test]
    fn shared_top_and_bottom_gradients_are_exact_mirrors() {
        let bar = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(960.0, 112.0));
        let ink = egui::Color32::from_rgb(23, 24, 27);
        let top = gradient(bar, ink, crate::tokens::AMBIENT_VEIL_STRENGTH, false);
        let bottom = gradient(bar, ink, crate::tokens::AMBIENT_VEIL_STRENGTH, true);
        for row in 0..=ROWS {
            assert_eq!(
                top.vertices[row * 2].color,
                bottom.vertices[(ROWS - row) * 2].color
            );
        }
        assert_eq!(top.vertices[ROWS * 2].color.a(), 0);
        assert_eq!(bottom.vertices[0].color.a(), 0);
    }

    #[test]
    fn hidden_ambient_veil_writes_no_opacity() {
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 40.0));
        let mesh = gradient(rect, egui::Color32::BLACK, 0.0, false);
        assert!(mesh.vertices.iter().all(|v| v.color.a() == 0));
    }

    #[test]
    fn mesh_has_bounded_geometry_and_transparent_last_row() {
        let rect = egui::Rect::from_min_size(egui::pos2(11.0, 7.0), egui::vec2(960.0, 40.0));
        let mesh = gradient(rect, egui::Color32::from_rgb(23, 24, 27), 1.0, false);
        assert_eq!(mesh.vertices.len(), 2 * (ROWS + 1));
        assert_eq!(mesh.indices.len(), 6 * ROWS);
        assert!(
            mesh.vertices.iter().all(|v| rect.contains(v.pos)
                || v.pos.x == rect.right()
                || v.pos.y == rect.bottom())
        );
        assert_eq!(mesh.vertices[2 * ROWS].color.a(), 0);
        assert_eq!(mesh.vertices[2 * ROWS + 1].color.a(), 0);
    }
}
