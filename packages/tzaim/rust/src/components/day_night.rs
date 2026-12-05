use crate::{motion::ease_in_out, theme::mix_ink};
use egui::{
    Color32, ColorImage, Pos2, Rect, Response, Sense, Stroke, StrokeKind, TextureHandle,
    TextureOptions, Ui, WidgetInfo, pos2, vec2,
};

const WIDTH: f32 = 144.0;
const HEIGHT: f32 = 60.0;
const RADIUS: f32 = 23.0;
const SECONDS: f64 = 0.68;

#[derive(Clone, Copy)]
struct Motion {
    target: bool,
    from: f32,
    start: f64,
}
impl Motion {
    fn new(target: bool, now: f64) -> Self {
        Self {
            target,
            from: f32::from(u8::from(target)),
            start: now,
        }
    }
    fn sample(self, now: f64, seconds: f64) -> f32 {
        let end = f32::from(u8::from(self.target));
        let t = ease_in_out(((now - self.start) / seconds).clamp(0.0, 1.0) as f32);
        self.from + (end - self.from) * t
    }
    fn update(&mut self, target: bool, now: f64, seconds: f64, reduced: bool) -> f32 {
        if reduced {
            *self = Self::new(target, now);
        } else if self.target != target {
            *self = Self {
                target,
                from: self.sample(now, seconds),
                start: now,
            };
        }
        self.sample(now, seconds)
    }
}

#[derive(Clone)]
struct Cache {
    phase: u8,
    glow: u8,
    enabled: bool,
    dimensions: [usize; 2],
    texture: TextureHandle,
}

fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}
fn coverage(distance: f32, aa: f32) -> f32 {
    (0.5 - distance / aa).clamp(0.0, 1.0)
}
fn capsule_distance(p: Pos2) -> f32 {
    let cx = p.x.clamp(HEIGHT * 0.5, WIDTH - HEIGHT * 0.5);
    (p - pos2(cx, HEIGHT * 0.5)).length() - HEIGHT * 0.5
}
fn center(phase: f32) -> Pos2 {
    pos2(30.0 + 84.0 * phase, 30.0)
}
fn cloud_distance(p: Pos2, circles: &[(f32, f32, f32)]) -> f32 {
    circles
        .iter()
        .map(|&(x, y, r)| (p - pos2(x, y)).length() - r)
        .fold(f32::INFINITY, f32::min)
}
const BACK_CLOUD: &[(f32, f32, f32)] = &[
    (18.0, 60.0, 17.0),
    (41.0, 61.0, 22.0),
    (62.0, 52.0, 20.0),
    (83.0, 50.0, 22.0),
    (103.0, 38.0, 23.0),
    (126.0, 30.0, 24.0),
    (148.0, 20.0, 25.0),
];
const FRONT_CLOUD: &[(f32, f32, f32)] = &[
    (15.0, 67.0, 15.0),
    (37.0, 66.0, 19.0),
    (55.0, 61.0, 16.0),
    (76.0, 64.0, 22.0),
    (96.0, 53.0, 19.0),
    (116.0, 50.0, 20.0),
    (135.0, 35.0, 23.0),
    (154.0, 24.0, 24.0),
];
const STARS: &[(f32, f32, f32)] = &[
    (19.0, 32.0, 1.0),
    (30.0, 13.0, 3.6),
    (47.0, 43.0, 2.5),
    (55.0, 20.0, 0.9),
    (69.0, 30.0, 3.3),
    (76.0, 10.0, 0.8),
    (22.0, 46.0, 0.7),
    (64.0, 51.0, 0.7),
    (88.0, 19.0, 1.0),
];

fn paint_pixel(p: Pos2, phase: f32, hover: f32, enabled: bool, aa: f32) -> Color32 {
    let edge = coverage(capsule_distance(p), aa);
    if edge == 0.0 {
        return Color32::TRANSPARENT;
    }
    let y = (p.y / HEIGHT).clamp(0.0, 1.0);
    let day = mix_ink(rgb(52, 116, 174), rgb(144, 205, 241), y);
    let night = mix_ink(rgb(28, 43, 70), rgb(4, 9, 20), y);
    let mut ink = mix_ink(day, night, phase);
    for &(x, sy, r) in STARS {
        let d = p - pos2(x, sy - (1.0 - phase) * 10.0);
        let distance = if r > 2.0 {
            (d.x.abs() / r).sqrt() + (d.y.abs() / r).sqrt() - 1.0
        } else {
            d.length() - r
        };
        let star = if r > 2.0 {
            coverage(distance * r, aa)
        } else {
            coverage(distance, aa)
        };
        ink = mix_ink(ink, rgb(229, 239, 255), star * phase);
    }
    let cp = p - vec2(phase * 8.0, phase * 42.0);
    for (clouds, top, bottom) in [
        (BACK_CLOUD, rgb(212, 233, 250), rgb(140, 180, 218)),
        (FRONT_CLOUD, rgb(255, 255, 255), rgb(213, 232, 250)),
    ] {
        let cloud = coverage(cloud_distance(cp, clouds), aa) * (1.0 - phase);
        ink = mix_ink(ink, mix_ink(top, bottom, y.powi(3)), cloud);
    }
    let c = center(phase);
    let d = p - c;
    let distance = d.length();
    let shadow = coverage((p - (c + vec2(0.0, 2.0))).length() - RADIUS, aa);
    ink = mix_ink(ink, rgb(10, 18, 32), shadow * 0.19 * (1.0 - phase));
    let thumb = coverage(distance - RADIUS, aa);
    let moon_base = mix_ink(rgb(35, 49, 72), rgb(15, 25, 45), y);
    let sun = mix_ink(
        rgb(255, 232, 101),
        rgb(244, 167, 29),
        (d.y / (2.0 * RADIUS) + 0.5).clamp(0.0, 1.0),
    );
    let disc = mix_ink(sun, moon_base, phase);
    ink = mix_ink(ink, disc, thumb);
    let cutter = c + vec2(58.0 - 44.0 * phase, -9.0 * phase);
    let illuminated = thumb * (1.0 - coverage((p - cutter).length() - 22.0, aa));
    let light = mix_ink(sun, rgb(218, 234, 255), phase);
    ink = mix_ink(ink, light, illuminated);
    let inner_glow = (1.0 - (distance / RADIUS).clamp(0.0, 1.0)).powf(0.65);
    let highlight = illuminated * hover * (0.20 + 0.65 * inner_glow);
    ink = mix_ink(ink, rgb(255, 255, 255), highlight);
    if !enabled {
        ink = mix_ink(ink, rgb(110, 118, 132), 0.52);
    }
    Color32::from_rgba_unmultiplied(ink.r(), ink.g(), ink.b(), (edge * 255.0).round() as u8)
}

fn raster(dimensions: [usize; 2], phase: f32, hover: f32, enabled: bool) -> ColorImage {
    let [w, h] = dimensions;
    let aa = (WIDTH / w as f32).max(HEIGHT / h as f32);
    let pixels = (0..h)
        .flat_map(|y| {
            (0..w).map(move |x| {
                paint_pixel(
                    pos2(
                        (x as f32 + 0.5) * WIDTH / w as f32,
                        (y as f32 + 0.5) * HEIGHT / h as f32,
                    ),
                    phase,
                    hover,
                    enabled,
                    aa,
                )
            })
        })
        .collect();
    ColorImage::new(dimensions, pixels)
}

pub fn day_night_specimen(ui: &mut Ui, night: &mut bool, accessible_name: &str) -> Response {
    let (rect, mut response) = ui.allocate_exact_size(vec2(WIDTH, HEIGHT), Sense::click());
    let enabled = ui.is_enabled() && response.enabled();
    if enabled && response.clicked() {
        *night = !*night;
        response.mark_changed();
    }
    response.widget_info(|| {
        WidgetInfo::selected(egui::Role::CheckBox, enabled, *night, accessible_name)
    });
    let reduced = ui.style().animation_time <= 0.0;
    let now = ui.input(|i| i.time);
    let motion_id = response.id.with("scenic-phase");
    let hover_id = response.id.with("scenic-hover");
    let mut motion = ui
        .ctx()
        .data(|d| d.get_temp::<Motion>(motion_id))
        .unwrap_or_else(|| Motion::new(*night, now));
    let phase = motion.update(*night, now, SECONDS, reduced);
    let over_handle = enabled
        && response.hovered()
        && response
            .hover_pos()
            .is_some_and(|p| (p - (rect.min + center(phase).to_vec2())).length() <= RADIUS);
    let mut hover = ui
        .ctx()
        .data(|d| d.get_temp::<Motion>(hover_id))
        .unwrap_or_else(|| Motion::new(false, now));
    let glow = hover.update(over_handle, now, 0.16, reduced);
    if (!reduced
        && motion.from != f32::from(u8::from(motion.target))
        && now - motion.start < SECONDS)
        || (!reduced && hover.from != f32::from(u8::from(hover.target)) && now - hover.start < 0.16)
    {
        ui.ctx().request_repaint();
    }
    ui.ctx().data_mut(|d| {
        d.insert_temp(motion_id, motion);
        d.insert_temp(hover_id, hover);
    });
    if ui.is_rect_visible(rect) {
        let dpi = ui.ctx().pixels_per_point().clamp(1.0, 3.0);
        let dimensions = [
            (WIDTH * dpi).ceil() as usize,
            (HEIGHT * dpi).ceil() as usize,
        ];
        let phase = (phase * 255.0).round() as u8;
        let glow = (glow * 255.0).round() as u8;
        let cache_id = response.id.with("scenic-paint");
        let previous = ui.ctx().data(|d| d.get_temp::<Cache>(cache_id));
        let mut cache = match previous {
            Some(cache) => cache,
            None => Cache {
                phase,
                glow,
                enabled,
                dimensions,
                texture: ui.ctx().load_texture(
                    "tzaim-scenic-switch",
                    raster(
                        dimensions,
                        f32::from(phase) / 255.0,
                        f32::from(glow) / 255.0,
                        enabled,
                    ),
                    TextureOptions::LINEAR,
                ),
            },
        };
        if (cache.phase, cache.glow, cache.enabled, cache.dimensions)
            != (phase, glow, enabled, dimensions)
        {
            cache.texture.set(
                raster(
                    dimensions,
                    f32::from(phase) / 255.0,
                    f32::from(glow) / 255.0,
                    enabled,
                ),
                TextureOptions::LINEAR,
            );
            cache.phase = phase;
            cache.glow = glow;
            cache.enabled = enabled;
            cache.dimensions = dimensions;
        }
        ui.painter().image(
            cache.texture.id(),
            rect,
            Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)),
            Color32::WHITE,
        );
        ui.ctx().data_mut(|d| d.insert_temp(cache_id, cache));
        if enabled && response.has_focus() {
            ui.painter().rect_stroke(
                rect,
                HEIGHT * 0.5,
                Stroke::new(1.5, crate::Theme::from_ui(ui).focus),
                StrokeKind::Inside,
            );
        }
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn motion_reverses_without_jumping_and_reduced_motion_snaps() {
        let mut m = Motion::new(false, 0.0);
        assert_eq!(m.update(true, 1.0, SECONDS, false), 0.0);
        let mid = m.sample(1.3, SECONDS);
        assert!(mid > 0.0 && mid < 1.0);
        assert_eq!(m.update(false, 1.3, SECONDS, false), mid);
        assert_eq!(m.sample(2.0, SECONDS), 0.0);
        assert_eq!(m.update(true, 2.0, SECONDS, true), 1.0);
    }

    #[test]
    fn thumb_stays_inside_and_hover_changes_only_thumb() {
        for step in 0..=10 {
            let t = step as f32 / 10.0;
            let c = center(t);
            assert!(capsule_distance(c) <= -RADIUS);
            for y in 0..60 {
                for x in 0..144 {
                    let p = pos2(x as f32 + 0.5, y as f32 + 0.5);
                    if (p - c).length() > RADIUS + 1.0 {
                        assert_eq!(
                            paint_pixel(p, t, 0.0, true, 1.0),
                            paint_pixel(p, t, 1.0, true, 1.0)
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn rounded_mask_and_dark_gradient() {
        assert_eq!(
            paint_pixel(pos2(0.0, 0.0), 1.0, 1.0, true, 1.0),
            Color32::TRANSPARENT
        );
        let top = paint_pixel(pos2(82.0, 4.0), 1.0, 0.0, true, 1.0);
        let bottom = paint_pixel(pos2(82.0, 56.0), 1.0, 0.0, true, 1.0);
        assert!(bottom.b() < top.b());
        assert_eq!(raster([144, 60], 0.0, 0.0, true).pixels.len(), 8640);
    }

    #[test]
    fn disabled_widget_does_not_change_and_hit_is_fixed() {
        let ctx = egui::Context::default();
        for initial in [false, true] {
            let mut night = initial;
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                let response = ui
                    .add_enabled_ui(false, |ui| {
                        day_night_specimen(ui, &mut night, "Scenic preview")
                    })
                    .inner;
                assert_eq!(response.rect.size(), vec2(WIDTH, HEIGHT));
                assert!(!response.changed());
            });
            out.textures_delta.clear();
            assert_eq!(night, initial);
        }
    }
}
