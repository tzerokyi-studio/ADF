use egui::{Rect, Ui, pos2, vec2};
pub fn shortcut_header(
    ui: &mut Ui,
    title: &str,
    hit: f32,
    theme: crate::Theme,
    action: impl FnOnce(&Ui, Rect) -> bool,
) -> bool {
    let width = ui.available_width().max(1.0);
    let hit = hit.min(width);
    let gap = crate::tokens::space::SM.min((width - hit).max(0.0));
    let font = egui::FontId::proportional(crate::tokens::text::SUBHEADING);
    let galley = ui.painter().layout(
        title.to_owned(),
        font,
        theme.ink,
        (width - hit - gap).max(1.0),
    );
    let height = hit.max(galley.size().y);
    let (row, _) = ui.allocate_exact_size(vec2(width, height), egui::Sense::hover());
    let (label, button) = shortcut_rects(row, hit, gap);
    ui.painter().with_clip_rect(label).galley(
        pos2(label.left(), label.center().y - galley.size().y * 0.5),
        galley,
        theme.ink,
    );
    action(ui, button)
}

pub fn shortcut_rects(row: Rect, hit: f32, gap: f32) -> (Rect, Rect) {
    let hit = hit.min(row.width()).min(row.height()).max(0.0);
    let action = Rect::from_center_size(
        pos2(row.right() - hit * 0.5, row.center().y),
        vec2(hit, hit),
    );
    let label = Rect::from_min_max(
        row.min,
        pos2((action.left() - gap).max(row.left()), row.bottom()),
    );
    (label, action)
}

pub fn month_rects(row: Rect, hit: f32) -> [Rect; 3] {
    let hit = hit.min(row.width() / 4.0).min(row.height()).max(0.0);
    let center = row.center();
    let left = Rect::from_center_size(
        pos2(center.x - row.width() * 0.25, center.y),
        vec2(hit, hit),
    );
    let right = Rect::from_center_size(
        pos2(center.x + row.width() * 0.25, center.y),
        vec2(hit, hit),
    );
    let month = Rect::from_min_max(
        pos2(left.right(), row.top()),
        pos2(right.left(), row.bottom()),
    );
    [left, month, right]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn heading_centers_match_for_wrapped_and_single_line_titles() {
        for w in [110.0, 200.0, 500.0] {
            for h in [36.0, 48.0, 90.0] {
                let row = Rect::from_min_size(pos2(7.0, 9.0), vec2(w, h));
                let (label, button) = shortcut_rects(row, 36.0, 8.0);
                assert_eq!(label.center().y, button.center().y);
                assert!(!label.intersect(button).is_positive());
                assert!(row.contains_rect(button));
                let [l, m, r] = month_rects(row, 44.0);
                assert_eq!(m.center(), row.center());
                assert!(!l.intersect(m).is_positive() && !m.intersect(r).is_positive());
            }
        }
    }
}
