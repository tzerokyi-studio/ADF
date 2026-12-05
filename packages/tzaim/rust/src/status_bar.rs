use crate::{
    ambient_veil,
    tokens::{space, text},
};
use egui::{Color32, FontId, Rect, Ui, pos2};
use std::{collections::VecDeque, time::Duration};

const VEIL_HEIGHT: f32 = 72.0;
const MAX_PENDING: usize = 8;
const FADE_IN: f64 = 0.24;
const HOLD: f64 = 3.0;
const FADE_OUT: f64 = 0.40;
const TOTAL: f64 = FADE_IN + HOLD + FADE_OUT;

#[derive(Default)]
pub struct StatusBar {
    pending: VecDeque<String>,
    active: Option<(String, f64)>,
}

fn smooth(t: f64) -> f32 {
    let t = t.clamp(0.0, 1.0) as f32;
    t * t * (3.0 - 2.0 * t)
}

fn opacity(elapsed: f64, reduced_motion: bool) -> (f32, f32) {
    if !(0.0..TOTAL).contains(&elapsed) {
        return (0.0, 0.0);
    }
    if reduced_motion {
        return (1.0, 1.0);
    }
    if elapsed < FADE_IN {
        return (
            smooth(elapsed / (FADE_IN * 0.65)),
            smooth((elapsed - FADE_IN * 0.25) / (FADE_IN * 0.75)),
        );
    }
    if elapsed < FADE_IN + HOLD {
        return (1.0, 1.0);
    }
    let t = (elapsed - FADE_IN - HOLD) / FADE_OUT;
    (1.0 - smooth(t), 1.0 - smooth(t / 0.8))
}

fn bounds(root: Rect) -> Rect {
    Rect::from_min_max(
        pos2(root.left(), (root.bottom() - VEIL_HEIGHT).max(root.top())),
        root.right_bottom(),
    )
}

impl StatusBar {
    pub fn push(&mut self, message: impl Into<String>) {
        let message = message.into();
        if message.trim().is_empty() {
            return;
        }
        if self.pending.back().is_some_and(|last| last == &message)
            || (self.pending.is_empty()
                && self
                    .active
                    .as_ref()
                    .is_some_and(|(last, _)| last == &message))
        {
            return;
        }
        if self.pending.len() == MAX_PENDING {
            self.pending.pop_front();
        }
        self.pending.push_back(message);
    }

    pub fn paint(&mut self, ui: &Ui, root: Rect, veil: Color32, ink: Color32) {
        self.paint_above(ui, root, veil, ink, 0.0);
    }

    pub fn paint_above(&mut self, ui: &Ui, root: Rect, veil: Color32, ink: Color32, offset: f32) {
        let now = ui.input(|input| input.time);
        if self
            .active
            .as_ref()
            .is_some_and(|(_, start)| now - start >= TOTAL)
        {
            self.active = None;
        }
        if self.active.is_none() {
            self.active = self.pending.pop_front().map(|message| (message, now));
        }
        let Some((message, start)) = &self.active else {
            return;
        };
        let elapsed = (now - start).max(0.0);
        let reduced = ui.style().animation_time <= 0.0;
        let (veil_alpha, text_alpha) = opacity(elapsed, reduced);
        let offset = offset.clamp(0.0, (root.height() - VEIL_HEIGHT).max(0.0));
        let mut bar = bounds(root);
        bar.min.y = (bar.top() - offset).max(root.top());
        if bar.is_positive() {
            let painter = ui.painter().with_clip_rect(root);
            ambient_veil::paint_bottom(&painter, bar, veil, veil_alpha);
            let inner = bar.shrink2(egui::vec2(space::LG, 0.0));
            if inner.is_positive() {
                let galley = painter.layout(
                    message.clone(),
                    FontId::proportional(text::BODY),
                    Color32::PLACEHOLDER,
                    inner.width(),
                );
                let center = pos2(
                    root.center().x,
                    root.bottom() - offset - space::LG - galley.size().y * 0.5,
                );
                let origin = center - galley.size() * 0.5;
                painter.with_clip_rect(inner).galley(
                    origin,
                    galley,
                    ink.gamma_multiply(text_alpha),
                );
            }
        }
        if !reduced && (elapsed < FADE_IN || elapsed >= FADE_IN + HOLD) {
            ui.ctx().request_repaint();
        } else {
            let deadline = if reduced { TOTAL } else { FADE_IN + HOLD };
            ui.ctx()
                .request_repaint_after(Duration::from_secs_f64((deadline - elapsed).max(0.001)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn veil_leads_text_and_both_disappear() {
        assert_eq!(opacity(0.0, false), (0.0, 0.0));
        let (veil, text) = opacity(FADE_IN * 0.2, false);
        assert!(veil > 0.0 && text == 0.0);
        assert_eq!(opacity(FADE_IN, false), (1.0, 1.0));
        assert_eq!(opacity(TOTAL, false), (0.0, 0.0));
        assert_eq!(opacity(0.0, true), (1.0, 1.0));
        assert_eq!(opacity(TOTAL, true), (0.0, 0.0));
    }

    #[test]
    fn queue_is_bounded_and_coalesces_adjacent_duplicates() {
        let mut bar = StatusBar::default();
        bar.push("same");
        bar.push("same");
        assert_eq!(bar.pending.len(), 1);
        for i in 0..20 {
            bar.push(i.to_string());
        }
        assert_eq!(bar.pending.len(), MAX_PENDING);
        assert_eq!(bar.pending.back().map(String::as_str), Some("19"));
    }

    #[test]
    fn veil_is_flush_and_centered_on_entire_window() {
        for height in [40.0, 480.0, 760.0] {
            let root = Rect::from_min_size(pos2(10.0, 20.0), egui::vec2(360.0, height));
            let bar = bounds(root);
            assert_eq!(bar.bottom(), root.bottom());
            assert_eq!(bar.width(), root.width());
            assert_eq!(bar.center().x, root.center().x);
            assert!(bar.top() >= root.top());
        }
    }
}
