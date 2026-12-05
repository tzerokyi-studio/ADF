use egui::{Rect, Ui, Vec2, pos2, vec2};
pub const RADIUS: f32 = 12.0;
pub const ORBIT_SENSITIVITY: f64 = 0.008;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Orbit {
    pub yaw: f64,
    pub pitch: f64,
}
pub fn grab_orbit(old: Orbit, delta: Vec2, min_pitch: f64, max_pitch: f64) -> Orbit {
    if !delta.x.is_finite() || !delta.y.is_finite() {
        return old;
    }
    Orbit {
        yaw: (old.yaw - f64::from(delta.x) * ORBIT_SENSITIVITY).rem_euclid(core::f64::consts::TAU),
        pitch: (old.pitch + f64::from(delta.y) * ORBIT_SENSITIVITY).clamp(min_pitch, max_pitch),
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Geometry {
    pub outer: Rect,
    pub content: Rect,
    pub radius: f32,
}
pub fn geometry(rect: Rect) -> Geometry {
    let radius = RADIUS
        .min(rect.width().max(0.0) * 0.5)
        .min(rect.height().max(0.0) * 0.5);
    let inset = radius * (1.0 - core::f32::consts::FRAC_1_SQRT_2) + 1.0;
    Geometry {
        outer: rect,
        content: rect.shrink(inset.min(rect.width().min(rect.height()).max(0.0) * 0.5)),
        radius,
    }
}

pub fn frame(ui: &Ui, rect: Rect, fill: egui::Color32) -> (Geometry, egui::Painter) {
    let g = geometry(rect);
    ui.painter().rect_filled(g.outer, g.radius, fill);
    (
        g,
        ui.painter()
            .with_clip_rect(g.content.intersect(ui.clip_rect())),
    )
}

pub fn texture(ui: &Ui, rect: Rect, texture: egui::TextureId) {
    let g = geometry(rect);
    if !rect.is_positive() {
        return;
    }
    let mut mesh = egui::Mesh::with_texture(texture);
    let center = rect.center();
    let uv = |p: egui::Pos2| {
        pos2(
            (p.x - rect.left()) / rect.width(),
            (p.y - rect.top()) / rect.height(),
        )
    };
    mesh.vertices.push(egui::epaint::Vertex {
        pos: center,
        uv: uv(center),
        color: egui::Color32::WHITE,
    });
    let r = g.radius;
    let corners = [
        (rect.right_bottom() - vec2(r, r), 0.0_f32),
        (rect.left_bottom() + vec2(r, -r), 90.0),
        (rect.left_top() + vec2(r, r), 180.0),
        (rect.right_top() + vec2(-r, r), 270.0),
    ];
    for (c, start) in corners {
        for i in 0..=8 {
            let a = (start + i as f32 * 90.0 / 8.0).to_radians();
            let p = c + vec2(a.cos(), a.sin()) * r;
            mesh.vertices.push(egui::epaint::Vertex {
                pos: p,
                uv: uv(p),
                color: egui::Color32::WHITE,
            });
        }
    }
    let last = mesh.vertices.len() as u32 - 1;
    for i in 1..=last {
        mesh.indices
            .extend_from_slice(&[0, i, if i == last { 1 } else { i + 1 }]);
    }
    ui.painter().add(egui::Shape::mesh(mesh));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn four_corners_stay_clear_and_orbit_is_incremental() {
        for size in [vec2(20.0, 18.0), vec2(640.0, 480.0)] {
            let rect = Rect::from_min_size(pos2(12.0, 8.0), size);
            let g = geometry(rect);
            let offset = g.content.min - rect.min;
            assert!(g.radius > 0.0 && offset.x > 0.0 && offset.y > 0.0);
            assert!((offset - (rect.max - g.content.max)).length() < 0.001);
            assert!((offset.x - g.radius).powi(2) * 2.0 <= g.radius.powi(2));
        }
        let old = Orbit {
            yaw: 1.0,
            pitch: 0.0,
        };
        let right = grab_orbit(old, vec2(10.0, 0.0), -1.2, 1.2);
        assert!(right.yaw < old.yaw);
        let back = grab_orbit(right, vec2(-10.0, 0.0), -1.2, 1.2);
        assert!((back.yaw - old.yaw).abs() < 1e-9);
        assert_eq!(grab_orbit(old, vec2(0.0, 1000.0), -1.2, 1.2).pitch, 1.2);
    }
}
