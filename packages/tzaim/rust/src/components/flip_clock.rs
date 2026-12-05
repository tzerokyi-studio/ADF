use egui::{Color32, CornerRadius, FontId, Id, Rect, Sense, Stroke, Ui, pos2, vec2};
use std::{ops::RangeInclusive, sync::Arc, time::Duration};

const FLIP_SECONDS: f64 = 0.30;
const PLACES: [u64; 6] = [36_000, 3_600, 600, 60, 10, 1];

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub face: Color32,
    pub seam: Color32,
    pub ink: Color32,
    pub colon: Color32,
    pub focus: Color32,
}
#[derive(Clone, Copy, Debug)]
pub struct Labels<'a> {
    pub increment: &'a str,
    pub decrement: &'a str,
    pub digits: [&'a str; 6],
}

#[derive(Clone, Copy, Debug)]
pub struct Clock<'a> {
    pub id: Id,
    pub seconds: u64,
    pub editable: bool,
    pub bounds: (u64, u64),
    pub digit_width: f32,
    pub reduced_motion: bool,
    pub palette: Palette,
    pub labels: Labels<'a>,
}

pub fn digits(seconds: u64) -> [u8; 6] {
    let seconds = seconds.min(359_999);
    let h = seconds / 3600;
    let m = (seconds / 60) % 60;
    let s = seconds % 60;
    [
        (h / 10) as u8,
        (h % 10) as u8,
        (m / 10) as u8,
        (m % 10) as u8,
        (s / 10) as u8,
        (s % 10) as u8,
    ]
}

const RADICES: [u8; 6] = [10, 10, 6, 10, 6, 10];

pub fn adjust(
    seconds: u64,
    index: usize,
    increase: bool,
    bounds: RangeInclusive<u64>,
) -> Option<u64> {
    let place = *PLACES.get(index)?;
    let radix = RADICES[index];
    if bounds.is_empty() || seconds > 359_999 {
        return None;
    }
    let current = digits(seconds)[index];
    let base = seconds - u64::from(current) * place;
    for offset in 1..radix {
        let digit = if increase {
            (current + offset) % radix
        } else {
            (current + radix - offset) % radix
        };
        let candidate = base + u64::from(digit) * place;
        if bounds.contains(&candidate) {
            return Some(candidate);
        }
    }
    None
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Direction {
    Up,
    Down,
}
impl Direction {
    fn from_increase(increase: bool) -> Self {
        if increase { Self::Up } else { Self::Down }
    }
    fn outgoing_top(self) -> bool {
        self == Self::Down
    }
    fn moving_top(self, phase: f32) -> bool {
        if phase < 0.5 {
            self.outgoing_top()
        } else {
            !self.outgoing_top()
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct PendingEdit {
    from: u64,
    to: u64,
    direction: Direction,
}

fn transition_direction(previous: u64, current: u64, pending: Option<PendingEdit>) -> Direction {
    if let Some(edit) = pending
        && edit.from == previous
        && edit.to == current
    {
        return edit.direction;
    }
    Direction::from_increase(current > previous)
}

#[derive(Clone, Copy, Debug)]
struct Flip {
    from: u8,
    to: u8,
    started: f64,
    direction: Direction,
}
impl Flip {
    fn new(digit: u8, now: f64) -> Self {
        Self {
            from: digit,
            to: digit,
            started: now,
            direction: Direction::Down,
        }
    }
    fn fraction(self, now: f64) -> f32 {
        if self.from == self.to {
            1.0
        } else {
            ((now - self.started) / FLIP_SECONDS).clamp(0.0, 1.0) as f32
        }
    }
    fn update(&mut self, digit: u8, now: f64, motion: bool, direction: Direction) {
        if !motion {
            *self = Self::new(digit, now);
        } else if self.to != digit {
            let visible = if self.fraction(now) < 0.5 {
                self.from
            } else {
                self.to
            };
            *self = Self {
                from: visible,
                to: digit,
                started: now,
                direction,
            };
        }
    }
}

fn projected_height(phase: f32) -> f32 {
    (phase.clamp(0.0, 1.0) * std::f32::consts::FRAC_PI_2)
        .cos()
        .max(0.0)
}
fn rounded(radius: u8, top: bool) -> CornerRadius {
    if top {
        CornerRadius {
            nw: radius,
            ne: radius,
            sw: 0,
            se: 0,
        }
    } else {
        CornerRadius {
            nw: 0,
            ne: 0,
            sw: radius,
            se: radius,
        }
    }
}
fn half(rect: Rect, top: bool) -> Rect {
    if top {
        Rect::from_min_max(rect.min, pos2(rect.right(), rect.center().y))
    } else {
        Rect::from_min_max(pos2(rect.left(), rect.center().y), rect.max)
    }
}
fn digit_galley(ui: &Ui, digit: u8, rect: Rect, ink: Color32) -> Arc<egui::Galley> {
    ui.painter().layout_no_wrap(
        digit.to_string(),
        FontId::monospace(rect.width() * 0.90),
        ink,
    )
}

fn leaf(
    ui: &Ui,
    rect: Rect,
    top: bool,
    scale: f32,
    galley: &Arc<egui::Galley>,
    palette: Palette,
    shade: f32,
) {
    if scale <= 0.001 {
        return;
    }
    let hinge = rect.center().y;
    let project = |y: f32| hinge + (y - hinge) * scale;
    let source = half(rect, top);
    let dest = Rect::from_min_max(
        pos2(source.left(), project(source.top())),
        pos2(source.right(), project(source.bottom())),
    );
    let painter = ui.painter().with_clip_rect(ui.clip_rect().intersect(dest));
    let radius = (rect.width() * 0.12).min(dest.height()) as u8;
    let fill = crate::theme::mix_ink(palette.face, palette.seam, shade);
    painter.rect_filled(dest, rounded(radius, top), fill);
    let origin = rect.center() - galley.size() * 0.5;
    if scale >= 0.999 {
        painter.galley(origin, galley.clone(), palette.ink);
    } else {
        let shape = egui::Shape::galley(origin, galley.clone(), palette.ink);
        let primitives = ui.ctx().tessellate(
            vec![egui::epaint::ClippedShape {
                clip_rect: Rect::EVERYTHING,
                shape,
                transform_after_tessellation: Default::default(),
            }],
            ui.ctx().pixels_per_point(),
        );
        for primitive in primitives {
            if let egui::epaint::Primitive::Mesh(mut mesh) = primitive.primitive {
                for vertex in &mut mesh.vertices {
                    vertex.pos.y = project(vertex.pos.y);
                }
                painter.add(egui::Shape::mesh(mesh));
            }
        }
    }
}
fn paint_digit(ui: &Ui, rect: Rect, flip: Flip, phase: f32, hover: [f32; 2], palette: Palette) {
    let painter = ui.painter();
    let radius = (rect.width() * 0.12).max(1.0) as u8;
    for (offset, alpha) in [(0.07, 18), (0.035, 35)] {
        painter.rect_filled(
            rect.translate(vec2(0.0, rect.width() * offset)),
            radius,
            Color32::from_black_alpha(alpha),
        );
    }
    painter.rect_filled(rect, radius, palette.seam);
    let new = digit_galley(ui, flip.to, rect, palette.ink);
    if phase < 1.0 {
        let old = digit_galley(ui, flip.from, rect, palette.ink);
        let outgoing = flip.direction.outgoing_top();
        let shade = |top: bool| if top { 0.08 } else { 0.0 };
        leaf(ui, rect, outgoing, 1.0, &new, palette, shade(outgoing));
        leaf(ui, rect, !outgoing, 1.0, &old, palette, shade(!outgoing));
        let moving_top = flip.direction.moving_top(phase);
        let (scale, face) = if phase < 0.5 {
            (projected_height(phase * 2.0), &old)
        } else {
            (projected_height((1.0 - phase) * 2.0), &new)
        };
        leaf(
            ui,
            rect,
            moving_top,
            scale,
            face,
            palette,
            shade(moving_top) + (1.0 - scale) * 0.26,
        );
    } else {
        leaf(
            ui,
            rect,
            true,
            1.0 - hover[0] * 0.085,
            &new,
            palette,
            0.08 + hover[0] * 0.10,
        );
        leaf(
            ui,
            rect,
            false,
            1.0 - hover[1] * 0.085,
            &new,
            palette,
            hover[1] * 0.10,
        );
    }
    let y = rect.center().y;
    let inset = rect.width() * 0.04;
    painter.line_segment(
        [pos2(rect.left() + inset, y), pos2(rect.right() - inset, y)],
        Stroke::new(1.0, palette.seam),
    );
    painter.line_segment(
        [
            pos2(rect.left() + inset, y + 1.0),
            pos2(rect.right() - inset, y + 1.0),
        ],
        Stroke::new(0.5, Color32::from_white_alpha(24)),
    );
}

impl Clock<'_> {
    pub fn show(self, ui: &mut Ui) -> Option<u64> {
        self.show_scaled(ui, 1.0, false, false).0
    }

    pub fn show_with_feedback(self, ui: &mut Ui) -> (Option<u64>, bool) {
        self.show_scaled(ui, 1.0, false, true)
    }

    pub fn show_compact_with_feedback(self, ui: &mut Ui) -> (Option<u64>, bool) {
        self.show_scaled(ui, 0.64, false, true)
    }

    pub fn show_stacked_with_feedback(self, ui: &mut Ui) -> (Option<u64>, bool) {
        self.show_scaled(ui, 0.64, true, true)
    }

    fn show_scaled(
        self,
        ui: &mut Ui,
        seconds_scale: f32,
        stacked: bool,
        feedback: bool,
    ) -> (Option<u64>, bool) {
        let available = ui.available_width().max(0.0);
        let units = if stacked {
            4.78
        } else {
            5.47 + 2.0 * seconds_scale
        };
        let usable = if feedback {
            (available - 8.0).max(0.0)
        } else {
            available
        };
        let width = (usable / units).min(self.digit_width).max(0.0);
        if width < 1.0 {
            return (None, false);
        }
        let height = width * 1.48;
        let gap = width * 0.09;
        let colon = width * 0.42;
        let total = if stacked {
            width * 4.0 + colon + gap * 4.0
        } else {
            width * (4.0 + 2.0 * seconds_scale) + colon * 2.0 + gap * 7.0
        };
        let second_top = height + width * 0.20;
        let lane_height = if stacked {
            second_top + height * seconds_scale + width * 0.09
        } else {
            height + width * 0.09
        };
        let (lane, _) = ui.allocate_exact_size(vec2(available, lane_height), Sense::hover());
        let mut x = lane.center().x - total * 0.5;
        let now = ui.input(|i| i.time);
        let motion = !self.reduced_motion && ui.style().animation_time > 0.0;
        let previous_id = self.id.with("previous-duration");
        let pending_id = self.id.with("pending-edit");
        let previous = ui
            .ctx()
            .data(|d| d.get_temp::<u64>(previous_id))
            .unwrap_or(self.seconds);
        let pending = ui.ctx().data(|d| d.get_temp::<PendingEdit>(pending_id));
        let direction = transition_direction(previous, self.seconds, pending);
        ui.ctx().data_mut(|d| {
            d.insert_temp(previous_id, self.seconds);
            d.remove::<PendingEdit>(pending_id);
        });
        let mut requested = None;
        let mut rejected = false;
        let reject_id = self.id.with("rejection");
        let (shake, flash) = if feedback {
            crate::gestures::rejection_with_motion(ui, reject_id, !motion)
        } else {
            (0.0, 0.0)
        };
        let mut palette = self.palette;
        if flash > 0.0 {
            palette.face =
                crate::theme::mix_ink(palette.face, Color32::from_rgb(167, 49, 49), flash * 0.8);
        }
        let ds = digits(self.seconds);
        for (index, digit) in ds.into_iter().enumerate() {
            if stacked && index == 4 {
                x = lane.center().x - (width * seconds_scale * 2.0 + gap) * 0.5;
            }
            if index == 2 || (index == 4 && !stacked) {
                let c = pos2(x + colon * 0.5, lane.top() + height * 0.5);
                for offset in [-0.16, 0.16] {
                    ui.painter().circle_filled(
                        c + vec2(0.0, width * offset),
                        (width * 0.073).max(0.5),
                        self.palette.colon,
                    );
                }
                x += colon + gap;
            }
            let scale = if index >= 4 { seconds_scale } else { 1.0 };
            let y = if stacked && index >= 4 {
                lane.top() + second_top
            } else {
                lane.top() + height * (1.0 - scale) * 0.5
            };
            let rect = Rect::from_min_size(pos2(x, y), vec2(width * scale, height * scale));
            x += width * scale + gap;
            if !ui.is_rect_visible(rect) {
                continue;
            }
            let id = self.id.with(index);
            let mut hover = [0.0; 2];
            let mut focus = None;
            if (self.editable || feedback) && ui.is_enabled() {
                for (side, top) in [true, false].into_iter().enumerate() {
                    let hit = half(rect, top);
                    let next = adjust(self.seconds, index, top, self.bounds.0..=self.bounds.1)
                        .filter(|_| self.editable);
                    if next.is_none() && !feedback {
                        continue;
                    }
                    let response = ui
                        .interact(hit, id.with(side), Sense::click())
                        .on_hover_cursor(egui::CursorIcon::PointingHand);
                    let label = format!(
                        "{} {}",
                        if top {
                            self.labels.increment
                        } else {
                            self.labels.decrement
                        },
                        self.labels.digits[index]
                    );
                    response.widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::Role::Button,
                            ui.is_enabled(),
                            label.as_str(),
                        )
                    });
                    hover[side] = crate::theme::state_progress(
                        ui,
                        id.with(("hover", side)),
                        response.hovered() || response.has_focus(),
                        !motion,
                    );
                    if response.clicked() {
                        if let Some(next) = next {
                            requested = Some((next, Direction::from_increase(top)));
                        } else if feedback {
                            rejected = true;
                        }
                    }
                    if response.has_focus() {
                        focus = Some(hit);
                        for (key, up) in [(egui::Key::ArrowUp, true), (egui::Key::ArrowDown, false)]
                        {
                            if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, key)) {
                                if let Some(next) =
                                    adjust(self.seconds, index, up, self.bounds.0..=self.bounds.1)
                                        .filter(|_| self.editable)
                                {
                                    requested = Some((next, Direction::from_increase(up)));
                                } else if feedback {
                                    rejected = true;
                                }
                            }
                        }
                    }
                }
            }
            let mut flip = ui
                .ctx()
                .data(|d| d.get_temp::<Flip>(id))
                .unwrap_or_else(|| Flip::new(digit, now));
            flip.update(digit, now, motion, direction);
            let phase = flip.fraction(now);
            if phase < 1.0 {
                ui.ctx().request_repaint_after(Duration::from_millis(16));
            }
            ui.ctx().data_mut(|d| d.insert_temp(id, flip));
            paint_digit(
                ui,
                rect.translate(vec2(shake, 0.0)),
                flip,
                phase,
                hover,
                palette,
            );
            if let Some(hit) = focus {
                ui.painter().rect_stroke(
                    hit.shrink(1.0),
                    rounded(
                        (rect.width() * 0.12) as u8,
                        hit.center().y < rect.center().y,
                    ),
                    Stroke::new(1.0, self.palette.focus),
                    egui::StrokeKind::Inside,
                );
            }
        }
        if let Some((next, direction)) = requested {
            ui.ctx().data_mut(|d| {
                d.insert_temp(
                    pending_id,
                    PendingEdit {
                        from: self.seconds,
                        to: next,
                        direction,
                    },
                )
            });
            ui.ctx().request_repaint();
        }
        if rejected {
            crate::gestures::reject(ui, reject_id);
        }
        (requested.map(|(next, _)| next), rejected)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn places_cycle_without_carry_and_skip_invalid_bounds() {
        assert_eq!(digits(3599), [0, 0, 5, 9, 5, 9]);
        assert_eq!(digits(3600), [0, 1, 0, 0, 0, 0]);
        assert_eq!(adjust(25 * 60, 2, true, 60..=21600), Some(35 * 60));
        assert_eq!(adjust(25 * 60, 3, false, 60..=21600), Some(24 * 60));
        assert_eq!(adjust(25 * 60, 5, true, 60..=21600), Some(1501));
        assert_eq!(adjust(60, 5, false, 60..=21600), Some(69));
        assert_eq!(adjust(21600, 3, true, 60..=21600), None);
        assert_eq!(adjust(69, 5, true, 60..=21600), Some(60));
        assert_eq!(adjust(1200, 3, false, 60..=21600), Some(1740));
        assert_eq!(adjust(1200, 4, false, 60..=21600), Some(1250));
        assert_eq!(adjust(1250, 4, true, 60..=21600), Some(1200));
        assert_eq!(adjust(60, 3, false, 60..=21600), Some(540));
        assert_eq!(adjust(0, 5, false, 0..=359999), Some(9));
        assert_eq!(adjust(0, 4, false, 0..=359999), Some(50));
        assert_eq!(adjust(0, 0, false, 0..=359999), Some(324000));
    }
    #[test]
    fn explicit_wrap_direction_and_mirrored_hinge() {
        for (from, to, direction) in [(60, 69, Direction::Down), (69, 60, Direction::Up)] {
            assert_eq!(
                transition_direction(
                    from,
                    to,
                    Some(PendingEdit {
                        from,
                        to,
                        direction
                    })
                ),
                direction
            );
        }
        assert_eq!(transition_direction(60, 59, None), Direction::Down);
        assert_eq!(transition_direction(59, 60, None), Direction::Up);
        assert!(!Direction::Up.moving_top(0.25));
        assert!(Direction::Up.moving_top(0.75));
        assert!(Direction::Down.moving_top(0.25));
        assert!(!Direction::Down.moving_top(0.75));
        let mut f = Flip::new(0, 0.0);
        f.update(9, 1.0, true, Direction::Down);
        assert_eq!(f.direction, Direction::Down);
        f.update(0, 1.2, true, Direction::Up);
        assert_eq!(f.direction, Direction::Up);
    }
    #[test]
    fn fold_is_bounded_interruptible_and_respects_reduced_motion() {
        let mut f = Flip::new(9, 0.0);
        f.update(8, 1.0, true, Direction::Down);
        assert_eq!(f.fraction(1.0), 0.0);
        assert!((f.fraction(1.15) - 0.5).abs() < 0.001);
        assert_eq!(f.fraction(2.0), 1.0);
        f.update(7, 2.0, true, Direction::Down);
        f.update(6, 2.05, true, Direction::Down);
        assert_eq!(f.to, 6);
        f.update(5, 2.06, false, Direction::Down);
        assert_eq!(f.fraction(2.06), 1.0);
        assert!(projected_height(1.0) < 0.001);
        assert_eq!(projected_height(0.0), 1.0);
    }
}
