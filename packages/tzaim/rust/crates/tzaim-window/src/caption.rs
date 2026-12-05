use crate::chrome::RESIZE_EDGE;
use egui::{Rect, pos2, vec2};

#[derive(Clone, Copy, Debug)]
pub struct CaptionRects {
    pub content: Rect,
    pub drag: Option<Rect>,
    pub buttons: Option<[Rect; 3]>,
}
impl CaptionRects {
    pub fn horizontal(rect: Rect, custom: bool, hit: f32) -> Self {
        if !custom {
            return Self {
                content: rect,
                drag: None,
                buttons: None,
            };
        }
        let safe = rect.shrink(RESIZE_EDGE);
        let hit = hit.min(safe.width() / 3.0).min(safe.height()).max(0.0);
        if hit <= 0.0 {
            return Self {
                content: rect,
                drag: None,
                buttons: None,
            };
        }
        let y = safe.top() + hit * 0.5;
        let buttons = [2.5, 1.5, 0.5]
            .map(|n| Rect::from_center_size(pos2(safe.right() - hit * n, y), vec2(hit, hit)));
        let drag = Rect::from_min_max(safe.min, pos2(buttons[0].left(), safe.top() + hit));
        let content = Rect::from_min_max(pos2(rect.left(), safe.top() + hit), rect.max);
        debug_assert!(caption_at_top_right(rect, &buttons, RESIZE_EDGE));
        Self {
            content,
            drag: Some(drag),
            buttons: Some(buttons),
        }
    }
    pub fn vertical(rect: Rect, custom: bool, hit: f32) -> Self {
        if !custom {
            return Self {
                content: rect,
                drag: None,
                buttons: None,
            };
        }
        let safe = rect.shrink(RESIZE_EDGE);
        let hit = hit.min(safe.width()).min(safe.height() / 4.0).max(0.0);
        if hit <= 0.0 {
            return Self {
                content: rect,
                drag: None,
                buttons: None,
            };
        }
        let x = safe.right() - hit * 0.5;
        let buttons = [2.5, 1.5, 0.5]
            .map(|n| Rect::from_center_size(pos2(x, safe.top() + hit * n), vec2(hit, hit)));
        let drag = Rect::from_min_max(
            pos2(safe.left(), safe.top() + hit * 3.0),
            pos2(safe.right(), safe.top() + hit * 4.0),
        );
        let content = Rect::from_min_max(pos2(rect.left(), drag.bottom()), rect.max);
        debug_assert!(caption_at_top_right(rect, &buttons, RESIZE_EDGE));
        Self {
            content,
            drag: Some(drag),
            buttons: Some(buttons),
        }
    }
}

pub fn caption_at_top_right(root: Rect, buttons: &[Rect; 3], edge: f32) -> bool {
    let safe = root.shrink(edge);
    let close = buttons[2];
    (close.top() - safe.top()).abs() <= 0.01
        && (close.right() - safe.right()).abs() <= 0.01
        && buttons.iter().enumerate().all(|(i, r)| {
            r.is_positive()
                && safe.contains(r.min)
                && safe.contains(r.max)
                && buttons[..i].iter().all(|b| !r.intersect(*b).is_positive())
        })
}

pub fn rail_width(hit: f32) -> f32 {
    hit.max(0.0) + 2.0 * RESIZE_EDGE
}
pub fn centered_rail_hit(rail: Rect, row: Rect, hit: f32) -> Rect {
    let size = hit.max(0.0).min(rail.width()).min(row.height());
    Rect::from_center_size(pos2(rail.center().x, row.center().y), vec2(size, size))
}
pub fn rail_centered(rail: Rect, hit: Rect) -> bool {
    hit.is_positive()
        && (rail.center().x - hit.center().x).abs() <= 0.01
        && hit.left() >= rail.left()
        && hit.right() <= rail.right()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn caption_and_rail_contracts_at_multiple_window_sizes() {
        for width in [360.0, 820.0, 1120.0, 1920.0] {
            let root = Rect::from_min_size(pos2(13.0, 7.0), vec2(width, 760.0));
            let rail =
                Rect::from_min_max(pos2(root.right() - rail_width(36.0), root.top()), root.max);
            for (bounds, c) in [
                (root, CaptionRects::horizontal(root, true, 36.0)),
                (rail, CaptionRects::vertical(rail, true, 36.0)),
            ] {
                let buttons = c.buttons.unwrap();
                assert!(caption_at_top_right(bounds, &buttons, RESIZE_EDGE));
                for button in buttons {
                    assert!(!button.intersect(c.content).is_positive());
                    assert!(!button.intersect(c.drag.unwrap()).is_positive());
                    for (edge, _, _) in crate::chrome::resize_zones(root, RESIZE_EDGE) {
                        assert!(!button.intersect(edge).is_positive());
                    }
                }
                let bad = buttons.map(|r| r.translate(vec2(0.0, 400.0)));
                assert!(!caption_at_top_right(bounds, &bad, RESIZE_EDGE));
            }
            let hit = centered_rail_hit(rail, rail, 36.0);
            assert!(rail_centered(rail, hit));
            assert_eq!(hit.left() - rail.left(), rail.right() - hit.right());
            assert!(!rail_centered(rail, hit.translate(vec2(4.0, 0.0))));
        }
    }
}
