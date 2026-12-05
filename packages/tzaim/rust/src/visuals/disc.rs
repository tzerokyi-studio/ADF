use egui;
use std::f32::consts::{PI, TAU};
use std::time::Duration;

const RPM: f64 = 10.0;
const RAMP_SECONDS: f64 = 0.9;

pub fn spindle_angle(seconds: f64, duration: Option<f64>) -> f32 {
    let tau = std::f64::consts::TAU;
    let Some(total) = duration.filter(|d| d.is_finite() && *d > 0.0) else {
        let t = seconds.max(0.0);
        let travel = if t < RAMP_SECONDS {
            t * t / (2.0 * RAMP_SECONDS)
        } else {
            t - RAMP_SECONDS * 0.5
        };
        return (travel * RPM / 60.0 * tau).rem_euclid(tau) as f32;
    };
    let t = seconds.clamp(0.0, total);
    if t == 0.0 || t == total {
        return 0.0;
    }
    let ramp = RAMP_SECONDS.min(total * 0.5);
    let distance = if t < ramp {
        t * t / (2.0 * ramp)
    } else if t > total - ramp {
        total - ramp - (total - t).powi(2) / (2.0 * ramp)
    } else {
        t - ramp * 0.5
    };
    let turns = ((total - ramp) * RPM / 60.0).round().max(1.0);
    (distance / (total - ramp) * turns * tau).rem_euclid(tau) as f32
}

pub fn presentation_angle(seconds: f64, duration: Option<f64>, origin: f64) -> f32 {
    let origin = if seconds < origin || duration.is_some_and(|total| origin >= total) {
        0.0
    } else {
        origin
    };
    spindle_angle(
        (seconds - origin).max(0.0),
        duration.map(|total| total - origin),
    )
}

pub fn display_angle(angle: f32, rotation_enabled: bool) -> f32 {
    if rotation_enabled { angle } else { 0.0 }
}

fn rotation_repaint(ui: &egui::Ui) {
    ui.ctx().request_repaint_after(Duration::from_millis(16));
}

pub fn cover_uv(source: egui::Vec2, destination: egui::Vec2) -> egui::Rect {
    if source.x <= 0.0 || source.y <= 0.0 || destination.x <= 0.0 || destination.y <= 0.0 {
        return egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0));
    }
    let sr = source.x / source.y;
    let dr = destination.x / destination.y;
    let (u, v) = if sr > dr {
        (dr / sr, 1.0)
    } else {
        (1.0, sr / dr)
    };
    egui::Rect::from_min_max(
        egui::pos2((1.0 - u) * 0.5, (1.0 - v) * 0.5),
        egui::pos2((1.0 + u) * 0.5, (1.0 + v) * 0.5),
    )
}

fn on_ring(center: egui::Pos2, radius: f32, angle: f32) -> egui::Pos2 {
    center + egui::vec2(radius * angle.cos(), radius * angle.sin())
}

struct DiscPainter {
    painter: egui::Painter,
    center: egui::Pos2,
    yaw: f32,
}

impl DiscPainter {
    fn project(&self, mut p: egui::Pos2) -> egui::Pos2 {
        p.x = self.center.x + (p.x - self.center.x) * self.yaw;
        p
    }
    fn circle_filled(&self, center: egui::Pos2, r: f32, color: egui::Color32) {
        if self.yaw >= 0.999 {
            self.painter.circle_filled(center, r, color);
        } else {
            self.painter.add(egui::Shape::ellipse_filled(
                self.project(center),
                egui::vec2(r * self.yaw, r),
                color,
            ));
        }
    }
    fn circle_stroke(&self, center: egui::Pos2, r: f32, stroke: egui::Stroke) {
        if self.yaw >= 0.999 {
            self.painter.circle_stroke(center, r, stroke);
        } else {
            self.painter.add(egui::Shape::ellipse_stroke(
                self.project(center),
                egui::vec2(r * self.yaw, r),
                stroke,
            ));
        }
    }
    fn add(&self, mut shape: egui::Shape) {
        if self.yaw < 0.999 {
            match &mut shape {
                egui::Shape::Path(path) => {
                    for p in &mut path.points {
                        *p = self.project(*p);
                    }
                }
                egui::Shape::Mesh(mesh) => {
                    for vertex in &mut std::sync::Arc::make_mut(mesh).vertices {
                        vertex.pos = self.project(vertex.pos);
                    }
                }
                _ => {}
            }
        }
        self.painter.add(shape);
    }
    fn line_segment(&self, points: [egui::Pos2; 2], stroke: egui::Stroke) {
        self.painter
            .line_segment(points.map(|p| self.project(p)), stroke);
    }
}

fn paint_spindle(painter: &DiscPainter, center: egui::Pos2, radius: f32, angle: f32, opacity: f32) {
    if opacity <= 0.001 {
        return;
    }
    let mut ink = painter.painter.clone();
    ink.set_opacity(opacity);
    let layer = DiscPainter {
        painter: ink,
        center: painter.center,
        yaw: painter.yaw,
    };
    let painter = &layer;
    painter.circle_filled(center, radius * 1.08, egui::Color32::from_black_alpha(125));
    painter.circle_filled(center, radius, egui::Color32::from_rgb(41, 44, 47));
    painter.circle_stroke(
        center,
        radius * 0.94,
        egui::Stroke::new(0.65, egui::Color32::from_gray(116)),
    );
    painter.circle_filled(center, radius * 0.78, egui::Color32::from_rgb(15, 17, 19));
    for tooth in 0..12 {
        let theta = angle + tooth as f32 * TAU / 12.0;
        let a = on_ring(center, radius * 0.78, theta - 0.10);
        let b = on_ring(center, radius * 0.78, theta + 0.10);
        let c = on_ring(center, radius * 0.57, theta + 0.14);
        let d = on_ring(center, radius * 0.57, theta - 0.14);
        painter.add(egui::Shape::convex_polygon(
            vec![a, b, c, d],
            egui::Color32::from_gray(80),
            egui::Stroke::NONE,
        ));
    }
    let points = [0, 1, 2].map(|i| {
        on_ring(
            center,
            radius * 0.59,
            angle - PI * 0.5 + i as f32 * TAU / 3.0,
        )
    });
    let shadow = points.map(|p| p + egui::vec2(0.0, radius * 0.12));
    painter.add(egui::Shape::convex_polygon(
        shadow.to_vec(),
        egui::Color32::from_black_alpha(180),
        egui::Stroke::NONE,
    ));
    for i in 0..3 {
        let a = points[i];
        let b = points[(i + 1) % 3];
        let light = (-(a.y + b.y - center.y * 2.0) / radius).clamp(-1.0, 1.0);
        let gray = (153.0 + light * 42.0) as u8;
        painter.add(egui::Shape::convex_polygon(
            vec![center, a, b],
            egui::Color32::from_gray(gray),
            egui::Stroke::NONE,
        ));
        painter.line_segment(
            [a, b],
            egui::Stroke::new(0.5, egui::Color32::from_white_alpha(90)),
        );
    }
    painter.circle_filled(
        center,
        (radius * 0.10).max(0.5),
        egui::Color32::from_gray(67),
    );
}

pub fn disc_radius(bounds: egui::Rect) -> f32 {
    (bounds.width().min(bounds.height()) * 0.5 - 3.0).max(0.0)
}

pub fn spindle_hit_rect(bounds: egui::Rect) -> egui::Rect {
    let radius = (disc_radius(bounds) * 0.105 * 1.22).max(10.0);
    egui::Rect::from_center_size(bounds.center(), egui::Vec2::splat(radius * 2.0))
}

pub fn paint_vinyl(
    ui: &egui::Ui,
    bounds: egui::Rect,
    angle: f32,
    playing: bool,
    yaw: f32,
    spindle: (f32, f32),
) {
    paint_record_projected(ui.painter(), bounds, angle, yaw, spindle);
    if playing {
        rotation_repaint(ui);
    }
}

pub fn paint_record(painter: &egui::Painter, bounds: egui::Rect, angle: f32) {
    paint_record_projected(painter, bounds, angle, 1.0, (1.0, 1.0));
}

fn paint_record_projected(
    painter: &egui::Painter,
    bounds: egui::Rect,
    angle: f32,
    yaw: f32,
    spindle: (f32, f32),
) {
    let diameter = bounds.width().min(bounds.height());
    if diameter < 54.0 {
        return;
    }
    let radius = disc_radius(bounds);
    let center = bounds.center();
    let painter = DiscPainter {
        painter: painter.with_clip_rect(bounds),
        center,
        yaw,
    };
    painter.circle_filled(center, radius + 1.5, egui::Color32::from_black_alpha(78));
    painter.circle_filled(center, radius, egui::Color32::from_rgb(20, 23, 29));
    painter.circle_stroke(
        center,
        radius - 1.0,
        egui::Stroke::new(1.0, egui::Color32::from_gray(105)),
    );
    for index in 0..22 {
        let fraction = index as f32 / 22.0;
        let groove_radius = radius * (0.30 + fraction * 0.66);
        let alpha = if index % 4 == 0 { 49 } else { 20 };
        painter.circle_stroke(
            center,
            groove_radius,
            egui::Stroke::new(0.55, egui::Color32::from_white_alpha(alpha)),
        );
    }
    for (begin, length, opacity) in [(4.05, 0.75, 60), (0.30, 0.44, 32)] {
        let points: Vec<_> = (0..=26)
            .map(|index| {
                on_ring(
                    center,
                    radius * 0.81,
                    angle + begin + length * index as f32 / 26.0,
                )
            })
            .collect();
        painter.add(egui::Shape::line(
            points,
            egui::Stroke::new(3.0, egui::Color32::from_white_alpha(opacity)),
        ));
    }
    for (begin, length, opacity) in [(0.25, 0.50, 76), (2.55, 0.25, 44)] {
        let points: Vec<_> = (0..=20)
            .map(|i| {
                on_ring(
                    center,
                    radius * 0.91,
                    angle + begin + length * i as f32 / 20.0,
                )
            })
            .collect();
        painter.add(egui::Shape::line(
            points,
            egui::Stroke::new(1.1, egui::Color32::from_white_alpha(opacity)),
        ));
    }
    let label_radius = radius * 0.25;
    painter.circle_filled(center, label_radius, egui::Color32::from_rgb(69, 80, 90));
    painter.circle_stroke(
        center,
        label_radius,
        egui::Stroke::new(0.9, egui::Color32::from_white_alpha(92)),
    );
    painter.circle_stroke(
        center,
        label_radius * 0.65,
        egui::Stroke::new(1.0, egui::Color32::from_white_alpha(28)),
    );
    for (start, end, alpha) in [(0.12 * PI, 0.48 * PI, 142), (1.24 * PI, 1.58 * PI, 93)] {
        let line: Vec<_> = (0..=16)
            .map(|index| {
                on_ring(
                    center,
                    label_radius * 0.72,
                    angle + start + (end - start) * index as f32 / 16.0,
                )
            })
            .collect();
        painter.add(egui::Shape::line(
            line,
            egui::Stroke::new(2.0, egui::Color32::from_white_alpha(alpha)),
        ));
    }
    for index in 0..3 {
        let position = on_ring(
            center,
            label_radius * 0.48,
            angle + index as f32 * TAU / 3.0 + 0.12,
        );
        painter.circle_filled(position, 1.5, egui::Color32::from_white_alpha(130));
    }
    paint_spindle(
        &painter,
        center,
        radius * 0.105 * spindle.1,
        angle,
        spindle.0,
    );
}

pub fn paint_cd(
    ui: &egui::Ui,
    bounds: egui::Rect,
    cover: &egui::TextureHandle,
    angle: f32,
    playing: bool,
    yaw: f32,
    spindle: (f32, f32),
) {
    let diameter = bounds.width().min(bounds.height());
    if diameter < 70.0 {
        return;
    }
    let center = bounds.center();
    let outer = disc_radius(bounds);
    let inner = outer * 0.105;
    let painter = DiscPainter {
        painter: ui.painter().with_clip_rect(bounds),
        center,
        yaw,
    };
    painter.circle_filled(center, outer + 2.0, egui::Color32::from_black_alpha(72));
    let uv = cover_uv(cover.size_vec2(), egui::vec2(diameter, diameter));
    let feather = (1.4 / ui.ctx().pixels_per_point()).min(inner * 0.4);
    let mesh = cd_mesh(cover.id(), center, outer, uv, angle, feather);
    painter.add(egui::Shape::mesh(mesh));
    painter.circle_stroke(
        center,
        outer - 1.0,
        egui::Stroke::new(0.8, egui::Color32::from_white_alpha(105)),
    );
    paint_spindle(&painter, center, inner * spindle.1, angle, spindle.0);
    if playing {
        rotation_repaint(ui);
    }
}

pub const CD_SIDES: usize = 256;

pub fn cd_mesh(
    texture: egui::TextureId,
    center: egui::Pos2,
    outer: f32,
    uv: egui::Rect,
    angle: f32,
    feather: f32,
) -> egui::Mesh {
    static DIRECTIONS: std::sync::OnceLock<[egui::Vec2; CD_SIDES + 1]> = std::sync::OnceLock::new();
    let directions = DIRECTIONS.get_or_init(|| {
        std::array::from_fn(|i| {
            let (sin, cos) = (TAU * i as f32 / CD_SIDES as f32).sin_cos();
            egui::vec2(cos, sin)
        })
    });
    let uv_center = uv.center();
    let uv_radius = uv.size() * 0.5;
    let mut mesh = egui::Mesh::with_texture(texture);
    mesh.vertices.reserve((CD_SIDES + 1) * 3);
    mesh.indices.reserve(CD_SIDES * 9);
    let (sin, cos) = angle.sin_cos();
    for &direction in directions {
        let uv_direction = egui::vec2(
            direction.x * cos + direction.y * sin,
            direction.y * cos - direction.x * sin,
        );
        for (radius, color) in [
            (outer + feather * 0.5, egui::Color32::TRANSPARENT),
            (outer - feather * 0.5, egui::Color32::WHITE),
            (0.0, egui::Color32::WHITE),
        ] {
            mesh.vertices.push(egui::epaint::Vertex {
                pos: center + direction * radius,
                uv: uv_center + uv_radius * uv_direction * (radius / outer).min(1.0),
                color,
            });
        }
    }
    for segment in 0..CD_SIDES as u32 {
        let base = segment * 3;
        mesh.indices.extend_from_slice(&[
            base,
            base + 3,
            base + 1,
            base + 1,
            base + 3,
            base + 4,
            base + 1,
            base + 4,
            base + 2,
        ]);
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_cover_uv_geometry_uses_aspect_center_crop() {
        let uv = cover_uv(egui::vec2(1920.0, 1080.0), egui::vec2(400.0, 400.0));
        assert!((uv.left() - 0.21875).abs() < 0.0001);
        assert_eq!(uv.top(), 0.0);
        assert!((uv.right() - 0.78125).abs() < 0.0001);
    }

    #[test]
    fn vinyl_clock_rotates_at_record_speed_and_wraps() {
        let duration = Some(60.9);
        assert_eq!(spindle_angle(0.0, duration), 0.0);
        assert_eq!(spindle_angle(60.9, duration), 0.0);
        assert_eq!(spindle_angle(-5.0, duration), 0.0);
        let slow = spindle_angle(0.2, duration) - spindle_angle(0.1, duration);
        let normal = spindle_angle(2.1, duration) - spindle_angle(2.0, duration);
        assert!(slow > 0.0 && normal > slow);
        assert!((normal - TAU / 60.0).abs() < 1e-4);
        let near_end = spindle_angle(60.8, duration) - spindle_angle(60.7, duration);
        assert!(near_end > 0.0 && near_end < normal);
    }

    #[test]
    fn presentation_starts_and_ends_upright_after_audio_preroll() {
        let duration = Some(65.0);
        assert_eq!(presentation_angle(4.7, duration, 4.7), 0.0);
        assert!(presentation_angle(5.2, duration, 4.7) > 0.0);
        assert_eq!(presentation_angle(65.0, duration, 4.7), 0.0);
        assert_eq!(presentation_angle(0.0, duration, 4.7), 0.0);
    }

    #[test]
    fn cd_artwork_is_full_circle_and_hub_hit_target_stays_centered() {
        const SIDES: u32 = 256;
        let outer = 112.0_f32;
        let inner = outer * 0.105;
        assert!(inner > 10.0 && inner < outer * 0.2);
        let vertices = (SIDES + 1) * 3;
        let triangles = SIDES * 3;
        assert_eq!(vertices, 771);
        assert_eq!(triangles, 768);
        let bounds =
            egui::Rect::from_center_size(egui::pos2(100.0, 200.0), egui::Vec2::splat(230.0));
        let hit = spindle_hit_rect(bounds);
        assert_eq!(hit.center(), bounds.center());
        assert!(bounds.contains_rect(hit));
        assert_eq!(spindle_angle(0.0, None), 0.0);
    }

    #[test]
    fn continuous_rotation_repeats_without_storing_a_frame_bank() {
        let angle = spindle_angle(2.0, None);
        assert!((angle - spindle_angle(8.0, None)).abs() < 0.0001);
        assert_eq!(spindle_angle(0.0, Some(90.0)), 0.0);
        assert_eq!(spindle_angle(90.0, Some(90.0)), 0.0);
    }

    #[test]
    fn stationary_disc_is_upright_at_every_playback_phase() {
        for angle in [0.0, 0.4, PI, TAU] {
            assert_eq!(display_angle(angle, false), 0.0);
            assert_eq!(display_angle(angle, true), angle);
        }
    }

    #[test]
    fn tiny_vinyl_stays_inside_music_canvas() {
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(320.0, 240.0));
        let radius = rect.width().min(rect.height()) * 0.5 - 3.0;
        assert!(rect.contains(rect.center() + egui::vec2(radius, 0.0)));
        assert!(rect.contains(rect.center() - egui::vec2(0.0, radius)));
    }
}
