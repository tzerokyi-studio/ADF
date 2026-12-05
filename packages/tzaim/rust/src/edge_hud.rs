use egui::{Color32, Id, Rect, Ui, pos2, vec2};

pub const TOP_HIT: f32 = 48.0;
pub const BOTTOM_HIT: f32 = 64.0;
pub const VEIL_HEIGHT: f32 = 92.0;
const REVEAL_SECONDS: f32 = 0.18;

#[derive(Clone, Copy, Debug)]
pub struct EdgeHud {
    pub top: Rect,
    pub bottom: Rect,
    pub top_alpha: f32,
    pub bottom_alpha: f32,
    pub top_interactive: bool,
    pub bottom_interactive: bool,
}

pub fn zones(root: Rect) -> (Rect, Rect) {
    let top = TOP_HIT.min(root.height().max(0.0) * 0.5);
    let bottom = BOTTOM_HIT.min(root.height().max(0.0) * 0.5);
    (
        Rect::from_min_size(root.min, vec2(root.width(), top)),
        Rect::from_min_max(pos2(root.left(), root.bottom() - bottom), root.max),
    )
}

impl EdgeHud {
    pub fn sample(ui: &Ui, root: Rect, id: Id) -> Self {
        let (top, bottom) = zones(root);
        let (pointer, toggle, escape) = ui.input(|i| {
            (
                i.pointer.hover_pos(),
                i.key_pressed(egui::Key::F10),
                i.key_pressed(egui::Key::Escape),
            )
        });
        let key = id.with("keyboard-reveal");
        let pinned = ui.ctx().data_mut(|d| {
            let mut value = d.get_temp::<bool>(key).unwrap_or(false);
            if escape {
                value = false;
            } else if toggle {
                value = !value;
            }
            d.insert_temp(key, value);
            value
        });
        let top_interactive = pinned || pointer.is_some_and(|p| top.contains(p));
        let bottom_interactive = pinned || pointer.is_some_and(|p| bottom.contains(p));
        let duration = if ui.style().animation_time <= 0.0 {
            0.0
        } else {
            REVEAL_SECONDS
        };
        let top_alpha = ui
            .ctx()
            .animate_bool_with_time(id.with("top"), top_interactive, duration);
        let bottom_alpha =
            ui.ctx()
                .animate_bool_with_time(id.with("bottom"), bottom_interactive, duration);
        Self {
            top,
            bottom,
            top_alpha,
            bottom_alpha,
            top_interactive,
            bottom_interactive,
        }
    }

    pub fn paint(self, ui: &Ui, root: Rect, tint: Color32) {
        let height = VEIL_HEIGHT.min(root.height().max(0.0) * 0.5);
        let painter = ui.painter().with_clip_rect(root);
        if self.top_alpha > 0.001 {
            crate::ambient_veil::paint_top(
                &painter,
                Rect::from_min_size(root.min, vec2(root.width(), height)),
                tint,
                self.top_alpha,
            );
        }
        if self.bottom_alpha > 0.001 {
            crate::ambient_veil::paint_bottom(
                &painter,
                Rect::from_min_max(pos2(root.left(), root.bottom() - height), root.max),
                tint,
                self.bottom_alpha,
            );
        }
    }
}

pub fn centered_buttons(
    root: Rect,
    zone: Rect,
    count: usize,
    hit: f32,
    gap: f32,
    inset: f32,
) -> Vec<Rect> {
    if count == 0 || !root.is_positive() || !zone.is_positive() {
        return Vec::new();
    }
    let available = (root.width() - 2.0 * inset).max(0.0);
    let gap = gap.min(available / (2.0 * count as f32));
    let hit = hit
        .min((available - gap * (count - 1) as f32) / count as f32)
        .min((zone.height() - 2.0 * inset).max(0.0))
        .max(0.0);
    let total = hit * count as f32 + gap * (count - 1) as f32;
    let x = root.center().x - total * 0.5;
    (0..count)
        .map(|i| {
            Rect::from_min_size(
                pos2(x + i as f32 * (hit + gap), zone.bottom() - inset - hit),
                vec2(hit, hit),
            )
        })
        .collect()
}

pub fn content_top_clearance(viewport: Rect, root: Rect) -> f32 {
    (root.top() + TOP_HIT.min(root.height().max(0.0) * 0.5) - viewport.top())
        .clamp(0.0, viewport.height().max(0.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hud_is_flush_centered_and_disjoint_at_all_widths() {
        for width in [240.0, 360.0, 820.0, 1600.0] {
            let root = Rect::from_min_size(pos2(13.0, 7.0), vec2(width, 480.0));
            let (top, bottom) = zones(root);
            assert_eq!(top.top(), root.top());
            assert_eq!(bottom.bottom(), root.bottom());
            assert!(!top.intersect(bottom).is_positive());
            let buttons = centered_buttons(root, bottom, 7, 36.0, 4.0, 8.0);
            assert_eq!(buttons.len(), 7);
            assert!(
                ((buttons[0].left() + buttons[6].right()) * 0.5 - root.center().x).abs() < 0.01
            );
            for (i, r) in buttons.iter().enumerate() {
                assert!(bottom.contains_rect(*r));
                assert!(buttons[..i].iter().all(|b| !b.intersect(*r).is_positive()));
            }
        }
    }
}
