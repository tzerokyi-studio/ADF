use egui::{Rect, vec2};

pub fn top_left_action(root: Rect, inset: f32, hit: f32) -> Rect {
    let safe = root.shrink(inset.max(0.0));
    let size = hit.min(safe.width()).min(safe.height()).max(0.0);
    Rect::from_min_size(safe.min, vec2(size, size))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn top_left_anchor_does_not_follow_split_or_content() {
        for width in [360.0, 820.0, 1120.0, 2560.0] {
            let root = Rect::from_min_size(egui::pos2(13.0, 7.0), vec2(width, 760.0));
            let hit = top_left_action(root, 8.0, 36.0);
            assert_eq!(hit.min, root.min + vec2(8.0, 8.0));
            assert_eq!(hit.size(), vec2(36.0, 36.0));
            assert!(root.contains_rect(hit));
        }
    }
}
