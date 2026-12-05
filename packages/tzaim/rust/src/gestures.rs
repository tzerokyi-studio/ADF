use egui::{Color32, FontId, Id, Rect, Ui, pos2, vec2};

pub fn free_regions(base: Rect, occupied: &[Rect]) -> Vec<Rect> {
    let mut free = vec![base];
    for &block in occupied {
        let mut next = Vec::new();
        for r in free {
            let cut = r.intersect(block);
            if !cut.is_positive() {
                next.push(r);
                continue;
            }
            next.extend(
                [
                    Rect::from_min_max(r.min, pos2(r.right(), cut.top())),
                    Rect::from_min_max(pos2(r.left(), cut.bottom()), r.max),
                    Rect::from_min_max(pos2(r.left(), cut.top()), pos2(cut.left(), cut.bottom())),
                    Rect::from_min_max(pos2(cut.right(), cut.top()), pos2(r.right(), cut.bottom())),
                ]
                .into_iter()
                .filter(|part| part.is_positive()),
            );
        }
        free = next;
    }
    free.into_iter().filter(|r| r.is_positive()).collect()
}

pub fn paint_grip(painter: &egui::Painter, center: egui::Pos2, ink: Color32) {
    for dy in [-2.5, 2.5] {
        let r = Rect::from_center_size(center + vec2(0.0, dy), vec2(18.0, 2.5));
        painter.rect_filled(r, 1.25, ink);
    }
}

#[derive(Clone, Copy, Debug)]
pub struct DragGhost {
    offset: egui::Vec2,
    size: egui::Vec2,
    started: f64,
}
impl DragGhost {
    pub fn new(row: Rect, pointer: egui::Pos2, now: f64) -> Self {
        Self {
            offset: pointer - row.min,
            size: row.size(),
            started: now,
        }
    }
    pub fn paint(
        self,
        ui: &Ui,
        pointer: egui::Pos2,
        label: &str,
        fill: Color32,
        ink: Color32,
        radius: u8,
    ) {
        let now = ui.input(|i| i.time);
        let t = if ui.style().animation_time <= 0.0 {
            1.0
        } else {
            crate::motion::ease_in_out(((now - self.started) / 0.16) as f32)
        };
        if t < 1.0 {
            ui.ctx().request_repaint();
        }
        let bounds = Rect::from_min_size(pointer - self.offset, self.size);
        let rect = Rect::from_center_size(bounds.center(), bounds.size() * (1.0 + 0.025 * t));
        let painter = ui
            .ctx()
            .layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                Id::unique("tzaim-drag-ghost"),
            ))
            .with_clip_rect(ui.ctx().content_rect());
        painter.add(
            crate::elevation::shadow(crate::Theme::from_ui(ui), crate::elevation::Surface::Island)
                .as_shape(rect, radius),
        );
        painter.rect_filled(rect, radius, fill.gamma_multiply(0.94));
        let galley = painter.layout(
            label.to_owned(),
            FontId::proportional(crate::tokens::text::BODY),
            Color32::PLACEHOLDER,
            (rect.width() - 24.0).max(1.0),
        );
        painter.with_clip_rect(rect).galley(
            rect.left_center() + vec2(12.0, -galley.size().y * 0.5),
            galley,
            ink,
        );
    }
}

pub fn reject(ui: &Ui, id: Id) {
    let now = ui.input(|i| i.time);
    ui.ctx().data_mut(|d| d.insert_temp(id, now));
    ui.ctx().request_repaint();
}

pub fn rejection_sample(elapsed: f64, reduced: bool) -> (f32, f32) {
    if !elapsed.is_finite() {
        return (0.0, 0.0);
    }
    let t = (elapsed / 0.42).clamp(0.0, 1.0) as f32;
    let envelope = (1.0 - t).powi(2);
    let x = if reduced {
        0.0
    } else {
        5.0 * (t * std::f32::consts::TAU * 3.0).sin() * envelope
    };
    (x, envelope)
}

pub fn rejection(ui: &Ui, id: Id) -> (f32, f32) {
    rejection_with_motion(ui, id, false)
}

pub fn rejection_with_motion(ui: &Ui, id: Id, reduced_motion: bool) -> (f32, f32) {
    let Some(start) = ui.ctx().data(|d| d.get_temp::<f64>(id)) else {
        return (0.0, 0.0);
    };
    let elapsed = (ui.input(|i| i.time) - start).max(0.0);
    if elapsed >= 0.42 {
        ui.ctx().data_mut(|d| d.remove::<f64>(id));
        return (0.0, 0.0);
    }
    ui.ctx().request_repaint();
    rejection_sample(elapsed, reduced_motion || ui.style().animation_time <= 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_drag_region_intersects_a_control() {
        let base = Rect::from_min_size(pos2(0.0, 0.0), vec2(400.0, 60.0));
        let block = Rect::from_min_size(pos2(10.0, 10.0), vec2(36.0, 36.0));
        let free = free_regions(base, &[block]);
        assert!(free.iter().all(|r| !r.intersect(block).is_positive()));
        assert!(
            (free.iter().map(|r| r.area()).sum::<f32>() + block.area() - base.area()).abs() < 0.01
        );
    }
    #[test]
    fn rejection_can_be_triggered_during_a_real_frame() {
        let ctx = egui::Context::default();
        let id = Id::unique("rejection-lock-regression");
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            reject(ui, id);
            assert!(rejection(ui, id).1 > 0.0);
            assert_eq!(rejection_with_motion(ui, id, true).0, 0.0);
        });
        output.textures_delta.clear();
    }
    #[test]
    fn rejection_is_finite_and_accessible() {
        assert_eq!(rejection_sample(0.0, false), (0.0, 1.0));
        assert_eq!(rejection_sample(0.42, false), (0.0, 0.0));
        assert_eq!(rejection_sample(0.1, true).0, 0.0);
        assert_eq!(rejection_sample(f64::NAN, false), (0.0, 0.0));
        assert!(rejection_sample(0.05, false).0.abs() > 0.1);
    }
}

#[derive(Clone, Copy, Debug)]
struct GapMotion {
    from: f32,
    target: f32,
    started: f64,
}
impl GapMotion {
    fn sample(self, now: f64) -> f32 {
        egui::lerp(
            self.from..=self.target,
            crate::motion::ease_in_out(((now - self.started) / 0.18) as f32),
        )
    }
}
pub fn insertion_gap(ui: &Ui, id: Id, target: f32) -> f32 {
    let target = if target.is_finite() {
        target.max(0.0)
    } else {
        0.0
    };
    let now = ui.input(|i| i.time);
    let key = id.with("insertion-gap");
    let mut m = ui
        .ctx()
        .data(|d| d.get_temp::<GapMotion>(key))
        .unwrap_or(GapMotion {
            from: 0.0,
            target: 0.0,
            started: now,
        });
    if ui.style().animation_time <= 0.0 {
        m = GapMotion {
            from: target,
            target,
            started: now,
        };
    } else if m.target != target {
        m = GapMotion {
            from: m.sample(now),
            target,
            started: now,
        };
    }
    let value = m.sample(now);
    if (value - target).abs() > 0.01 {
        ui.ctx().request_repaint();
    }
    ui.ctx().data_mut(|d| d.insert_temp(key, m));
    value
}
impl DragGhost {
    pub fn height(&self) -> f32 {
        self.size.y
    }
}
#[cfg(test)]
mod gap_tests {
    use super::*;
    #[test]
    fn insertion_gap_reverses_without_jumping() {
        let a = GapMotion {
            from: 0.0,
            target: 64.0,
            started: 1.0,
        };
        let mid = a.sample(1.09);
        assert!((mid - 32.0).abs() < 0.001);
        let b = GapMotion {
            from: mid,
            target: 0.0,
            started: 1.09,
        };
        assert_eq!(b.sample(1.09), mid);
        assert_eq!(b.sample(1.5), 0.0);
    }
}

pub fn drag_scroll_offset(
    viewport: std::ops::Range<f64>,
    pointer: Option<f64>,
    offset: f64,
    content_extent: f64,
    elapsed: f64,
) -> Option<f64> {
    let span = viewport.end - viewport.start;
    if !span.is_finite()
        || span <= 0.0
        || !offset.is_finite()
        || !content_extent.is_finite()
        || content_extent < 0.0
        || !elapsed.is_finite()
        || elapsed < 0.0
    {
        return None;
    }
    let max_offset = (content_extent - span).max(0.0);
    let offset = offset.clamp(0.0, max_offset);
    let Some(pointer) = pointer else {
        return Some(offset);
    };
    if !pointer.is_finite() {
        return None;
    }
    let zone = 16.0_f64.min(span * 0.5);
    let near_start = viewport.start + zone;
    let near_end = viewport.end - zone;
    let penetration = if pointer < near_start {
        pointer - near_start
    } else if pointer > near_end {
        pointer - near_end
    } else {
        return Some(offset);
    };
    let speed = penetration.signum() * (720.0 + 3120.0 * (penetration.abs() / 96.0).min(1.0));
    Some((offset + speed * elapsed.min(0.05)).clamp(0.0, max_offset))
}

pub fn drag_scroll_frame(
    ui: &Ui,
    viewport: std::ops::Range<f64>,
    pointer: Option<f64>,
    offset: f64,
    content_extent: f64,
) -> Option<f64> {
    let elapsed = ui.input(|input| f64::from(input.stable_dt));
    let next = drag_scroll_offset(viewport, pointer, offset, content_extent, elapsed)?;
    if next != offset && pointer.is_some() {
        ui.ctx().request_repaint();
    }
    Some(next)
}

#[cfg(test)]
mod drag_scroll_tests {
    use super::*;

    #[test]
    fn symmetric_edge_velocity_stops_in_center_or_on_release() {
        let top = drag_scroll_offset(100.0..200.0, Some(80.0), 500.0, 1000.0, 0.016).unwrap();
        let bottom = drag_scroll_offset(100.0..200.0, Some(220.0), 500.0, 1000.0, 0.016).unwrap();
        assert!(top < 500.0 && bottom > 500.0);
        assert!((top + bottom - 1000.0).abs() < 0.001);
        assert_eq!(
            drag_scroll_offset(100.0..200.0, Some(150.0), 500.0, 1000.0, 0.016),
            Some(500.0)
        );
        assert_eq!(
            drag_scroll_offset(100.0..200.0, None, 500.0, 1000.0, 0.016),
            Some(500.0)
        );
        assert_eq!(
            drag_scroll_offset(100.0..200.0, Some(500.0), 899.0, 1000.0, 0.016),
            Some(900.0)
        );
        assert_eq!(
            drag_scroll_offset(100.0..200.0, Some(f64::NAN), 500.0, 1000.0, 0.016),
            None
        );
    }
}
