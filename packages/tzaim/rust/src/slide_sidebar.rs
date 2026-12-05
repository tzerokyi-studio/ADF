use egui::{Rect, Ui, pos2, vec2};

pub const SLIDE_SECONDS: f64 = 0.28;

#[derive(Clone, Copy, Debug)]
pub struct SlideSidebar {
    open: bool,
    from: f32,
    started: f64,
}

impl Default for SlideSidebar {
    fn default() -> Self {
        Self::new(true)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct SidebarRects {
    pub panel: Rect,
    pub visible: Rect,
    pub content: Rect,
    pub toggle: Rect,
}

impl SlideSidebar {
    pub fn new(open: bool) -> Self {
        Self {
            open,
            from: if open { 1.0 } else { 0.0 },
            started: 0.0,
        }
    }

    pub fn progress(&self, now: f64) -> f32 {
        let t = ((now - self.started) / SLIDE_SECONDS).clamp(0.0, 1.0) as f32;
        let target = if self.open { 1.0 } else { 0.0 };
        egui::lerp(self.from..=target, crate::motion::ease_in_out(t))
    }

    fn update(&mut self, open: bool, now: f64, reduced: bool) {
        if reduced {
            self.open = open;
            self.from = if open { 1.0 } else { 0.0 };
            self.started = now;
        } else if self.open != open {
            self.from = self.progress(now);
            self.open = open;
            self.started = now;
        }
    }

    pub fn sample(&mut self, ui: &Ui, open: bool) -> f32 {
        let now = ui.input(|i| i.time);
        self.update(open, now, ui.style().animation_time <= 0.0);
        let progress = self.progress(now);
        let target = if open { 1.0 } else { 0.0 };
        if (progress - target).abs() > f32::EPSILON {
            ui.ctx().request_repaint();
        }
        progress
    }
}

pub fn rects(
    root: Rect,
    body: Rect,
    width: f32,
    inset: f32,
    hit: f32,
    progress: f32,
) -> SidebarRects {
    let closed = crate::workspace_anchor::top_left_action(root, inset, hit);
    let width = width.clamp(0.0, body.width().max(0.0));
    let progress = progress.clamp(0.0, 1.0);
    let edge = body.left() + width * progress;
    let panel = Rect::from_min_size(pos2(edge - width, body.top()), vec2(width, body.height()));
    let visible = Rect::from_min_max(body.min, pos2(edge, body.bottom()));
    let content = Rect::from_min_max(pos2(edge, body.top()), body.max);
    let open_x = (body.left() + width - inset - closed.width()).max(closed.left());
    let toggle = closed.translate(vec2((open_x - closed.left()) * progress, 0.0));
    SidebarRects {
        panel,
        visible,
        content,
        toggle,
    }
}

pub fn outside_press_at(root: Rect, visible: Rect, exceptions: &[Rect], pos: egui::Pos2) -> bool {
    root.contains(pos)
        && !(visible.is_positive() && visible.contains(pos))
        && !exceptions
            .iter()
            .any(|r| r.is_positive() && r.contains(pos))
}

pub fn dismiss_on_outside_press(ui: &Ui, root: Rect, visible: Rect, exceptions: &[Rect]) -> bool {
    ui.input(|input| {
        input.events.iter().any(|event| match event {
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                ..
            } => outside_press_at(root, visible, exceptions, *pos),
            _ => false,
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outside_press_excludes_visible_panel_and_disclosure() {
        let root = Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 600.0));
        let panel = Rect::from_min_max(pos2(0.0, 48.0), pos2(240.0, 540.0));
        let toggle = Rect::from_min_size(pos2(8.0, 8.0), vec2(36.0, 36.0));
        for p in [pos2(500.0, 300.0), pos2(300.0, 15.0), pos2(100.0, 580.0)] {
            assert!(outside_press_at(root, panel, &[toggle], p));
        }
        for p in [pos2(100.0, 300.0), toggle.center(), pos2(-10.0, 300.0)] {
            assert!(!outside_press_at(root, panel, &[toggle], p));
        }
    }

    #[test]
    fn edges_track_without_reflowing_sidebar_or_gaps() {
        for width in [360.0, 820.0, 1500.0] {
            let root = Rect::from_min_size(pos2(13.0, 7.0), vec2(width, 700.0));
            let body = Rect::from_min_max(root.min + vec2(0.0, 48.0), root.max);
            let panel_width = width * 0.4;
            for p in [0.0, 0.25, 0.5, 0.75, 1.0] {
                let r = rects(root, body, panel_width, 8.0, 36.0, p);
                assert!((r.panel.width() - panel_width).abs() < 0.001);
                assert_eq!(r.visible.right(), r.content.left());
                assert_eq!(r.toggle.top(), root.top() + 8.0);
                assert_eq!(r.toggle.size(), vec2(36.0, 36.0));
                assert!(!r.toggle.intersect(body).is_positive());
                if p == 0.0 {
                    assert_eq!(r.toggle.min, root.min + vec2(8.0, 8.0));
                }
                if p == 1.0 {
                    assert!((r.toggle.right() - (r.visible.right() - 8.0)).abs() < 0.001);
                }
            }
        }
    }

    #[test]
    fn easing_reverses_continuously_and_reduced_motion_snaps() {
        let mut motion = SlideSidebar::default();
        motion.update(false, 1.0, false);
        assert_eq!(motion.progress(1.0), 1.0);
        assert!(motion.progress(1.07) > 0.75);
        let before = motion.progress(1.12);
        motion.update(true, 1.12, false);
        assert_eq!(motion.progress(1.12), before);
        assert_eq!(motion.progress(2.0), 1.0);
        motion.update(false, 2.0, true);
        assert_eq!(motion.progress(2.0), 0.0);
    }
}
