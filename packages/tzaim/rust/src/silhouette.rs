use egui::Rect;
pub fn radius(rect: Rect, r: f32) -> f32 {
    r.max(0.0)
        .min(rect.width().max(0.0) * 0.5)
        .min(rect.height().max(0.0) * 0.5)
}
pub fn row_bounds(rect: Rect, r: f32, y: f32) -> (f32, f32) {
    let r = radius(rect, r);
    let dy = (r - (y - rect.top()).min(rect.bottom() - y)).clamp(0.0, r);
    let inset = r - (r * r - dy * dy).max(0.0).sqrt();
    (rect.left() + inset, rect.right() - inset)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn same_curve_for_all_material_rows() {
        let r = Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(80.0, 60.0));
        assert_eq!(row_bounds(r, 8.0, 0.0), (8.0, 72.0));
        assert_eq!(row_bounds(r, 8.0, 8.0), (0.0, 80.0));
        for dpi in [1.0, 1.25, 1.5, 2.0] {
            for i in 0..=(60.0 * dpi) as usize {
                let y = i as f32 / dpi;
                let (l, h) = row_bounds(r, 8.0, y);
                assert!(l >= r.left() && h <= r.right() && h >= l);
            }
        }
    }
}
