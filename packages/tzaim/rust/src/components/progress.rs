use egui::{Color32, Painter, Rect, Response, Sense, Shape, Stroke, Ui, pos2, vec2};

pub fn fill_rect(track: Rect, fraction: f32) -> Option<Rect> {
    if !track.is_positive() || !fraction.is_finite() || fraction <= 0.0 {
        return None;
    }
    let width = track.width() * fraction.min(1.0);
    if width <= 0.0 || track.left() + width <= track.left() {
        return None;
    }
    let h = track.height();
    let height = if track.width() < h {
        h.min(width)
    } else if width < h {
        (width as f64 * (2.0 * h as f64 - width as f64)).sqrt() as f32
    } else {
        h
    };
    Some(Rect::from_min_max(
        pos2(track.left(), track.center().y - height * 0.5),
        pos2(track.left() + width, track.center().y + height * 0.5),
    ))
}

fn masked_lens_points(track: Rect, width: f32, dpi: f32) -> Vec<egui::Pos2> {
    let h = f64::from(track.height());
    let d = f64::from(width);
    let r = h * 0.5;
    let theta = (1.0 - d / h).clamp(0.0, 1.0).acos();
    let physical = (r * f64::from(dpi.max(0.1))).max(1.0);
    let step = (2.0 * (1.0 - 0.15 / physical).clamp(-1.0, 1.0).acos()).max(0.025);
    let n = (2.0 * theta / step).ceil().clamp(8.0, 128.0) as usize;
    let n = n + n % 2;
    let mut points = Vec::with_capacity(2 * (n + 1));
    for right in [true, false] {
        for i in 0..=n {
            let a = theta * (2.0 * i as f64 / n as f64 - 1.0) * if right { 1.0 } else { -1.0 };
            let inset = r * (1.0 - a.cos());
            let x = if right { d - inset } else { inset };
            let point = pos2(
                (f64::from(track.left()) + x) as f32,
                (f64::from(track.center().y) + r * a.sin()) as f32,
            );
            if points.last() != Some(&point) {
                points.push(point);
            }
        }
    }
    if points.len() > 2 && points.first() == points.last() {
        points.pop();
    }
    points
}

pub fn capsule_radius(rect: Rect) -> f32 {
    rect.width().min(rect.height()).max(0.0) * 0.5
}

pub fn capsule_points(rect: Rect, pixels_per_point: f32) -> Vec<egui::Pos2> {
    let radius = capsule_radius(rect);
    if !rect.is_positive() || !radius.is_finite() {
        return Vec::new();
    }
    let physical = (radius * pixels_per_point.max(0.1)).max(1.0);
    let step = (2.0 * (1.0 - 0.15 / physical).clamp(-1.0, 1.0).acos()).max(0.025);
    let n = (std::f32::consts::PI / step).ceil().clamp(8.0, 128.0) as usize;
    let n = n + n % 2;
    let horizontal = rect.width() >= rect.height();
    let (first, second, angle) = if horizontal {
        (
            pos2(rect.right() - radius, rect.center().y),
            pos2(rect.left() + radius, rect.center().y),
            -std::f32::consts::FRAC_PI_2,
        )
    } else {
        (
            pos2(rect.center().x, rect.bottom() - radius),
            pos2(rect.center().x, rect.top() + radius),
            0.0,
        )
    };
    let mut points = Vec::with_capacity(2 * (n + 1));
    for (center, start) in [(first, angle), (second, angle + std::f32::consts::PI)] {
        for i in 0..=n {
            let a = start + std::f32::consts::PI * i as f32 / n as f32;
            points.push(center + vec2(a.cos(), a.sin()) * radius);
        }
    }
    points.dedup_by(|a, b| a.distance(*b) < 0.00001);
    if points.len() > 2 && points[0].distance(*points.last().unwrap()) < 0.00001 {
        points.pop();
    }
    points
}
pub fn verify_capsule(rect: Rect, points: &[egui::Pos2], dpi: f32) -> bool {
    if !rect.is_positive() || !dpi.is_finite() || dpi <= 0.0 || points.len() < 8 {
        return false;
    }
    let radius = rect.width().min(rect.height()) * 0.5;
    let horizontal = rect.width() >= rect.height();
    let a = if horizontal {
        pos2(rect.left() + radius, rect.center().y)
    } else {
        pos2(rect.center().x, rect.top() + radius)
    };
    let b = if horizontal {
        pos2(rect.right() - radius, rect.center().y)
    } else {
        pos2(rect.center().x, rect.bottom() - radius)
    };
    let distance = |p: egui::Pos2| {
        let q = if horizontal {
            pos2(p.x.clamp(a.x, b.x), a.y)
        } else {
            pos2(a.x, p.y.clamp(a.y, b.y))
        };
        p.distance(q)
    };
    let tolerance = (0.2 / dpi).min(radius * 0.05).max(0.0001);
    if points
        .iter()
        .any(|p| !p.x.is_finite() || !p.y.is_finite() || (distance(*p) - radius).abs() > tolerance)
    {
        return false;
    }
    for edge in [
        rect.left_center(),
        rect.right_center(),
        rect.center_top(),
        rect.center_bottom(),
    ] {
        let nearest = (0..points.len())
            .map(|i| {
                let p = points[i];
                let q = points[(i + 1) % points.len()];
                let v = q - p;
                let t = if v.length_sq() > 0.0 {
                    ((edge - p).dot(v) / v.length_sq()).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                edge.distance(p + v * t)
            })
            .fold(f32::INFINITY, f32::min);
        if nearest > tolerance {
            return false;
        }
    }
    (0..points.len()).all(|i| {
        let p = points[i];
        let q = points[(i + 1) % points.len()];
        let mid = p + (q - p) * 0.5;
        (distance(mid) - radius).abs() <= (0.2 / dpi).max(radius * 0.021).max(0.0001)
    })
}
pub fn capsule(painter: &Painter, rect: Rect, color: Color32) {
    if color == Color32::TRANSPARENT {
        return;
    }
    let points = capsule_points(rect, painter.ctx().pixels_per_point());
    debug_assert!(
        points.is_empty() || verify_capsule(rect, &points, painter.ctx().pixels_per_point()),
        "non-capsule rail geometry"
    );
    if !points.is_empty() {
        painter.add(Shape::convex_polygon(points, color, Stroke::NONE));
    }
}

pub fn paint_plan(
    rect: Rect,
    fraction: f32,
    track: Color32,
    fill: Color32,
) -> [(Rect, Color32); 2] {
    let empty = (Rect::NOTHING, Color32::TRANSPARENT);
    if !rect.is_positive() {
        return [empty; 2];
    }
    if fraction.is_finite() && fraction >= 1.0 {
        return [(rect, fill), empty];
    }
    [
        (rect, track),
        fill_rect(rect, fraction).map_or(empty, |visible| {
            let d = visible.width();
            let h = rect.height();
            let bounds = if rect.width() >= h && d < h {
                Rect::from_min_size(pos2(rect.left() + d - h, rect.top()), vec2(h, h))
            } else {
                visible
            };
            (bounds, fill)
        }),
    ]
}
pub fn paint(painter: &Painter, rect: Rect, fraction: f32, track: Color32, fill: Color32) {
    let plan = paint_plan(rect, fraction, track, fill);
    capsule(painter, plan[0].0, plan[0].1);
    let (bounds, color) = plan[1];
    if color == Color32::TRANSPARENT || !bounds.is_positive() {
        return;
    }
    if rect.width() >= rect.height() && bounds.left() < rect.left() {
        let width = rect.width() * fraction.clamp(0.0, 1.0);
        let points = masked_lens_points(rect, width, painter.ctx().pixels_per_point());
        if points.len() >= 3 {
            painter.add(Shape::convex_polygon(points, color, Stroke::NONE));
        }
    } else {
        capsule(painter, bounds, color);
    }
}
#[derive(Clone, Copy, Debug)]
struct FillMotion {
    from: f32,
    target: f32,
    started: f64,
}
impl FillMotion {
    fn sample(self, now: f64) -> f32 {
        let t = crate::motion::ease_in_out(((now - self.started) / 0.38) as f32);
        egui::lerp(self.from..=self.target, t)
    }
}
pub fn animated_fraction(ui: &Ui, id: egui::Id, target: f32) -> f32 {
    let target = if target.is_finite() {
        target.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let now = ui.input(|i| i.time);
    let key = id.with("progress-ease");
    let mut state = ui
        .ctx()
        .data(|d| d.get_temp::<FillMotion>(key))
        .unwrap_or(FillMotion {
            from: 0.0,
            target,
            started: now,
        });
    if ui.style().animation_time <= 0.0 {
        state = FillMotion {
            from: target,
            target,
            started: now,
        };
    } else if (state.target - target).abs() > 0.00001 {
        state = FillMotion {
            from: state.sample(now),
            target,
            started: now,
        };
    }
    let shown = state.sample(now);
    if (shown - target).abs() > 0.00001 {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(16));
    }
    ui.ctx().data_mut(|d| d.insert_temp(key, state));
    shown
}

pub fn bar(
    ui: &mut Ui,
    fraction: f32,
    height: f32,
    track: Color32,
    fill: Color32,
    label: &str,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(
        vec2(ui.available_width().max(0.0), height.max(1.0)),
        Sense::hover(),
    );
    paint(ui.painter(), rect, fraction, track, fill);
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::ProgressIndicator, ui.is_enabled(), label)
    });
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zero_invalid_and_subpixel_progress_never_invent_a_dot() {
        let r = Rect::from_min_size(egui::Pos2::ZERO, vec2(100.0, 8.0));
        for v in [0.0, -0.1, f32::NAN, f32::INFINITY] {
            assert!(fill_rect(r, v).is_none());
        }
        let small = fill_rect(r, 0.001).unwrap();
        assert!((small.width() - 0.1).abs() < 0.0001);
        assert!((small.height() - (0.1_f32 * 15.9).sqrt()).abs() < 0.0001);
        assert_eq!(fill_rect(r, 2.0), Some(r));
    }
    #[test]
    fn capsules_use_half_height_at_all_thicknesses_and_dpi() {
        for h in [1.0, 3.0, 7.0, 8.0, 15.0, 24.0, 48.0] {
            let r = Rect::from_min_size(pos2(0.0, 0.0), vec2(300.0, h));
            assert_eq!(capsule_radius(r), h * 0.5);
            for fraction in [0.001, 0.05, 0.5, 0.99, 1.0] {
                let plan = paint_plan(r, fraction, Color32::GRAY, Color32::WHITE);
                let fill = if fraction == 1.0 {
                    plan[0].0
                } else {
                    plan[1].0
                };
                assert!(fill.width() <= r.width() + 0.001);
                assert!((fill.height() - h).abs() < 0.001);
                assert!((fill.center().y - r.center().y).abs() < 0.001);
                assert!((capsule_radius(fill) - fill.height() * 0.5).abs() < 0.001);
                for dpi in [1.0, 1.25, 2.0] {
                    let points = capsule_points(fill, dpi);
                    assert!(points.len() >= 16);
                    assert!(verify_capsule(fill, &points, dpi));
                    assert!(points.iter().all(|p| fill.expand(0.001).contains(*p)));
                    assert!(points.iter().any(|p| (p.y - fill.top()).abs() < 0.001));
                    assert!(points.iter().any(|p| (p.y - fill.bottom()).abs() < 0.001));
                }
            }
        }
    }
    #[test]
    fn sub_diameter_fill_is_intersection_of_two_fixed_circles() {
        for h in [1.0_f32, 3.0, 8.0, 15.0, 48.0] {
            let track = Rect::from_min_size(pos2(10.0, 20.0), vec2(300.0, h));
            let r = h * 0.5;
            for ratio in [0.001_f32, 0.01, 0.25, 0.5, 0.75, 0.999] {
                let d = ratio * h;
                let points = masked_lens_points(track, d, 1.25);
                let a = pos2(track.left() + r, track.center().y);
                let b = pos2(track.left() + d - r, track.center().y);
                assert!(points.len() >= 8);
                assert!(
                    points
                        .iter()
                        .all(|p| p.distance(a) <= r + 0.001 && p.distance(b) <= r + 0.001)
                );
                let lo = points.iter().map(|p| p.x).fold(f32::INFINITY, f32::min);
                let hi = points.iter().map(|p| p.x).fold(f32::NEG_INFINITY, f32::max);
                assert!((lo - track.left()).abs() < 0.001);
                assert!((hi - (track.left() + d)).abs() < 0.001);
                let plan = paint_plan(track, d / track.width(), Color32::GRAY, Color32::WHITE);
                assert!((plan[1].0.width() - h).abs() < 0.001);
                assert!((plan[1].0.right() - (track.left() + d)).abs() < 0.001);
            }
        }
    }

    #[test]
    fn rejects_square_and_under_rounded_box() {
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(160.0, 24.0));
        let square = [
            rect.left_top(),
            rect.right_top(),
            rect.right_bottom(),
            rect.left_bottom(),
        ];
        assert!(!verify_capsule(rect, &square, 1.0));
        let box_points = [
            pos2(3.0, 0.0),
            pos2(157.0, 0.0),
            pos2(160.0, 3.0),
            pos2(160.0, 21.0),
            pos2(157.0, 24.0),
            pos2(3.0, 24.0),
            pos2(0.0, 21.0),
            pos2(0.0, 3.0),
        ];
        assert!(!verify_capsule(rect, &box_points, 1.0));
        assert!(verify_capsule(rect, &capsule_points(rect, 2.0), 2.0));
    }
    #[test]
    fn full_value_paints_one_shape_and_zero_paints_track_only() {
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(100.0, 15.0));
        let track = Color32::GRAY;
        let fill = Color32::WHITE;
        let zero = paint_plan(rect, 0.0, track, fill);
        assert_eq!(zero[0], (rect, track));
        assert!(!zero[1].0.is_positive());
        let middle = paint_plan(rect, 0.5, track, fill);
        assert_eq!(middle[0], (rect, track));
        assert_eq!(middle[1].0.width(), 50.0);
        let full = paint_plan(rect, 1.0, track, fill);
        assert_eq!(full[0], (rect, fill));
        assert!(!full[1].0.is_positive());
    }
}

pub fn animated_bar(
    ui: &mut Ui,
    fraction: f32,
    height: f32,
    track: Color32,
    fill: Color32,
    label: &str,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(
        vec2(ui.available_width().max(0.0), height.max(1.0)),
        Sense::hover(),
    );
    let shown = animated_fraction(ui, response.id, fraction);
    paint(ui.painter(), rect, shown, track, fill);
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::ProgressIndicator, ui.is_enabled(), label)
    });
    response
}

fn clip_x(points: &[egui::Pos2], x: f32, keep_right: bool) -> Vec<egui::Pos2> {
    let inside = |p: egui::Pos2| if keep_right { p.x >= x } else { p.x <= x };
    let mut out = Vec::new();
    if points.is_empty() {
        return out;
    }
    let mut a = *points.last().unwrap();
    for &b in points {
        let ai = inside(a);
        let bi = inside(b);
        if ai != bi {
            let t = (x - a.x) / (b.x - a.x);
            out.push(pos2(x, a.y + (b.y - a.y) * t));
        }
        if bi {
            out.push(b);
        }
        a = b;
    }
    out
}

pub fn stacked(painter: &Painter, rect: Rect, track: Color32, segments: &[(f32, Color32)]) {
    if !rect.is_positive() {
        return;
    }
    let fraction = segments
        .iter()
        .filter_map(|(v, _)| v.is_finite().then_some(v.max(0.0)))
        .fold(0.0_f32, |sum, v| (sum + v).min(1.0));
    if fraction < 1.0 {
        capsule(painter, rect, track);
    }
    let Some(fill) = fill_rect(rect, fraction) else {
        return;
    };
    let dpi = painter.ctx().pixels_per_point();
    let width = rect.width() * fraction;
    let outline = if rect.width() >= rect.height() && width < rect.height() {
        masked_lens_points(rect, width, dpi)
    } else {
        capsule_points(fill, dpi)
    };
    let mut start = 0.0_f32;
    for &(value, color) in segments {
        if !value.is_finite() || value <= 0.0 {
            continue;
        }
        let end = (start + value).min(1.0);
        if end <= start {
            break;
        }
        let l = rect.left() + rect.width() * start;
        let r = rect.left() + rect.width() * end;
        let points = clip_x(&clip_x(&outline, l, true), r, false);
        if points.len() >= 3 && color != Color32::TRANSPARENT {
            painter.add(Shape::convex_polygon(points, color, Stroke::NONE));
        }
        start = end;
    }
}

pub fn stacked_animated(
    ui: &Ui,
    id: egui::Id,
    rect: Rect,
    track: Color32,
    segments: &[(f32, Color32)],
) {
    let displayed: Vec<_> = segments
        .iter()
        .enumerate()
        .map(|(i, (v, c))| (animated_fraction(ui, id.with(i), *v), *c))
        .collect();
    stacked(ui.painter(), rect, track, &displayed);
}
#[cfg(test)]
mod reporting_tests {
    use super::*;
    #[test]
    fn category_slices_preserve_outer_caps_and_small_lens() {
        let rect = Rect::from_min_size(pos2(10.0, 20.0), vec2(160.0, 16.0));
        for width in [2.0, 8.0, 16.0, 160.0] {
            let points = if width < 16.0 {
                masked_lens_points(rect, width, 1.25)
            } else {
                capsule_points(fill_rect(rect, width / 160.0).unwrap(), 1.25)
            };
            let middle = rect.left() + width * 0.5;
            let a = clip_x(&points, middle, false);
            let b = clip_x(&points, middle, true);
            assert!(a.iter().all(|p| p.x <= middle));
            assert!(b.iter().all(|p| p.x >= middle));
            assert!(a.iter().any(|p| (p.x - rect.left()).abs() < 0.01));
            assert!(b.iter().any(|p| (p.x - rect.left() - width).abs() < 0.01));
        }
    }
    #[test]
    fn fill_starts_empty_retargets_continuously_and_settles() {
        let m = FillMotion {
            from: 0.0,
            target: 0.8,
            started: 1.0,
        };
        assert_eq!(m.sample(1.0), 0.0);
        assert!((m.sample(1.19) - 0.4).abs() < 0.001);
        assert_eq!(m.sample(2.0), 0.8);
        let n = FillMotion {
            from: m.sample(1.1),
            target: 0.2,
            started: 1.1,
        };
        assert_eq!(n.sample(1.1), m.sample(1.1));
        assert_eq!(n.sample(2.0), 0.2);
    }
}
