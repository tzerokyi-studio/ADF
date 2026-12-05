use egui::{Color32, Mesh, Pos2, Ui, vec2};
use std::f32::consts::{FRAC_PI_2, TAU};

#[derive(Clone, Copy, Debug)]
pub struct Segment {
    pub start: f32,
    pub end: f32,
    pub color: Color32,
}

pub fn arc_steps(radius: f32, sweep: f32, pixels_per_point: f32) -> usize {
    if !radius.is_finite()
        || !sweep.is_finite()
        || !pixels_per_point.is_finite()
        || radius <= 0.0
        || sweep <= 0.0
        || pixels_per_point <= 0.0
    {
        return 0;
    }
    let physical = (radius * pixels_per_point).max(1.0);
    let step = (2.0 * (1.0 - 0.20 / physical).clamp(-1.0, 1.0).acos()).max(TAU / 1024.0);
    (sweep.min(TAU) / step).ceil().clamp(1.0, 1024.0) as usize
}

pub fn mesh(
    center: Pos2,
    inner: f32,
    outer: f32,
    pixels_per_point: f32,
    segments: &[Segment],
) -> Mesh {
    let mut mesh = Mesh::default();
    if !inner.is_finite()
        || !outer.is_finite()
        || inner <= 0.0
        || outer <= inner
        || !pixels_per_point.is_finite()
        || pixels_per_point <= 0.0
    {
        return mesh;
    }
    let half = (0.5 / pixels_per_point)
        .min((outer - inner) * 0.25)
        .min(inner * 0.5);
    let radii = [inner - half, inner + half, outer - half, outer + half];
    for segment in segments {
        if !segment.start.is_finite()
            || !segment.end.is_finite()
            || segment.color == Color32::TRANSPARENT
        {
            continue;
        }
        let start = segment.start.clamp(0.0, 1.0);
        let end = segment.end.clamp(0.0, 1.0);
        let sweep = (end - start) * TAU;
        let steps = arc_steps(outer, sweep, pixels_per_point);
        if steps == 0 {
            continue;
        }
        let base = mesh.vertices.len() as u32;
        let colors = [
            Color32::TRANSPARENT,
            segment.color,
            segment.color,
            Color32::TRANSPARENT,
        ];
        for step in 0..=steps {
            let angle = start * TAU - FRAC_PI_2 + sweep * step as f32 / steps as f32;
            let dir = vec2(angle.cos(), angle.sin());
            for (radius, color) in radii.into_iter().zip(colors) {
                mesh.colored_vertex(center + dir * radius, color);
            }
            if step > 0 {
                let a = base + (step - 1) as u32 * 4;
                for band in 0..3 {
                    let i = a + band;
                    mesh.add_triangle(i, i + 1, i + 4);
                    mesh.add_triangle(i + 1, i + 5, i + 4);
                }
            }
        }
    }
    mesh
}
pub fn paint(ui: &Ui, center: Pos2, inner: f32, outer: f32, segments: &[Segment]) {
    let mesh = mesh(center, inner, outer, ui.ctx().pixels_per_point(), segments);
    if !mesh.indices.is_empty() {
        ui.painter().add(egui::Shape::mesh(mesh));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn empty_and_zero_sweep_emit_no_geometry() {
        let empty = Segment {
            start: 0.0,
            end: 0.0,
            color: Color32::WHITE,
        };
        assert!(
            mesh(Pos2::ZERO, 20.0, 30.0, 1.0, &[empty])
                .indices
                .is_empty()
        );
        assert!(mesh(Pos2::ZERO, 20.0, 30.0, 2.0, &[]).vertices.is_empty());
    }
    #[test]
    fn curves_adapt_to_physical_dpi_and_have_transparent_edges() {
        assert!(arc_steps(120.0, TAU, 2.0) > arc_steps(120.0, TAU, 1.0));
        let s = Segment {
            start: 0.0,
            end: 1.0,
            color: Color32::WHITE,
        };
        for dpi in [1.0, 1.25, 2.0] {
            let m = mesh(Pos2::ZERO, 80.0, 120.0, dpi, &[s]);
            assert!(!m.indices.is_empty());
            assert!(m.indices.iter().all(|&i| (i as usize) < m.vertices.len()));
            for row in m.vertices.as_chunks::<4>().0 {
                assert_eq!(row[0].color, Color32::TRANSPARENT);
                assert_eq!(row[3].color, Color32::TRANSPARENT);
                assert_eq!(row[1].color, Color32::WHITE);
                assert!(
                    ((row[3].pos.to_vec2().length() - row[2].pos.to_vec2().length()) * dpi - 1.0)
                        .abs()
                        < 0.001
                );
            }
        }
    }
}
