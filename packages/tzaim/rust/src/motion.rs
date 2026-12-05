use crate::tokens::{SELECTION_SECONDS, TAP_SECONDS};
use egui::Id;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Bounds {
    pub x: f32,
    pub width: f32,
}

impl Bounds {
    fn between(self, end: Self, t: f32) -> Self {
        Self {
            x: self.x + (end.x - self.x) * t,
            width: self.width + (end.width - self.width) * t,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct RailMotion {
    key: Id,
    start: Bounds,
    end: Bounds,
    started: f64,
}

impl RailMotion {
    pub fn new(key: Id, goal: Bounds, now: f64) -> Self {
        Self {
            key,
            start: goal,
            end: goal,
            started: now,
        }
    }

    pub fn sample(self, now: f64) -> Bounds {
        let phase = ((now - self.started) / SELECTION_SECONDS).clamp(0.0, 1.0) as f32;
        let eased = ease_in_out(phase);
        self.start.between(self.end, eased)
    }

    pub fn update(&mut self, key: Id, goal: Bounds, now: f64, animate: bool) {
        if !animate || (key == self.key && goal != self.end) {
            *self = Self::new(key, goal, now);
        } else if key != self.key {
            *self = Self {
                key,
                start: self.sample(now),
                end: goal,
                started: now,
            };
        }
    }

    pub fn active(self, now: f64) -> bool {
        self.start != self.end && now - self.started < SELECTION_SECONDS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEFT: Bounds = Bounds {
        x: 2.0,
        width: 30.0,
    };
    const RIGHT: Bounds = Bounds {
        x: 74.0,
        width: 82.0,
    };

    #[test]
    fn interpolates_both_dimensions_and_finishes() {
        let mut motion = RailMotion::new(Id::unique("a"), LEFT, 1.0);
        motion.update(Id::unique("b"), RIGHT, 1.0, true);
        let mid = motion.sample(1.055);
        assert!((mid.x - 38.0).abs() < 0.001);
        assert!((mid.width - 56.0).abs() < 0.001);
        assert_eq!(motion.sample(1.111), RIGHT);
        assert!(!motion.active(1.111));
    }

    #[test]
    fn reversal_has_no_discontinuity() {
        let a = Id::unique("a");
        let mut motion = RailMotion::new(a, LEFT, 0.0);
        motion.update(Id::unique("b"), RIGHT, 0.0, true);
        let before = motion.sample(0.036);
        motion.update(a, LEFT, 0.036, true);
        assert_eq!(before, motion.sample(0.036));
        assert_eq!(motion.sample(0.147), LEFT);
    }

    #[test]
    fn resize_and_reduced_motion_snap() {
        let a = Id::unique("a");
        let mut motion = RailMotion::new(a, LEFT, 0.0);
        motion.update(a, RIGHT, 0.05, true);
        assert_eq!(motion.sample(0.05), RIGHT);
        motion.update(Id::unique("b"), LEFT, 0.06, false);
        assert_eq!(motion.sample(0.06), LEFT);
        assert!(!motion.active(0.06));
    }
}

#[derive(Debug, Clone, Copy)]
pub struct TapMotion {
    pub scale: f32,
    pub accent: f32,
}

fn out_cubic(value: f32) -> f32 {
    1.0 - (1.0 - value.clamp(0.0, 1.0)).powi(3)
}

pub fn ease_in_out(progress: f32) -> f32 {
    let t = progress.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn tap_motion(elapsed: f32) -> TapMotion {
    if !elapsed.is_finite() || !(0.0..TAP_SECONDS).contains(&elapsed) {
        return TapMotion {
            scale: 1.0,
            accent: 0.0,
        };
    }
    let scale = if elapsed < 0.105 {
        0.87 + 0.175 * out_cubic(elapsed / 0.105)
    } else {
        1.045 - 0.045 * out_cubic((elapsed - 0.105) / (TAP_SECONDS - 0.105))
    };
    TapMotion {
        scale,
        accent: (1.0 - elapsed / TAP_SECONDS).powi(2),
    }
}

pub fn held_scale(progress: f32) -> f32 {
    let t = progress.clamp(0.0, 1.0);
    1.0 - 0.15 * t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tap_tests {
    use super::*;
    #[test]
    fn tap_and_hold_have_original_endpoints() {
        let start = tap_motion(0.0);
        let peak = tap_motion(0.105);
        let end = tap_motion(TAP_SECONDS);
        assert!((start.scale - 0.87).abs() < 0.001);
        assert!((peak.scale - 1.045).abs() < 0.001);
        assert_eq!(end.scale, 1.0);
        assert_eq!(end.accent, 0.0);
        assert_eq!(start.accent, 1.0);
        assert_eq!(tap_motion(f32::NAN).scale, 1.0);
        assert!(tap_motion(0.2).accent < tap_motion(0.05).accent);
        assert_eq!(held_scale(0.0), 1.0);
        assert!((held_scale(1.0) - 0.85).abs() < 0.0001);
        assert!(held_scale(0.2) > held_scale(0.7));
        assert_eq!(held_scale(-1.0), 1.0);
        assert_eq!(ease_in_out(0.0), 0.0);
        assert_eq!(ease_in_out(0.5), 0.5);
        assert_eq!(ease_in_out(1.0), 1.0);
        assert!(ease_in_out(0.1) < 0.1 && ease_in_out(0.9) > 0.9);
    }
}

#[derive(Clone, Copy, Debug)]
struct HoverLift {
    hovered: bool,
    from: f32,
    started: f64,
}
impl HoverLift {
    fn sample(self, now: f64) -> f32 {
        let duration = if self.hovered { 0.23 } else { 0.13 };
        let t = ((now - self.started) / duration).clamp(0.0, 1.0) as f32;
        if self.hovered {
            if t < 0.45 {
                self.from + (1.15 - self.from) * out_cubic(t / 0.45)
            } else {
                1.15 - (1.15 - 1.07) * ease_in_out((t - 0.45) / 0.55)
            }
        } else {
            self.from + (1.0 - self.from) * ease_in_out(t)
        }
    }
}
pub fn hover_lift(ui: &egui::Ui, id: Id, hovered: bool) -> f32 {
    if ui.style().animation_time <= 0.0 {
        ui.ctx().data_mut(|d| d.remove::<HoverLift>(id));
        return if hovered { 1.07 } else { 1.0 };
    }
    let now = ui.input(|i| i.time);
    let mut state = ui
        .ctx()
        .data(|d| d.get_temp::<HoverLift>(id))
        .unwrap_or(HoverLift {
            hovered: false,
            from: 1.0,
            started: now,
        });
    if state.hovered != hovered {
        state = HoverLift {
            hovered,
            from: state.sample(now),
            started: now,
        };
    }
    let scale = state.sample(now);
    if now - state.started < if hovered { 0.23 } else { 0.13 } {
        ui.ctx().request_repaint();
    }
    ui.ctx().data_mut(|d| d.insert_temp(id, state));
    scale
}
#[cfg(test)]
mod hover_tests {
    use super::*;
    #[test]
    fn lift_peaks_and_settles_then_reverses_without_jump() {
        let a = HoverLift {
            hovered: true,
            from: 1.0,
            started: 0.0,
        };
        assert_eq!(a.sample(0.0), 1.0);
        assert!(a.sample(0.1035) > 1.14);
        assert!((a.sample(1.0) - 1.07).abs() < 0.0001);
        let b = HoverLift {
            hovered: false,
            from: a.sample(0.08),
            started: 0.08,
        };
        assert_eq!(b.sample(0.08), a.sample(0.08));
        assert_eq!(b.sample(0.3), 1.0);
    }
}

pub const SIDEBAR_REVEAL_SECONDS: f64 = 0.20;

#[derive(Clone, Copy, Debug)]
pub struct SlideSidebar {
    open: bool,
    from: f32,
    started: f64,
}

impl Default for SlideSidebar {
    fn default() -> Self {
        Self {
            open: true,
            from: 1.0,
            started: 0.0,
        }
    }
}

impl SlideSidebar {
    pub fn sample(self, now: f64) -> f32 {
        let target = if self.open { 1.0 } else { 0.0 };
        let t = ((now - self.started) / SIDEBAR_REVEAL_SECONDS).clamp(0.0, 1.0) as f32;
        self.from + (target - self.from) * ease_in_out(t)
    }

    pub fn update(&mut self, open: bool, now: f64, animate: bool) -> f32 {
        if !animate {
            *self = Self {
                open,
                from: if open { 1.0 } else { 0.0 },
                started: now,
            };
        } else if self.open != open {
            *self = Self {
                open,
                from: self.sample(now),
                started: now,
            };
        }
        self.sample(now)
    }

    pub fn active(self, now: f64) -> bool {
        self.from != if self.open { 1.0 } else { 0.0 }
            && now - self.started < SIDEBAR_REVEAL_SECONDS
    }

    pub fn visible_width(full: f32, rail: f32, phase: f32) -> f32 {
        let rail = rail.clamp(0.0, full.max(0.0));
        rail + (full.max(rail) - rail) * phase.clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod sidebar_motion_tests {
    use super::*;
    #[test]
    fn disclosure_reverses_continuously_and_stops() {
        let mut slide = SlideSidebar::default();
        assert_eq!(slide.update(false, 1.0, true), 1.0);
        let mid = slide.sample(1.1);
        assert!((mid - 0.5).abs() < 0.0001);
        assert_eq!(slide.update(true, 1.1, true), mid);
        assert_eq!(slide.sample(1.31), 1.0);
        assert!(!slide.active(1.31));
        assert_eq!(slide.update(false, 2.0, false), 0.0);
        assert!(!slide.active(2.0));
    }

    #[test]
    fn disclosure_width_is_bounded_at_every_phase() {
        for full in [120.0, 220.0, 360.0] {
            assert_eq!(SlideSidebar::visible_width(full, 38.0, 0.0), 38.0);
            assert_eq!(SlideSidebar::visible_width(full, 38.0, 1.0), full);
            assert_eq!(
                SlideSidebar::visible_width(full, 38.0, 0.5),
                (full + 38.0) * 0.5
            );
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SegmentEase {
    #[default]
    Linear,
    Smooth,
    Hold,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScalarKeyframe {
    pub at: f32,
    pub value: f32,
    pub ease: SegmentEase,
}

#[derive(Clone, Debug)]
pub struct ScalarTrack {
    frames: Vec<ScalarKeyframe>,
}

impl ScalarTrack {
    pub fn new(frames: Vec<ScalarKeyframe>) -> Option<Self> {
        if frames.len() < 2
            || frames.first()?.at != 0.0
            || frames.last()?.at != 1.0
            || frames
                .iter()
                .any(|f| !f.at.is_finite() || !f.value.is_finite() || !(0.0..=1.0).contains(&f.at))
            || frames.windows(2).any(|pair| pair[0].at > pair[1].at)
        {
            return None;
        }
        Some(Self { frames })
    }

    pub fn sample(&self, progress: f32, reduced_motion: bool) -> Option<f32> {
        if !progress.is_finite() {
            return None;
        }
        let p = if reduced_motion {
            1.0
        } else {
            progress.clamp(0.0, 1.0)
        };
        let past = self.frames.partition_point(|f| f.at <= p);
        let from = self.frames[past - 1];
        let Some(to) = self.frames.get(past) else {
            return Some(from.value);
        };
        let fraction = (p - from.at) / (to.at - from.at);
        let t = match from.ease {
            SegmentEase::Linear => fraction,
            SegmentEase::Smooth => ease_in_out(fraction),
            SegmentEase::Hold => 0.0,
        };
        Some(
            (f64::from(from.value) * (1.0 - f64::from(t)) + f64::from(to.value) * f64::from(t))
                as f32,
        )
    }
}

#[cfg(test)]
mod scalar_track_tests {
    use super::*;

    fn key(at: f32, value: f32, ease: SegmentEase) -> ScalarKeyframe {
        ScalarKeyframe { at, value, ease }
    }

    #[test]
    fn samples_segments_jumps_and_reduced_motion() {
        let track = ScalarTrack::new(vec![
            key(0.0, 0.0, SegmentEase::Linear),
            key(0.5, 10.0, SegmentEase::Hold),
            key(0.5, 20.0, SegmentEase::Hold),
            key(1.0, 30.0, SegmentEase::Smooth),
        ])
        .unwrap();
        assert_eq!(track.sample(0.25, false), Some(5.0));
        assert_eq!(track.sample(0.5, false), Some(20.0));
        assert_eq!(track.sample(0.75, false), Some(20.0));
        assert_eq!(track.sample(0.0, true), Some(30.0));
        assert_eq!(track.sample(f32::NAN, false), None);
        assert!(
            ScalarTrack::new(vec![
                key(0.2, 0.0, SegmentEase::Linear),
                key(1.0, 1.0, SegmentEase::Linear)
            ])
            .is_none()
        );
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TrackDirection {
    #[default]
    Forward,
    Reverse,
    Alternate,
    AlternateReverse,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TrackDelay {
    #[default]
    None,
    Wait(std::time::Duration),
    Advance(std::time::Duration),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrackPhase {
    Before,
    Active,
    After,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrackSample {
    pub phase: TrackPhase,
    pub iteration: u128,
    pub progress: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TrackTiming {
    pub duration: std::time::Duration,
    pub delay: TrackDelay,
    pub iterations: Option<u64>,
    pub direction: TrackDirection,
}

impl TrackTiming {
    pub fn sample(self, elapsed: std::time::Duration, reduced_motion: bool) -> TrackSample {
        let directed = |iteration: u128, progress: f32| {
            let reversed = match self.direction {
                TrackDirection::Forward => false,
                TrackDirection::Reverse => true,
                TrackDirection::Alternate => !iteration.is_multiple_of(2),
                TrackDirection::AlternateReverse => iteration.is_multiple_of(2),
            };
            if reversed { 1.0 - progress } else { progress }
        };
        let finish = || {
            let iteration = u128::from(self.iterations.unwrap_or(1).saturating_sub(1));
            TrackSample {
                phase: TrackPhase::After,
                iteration,
                progress: directed(iteration, 1.0),
            }
        };
        if reduced_motion || self.duration.is_zero() || self.iterations == Some(0) {
            return finish();
        }
        let elapsed = match self.delay {
            TrackDelay::None => elapsed,
            TrackDelay::Advance(delay) => elapsed.saturating_add(delay),
            TrackDelay::Wait(delay) => {
                let Some(active) = elapsed.checked_sub(delay) else {
                    return TrackSample {
                        phase: TrackPhase::Before,
                        iteration: 0,
                        progress: directed(0, 0.0),
                    };
                };
                active
            }
        };
        let period = self.duration.as_nanos();
        let elapsed = elapsed.as_nanos();
        let iteration = elapsed / period;
        if self
            .iterations
            .is_some_and(|count| iteration >= u128::from(count))
        {
            return finish();
        }
        TrackSample {
            phase: TrackPhase::Active,
            iteration,
            progress: directed(
                iteration,
                ((elapsed % period) as f64 / period as f64) as f32,
            ),
        }
    }
}

impl ScalarTrack {
    pub fn sample_timed(
        &self,
        timing: TrackTiming,
        elapsed: std::time::Duration,
        reduced_motion: bool,
    ) -> Option<(f32, TrackPhase)> {
        let sample = timing.sample(elapsed, reduced_motion);
        Some((self.sample(sample.progress, false)?, sample.phase))
    }
}

#[cfg(test)]
mod track_timing_tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn delay_alternate_boundary_and_reduced_motion() {
        let timing = TrackTiming {
            duration: Duration::from_secs(1),
            delay: TrackDelay::Wait(Duration::from_millis(500)),
            iterations: Some(2),
            direction: TrackDirection::Alternate,
        };
        assert_eq!(
            timing.sample(Duration::ZERO, false).phase,
            TrackPhase::Before
        );
        assert_eq!(
            timing.sample(Duration::from_millis(1000), false).progress,
            0.5
        );
        assert_eq!(
            timing.sample(Duration::from_millis(1500), false).progress,
            1.0
        );
        assert_eq!(
            timing.sample(Duration::from_millis(2500), false).phase,
            TrackPhase::After
        );
        assert_eq!(
            timing.sample(Duration::from_millis(2500), false).progress,
            0.0
        );
        assert_eq!(timing.sample(Duration::ZERO, true).progress, 0.0);
        let infinite = TrackTiming {
            iterations: None,
            delay: TrackDelay::Advance(Duration::from_millis(250)),
            direction: TrackDirection::Forward,
            ..timing
        };
        assert_eq!(infinite.sample(Duration::from_secs(4), false).iteration, 4);
        assert_eq!(
            infinite.sample(Duration::from_secs(4), false).progress,
            0.25
        );
    }
}
