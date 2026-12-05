use crate::tokens::{
    SCROLL_CORNER_INSET, SCROLL_INNER_GAP, SCROLL_OUTER_GAP, SCROLL_THUMB_MIN, SCROLL_WIDTH,
};
use egui;

pub fn scroll_style() -> egui::style::ScrollStyle {
    let mut style = egui::style::ScrollStyle::solid();
    style.bar_width = SCROLL_WIDTH;
    style.bar_inner_margin = SCROLL_INNER_GAP;
    style.bar_outer_margin = SCROLL_OUTER_GAP;
    style.handle_min_length = SCROLL_THUMB_MIN;
    style.foreground_color = false;
    style.fade.strength = 0.0;
    style
}

pub fn scroll_track(rect: egui::Rect, top: f32, bottom: f32) -> egui::Rect {
    let limit = (rect.height() * 0.4).max(0.0);
    egui::Rect::from_min_max(
        rect.left_top() + egui::vec2(0.0, top.clamp(0.0, limit)),
        rect.right_bottom() - egui::vec2(0.0, bottom.clamp(0.0, limit)),
    )
}

pub fn panel_scroll_track(rect: egui::Rect) -> egui::Rect {
    scroll_track(rect, SCROLL_CORNER_INSET, SCROLL_CORNER_INSET)
}

pub fn vertical(viewport: egui::Rect) -> egui::ScrollArea {
    vertical_with_insets(viewport, SCROLL_CORNER_INSET, SCROLL_CORNER_INSET)
}

pub fn vertical_with_insets(viewport: egui::Rect, top: f32, bottom: f32) -> egui::ScrollArea {
    egui::ScrollArea::vertical().scroll_bar_rect(scroll_track(
        viewport,
        top.max(SCROLL_CORNER_INSET),
        bottom.max(SCROLL_CORNER_INSET),
    ))
}

pub fn edge_insets(
    viewport: egui::Rect,
    root: egui::Rect,
    radius: f32,
    top_chrome: f32,
    bottom_chrome: f32,
) -> (f32, f32) {
    let safe = (radius + 1.0).max(SCROLL_CORNER_INSET);
    let top = safe.max((root.top() + top_chrome - viewport.top()).max(0.0));
    let bottom = safe.max((viewport.bottom() - (root.bottom() - bottom_chrome)).max(0.0));
    (top, bottom)
}

#[cfg(test)]
mod scroll_tests {
    use super::*;

    #[test]
    fn edge_chrome_insets_do_not_shorten_the_viewport() {
        let root = egui::Rect::from_min_size(egui::pos2(7.0, 11.0), egui::vec2(640.0, 480.0));
        let original = root;
        let (top, bottom) = edge_insets(root, root, 16.0, 48.0, 64.0);
        let track = scroll_track(root, top, bottom);
        assert_eq!(root, original);
        assert_eq!(track.top(), root.top() + 48.0);
        assert_eq!(track.bottom(), root.bottom() - 64.0);
        assert_eq!(track.width(), root.width());
        let nested = root.shrink(100.0);
        assert_eq!(edge_insets(nested, root, 16.0, 48.0, 64.0), (17.0, 17.0));
    }

    #[test]
    fn asymmetric_insets_still_cap_at_short_panel_height() {
        let viewport = egui::Rect::from_min_size(egui::pos2(20.0, 40.0), egui::vec2(4.0, 20.0));
        let track = scroll_track(viewport, 80.0, 1.0);
        assert_eq!(track.top(), 48.0);
        assert_eq!(track.bottom(), 59.0);
        assert_eq!(track.width(), viewport.width());
    }

    #[test]
    fn inset_track_preserves_width_and_stays_positive_in_short_panels() {
        for height in [20.0, 100.0, 400.0] {
            let viewport =
                egui::Rect::from_min_size(egui::pos2(20.0, 40.0), egui::vec2(200.0, height));
            let track = panel_scroll_track(viewport);
            assert_eq!(track.width(), viewport.width());
            assert!(track.top() > viewport.top());
            assert!(track.bottom() < viewport.bottom());
            assert!(track.is_positive());
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ItemAlignment {
    Start,
    Center,
    End,
    #[default]
    Nearest,
}

#[derive(Clone, Debug)]
pub struct VariableExtents {
    edges: Vec<f64>,
}

impl VariableExtents {
    pub fn new(extents: impl IntoIterator<Item = f64>) -> Option<Self> {
        let mut edges = vec![0.0_f64];
        let mut total = 0.0_f64;
        for extent in extents {
            if !extent.is_finite() || extent <= 0.0 {
                return None;
            }
            let next = total + extent;
            if !next.is_finite() || next <= total {
                return None;
            }
            edges.push(next);
            total = next;
        }
        Some(Self { edges })
    }

    pub fn len(&self) -> usize {
        self.edges.len() - 1
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn total_extent(&self) -> f64 {
        self.edges[self.len()]
    }

    pub fn item_span(&self, index: usize) -> Option<std::ops::Range<f64>> {
        if index >= self.len() {
            return None;
        }
        Some(self.edges[index]..self.edges[index + 1])
    }

    pub fn offset_for_item(
        &self,
        index: usize,
        viewport_extent: f64,
        current: f64,
        alignment: ItemAlignment,
    ) -> Option<f64> {
        if !viewport_extent.is_finite() || viewport_extent <= 0.0 || !current.is_finite() {
            return None;
        }
        let span = self.item_span(index)?;
        let limit = (self.total_extent() - viewport_extent).max(0.0);
        let current = current.clamp(0.0, limit);
        let offset = match alignment {
            ItemAlignment::Start => span.start,
            ItemAlignment::Center => span.start + (span.end - span.start - viewport_extent) * 0.5,
            ItemAlignment::End => span.end - viewport_extent,
            ItemAlignment::Nearest => {
                if span.end - span.start > viewport_extent {
                    current.clamp(span.start, span.end - viewport_extent)
                } else if span.start < current {
                    span.start
                } else if span.end > current + viewport_extent {
                    span.end - viewport_extent
                } else {
                    current
                }
            }
        };
        Some(offset.clamp(0.0, limit))
    }

    pub fn visible_range(
        &self,
        viewport: std::ops::Range<f64>,
        overscan: usize,
    ) -> Option<std::ops::Range<usize>> {
        if !viewport.start.is_finite() || !viewport.end.is_finite() || viewport.end < viewport.start
        {
            return None;
        }
        let n = self.len();
        let first = self.edges[1..].partition_point(|&end| end <= viewport.start);
        let past = self.edges[..n].partition_point(|&start| start < viewport.end);
        if viewport.start == viewport.end || first >= past {
            return Some(first..first);
        }
        Some(first.saturating_sub(overscan)..past.saturating_add(overscan).min(n))
    }
}

#[cfg(test)]
mod variable_extent_tests {
    use super::{ItemAlignment, VariableExtents};

    #[test]
    fn offscreen_item_alignment_clamps_and_keeps_oversized_visible_content() {
        let extents = VariableExtents::new([20.0, 100.0, 40.0, 80.0]).unwrap();
        use ItemAlignment::*;
        assert_eq!(extents.offset_for_item(2, 60.0, 0.0, Start), Some(120.0));
        assert_eq!(extents.offset_for_item(2, 60.0, 0.0, Center), Some(110.0));
        assert_eq!(extents.offset_for_item(2, 60.0, 0.0, End), Some(100.0));
        assert_eq!(extents.offset_for_item(2, 60.0, 0.0, Nearest), Some(100.0));
        assert_eq!(extents.offset_for_item(1, 60.0, 50.0, Nearest), Some(50.0));
        assert_eq!(extents.offset_for_item(3, 60.0, 0.0, Start), Some(160.0));
        assert_eq!(extents.offset_for_item(4, 60.0, 0.0, Start), None);
        assert_eq!(extents.offset_for_item(1, 0.0, 0.0, Start), None);
    }

    #[test]
    fn half_open_ranges_and_overscan() {
        let extents = VariableExtents::new([10.0, 30.0, 5.0, 50.0]).unwrap();
        assert_eq!(extents.total_extent(), 95.0);
        assert_eq!(extents.item_span(2), Some(40.0..45.0));
        assert_eq!(extents.item_span(usize::MAX), None);
        assert_eq!(extents.visible_range(12.0..44.0, 0), Some(1..3));
        assert_eq!(extents.visible_range(12.0..44.0, 1), Some(0..4));
        assert_eq!(extents.visible_range(45.0..50.0, 0), Some(3..4));
        assert_eq!(extents.visible_range(0.0..10.0, 0), Some(0..1));
        assert_eq!(extents.visible_range(0.0..10.0, usize::MAX), Some(0..4));
    }

    #[test]
    fn empty_outside_and_invalid_ranges() {
        let empty = VariableExtents::new([]).unwrap();
        assert!(empty.is_empty());
        assert_eq!(empty.visible_range(0.0..10.0, 2), Some(0..0));
        let extents = VariableExtents::new([10.0, 20.0]).unwrap();
        assert_eq!(extents.visible_range(-20.0..0.0, 3), Some(0..0));
        assert_eq!(extents.visible_range(30.0..40.0, 3), Some(2..2));
        assert_eq!(extents.visible_range(10.0..10.0, 3), Some(1..1));
        let (start, end) = (20.0, 10.0);
        assert_eq!(extents.visible_range(start..end, 0), None);
        assert_eq!(extents.visible_range(0.0..f64::NAN, 0), None);
        for invalid in [0.0, -1.0, f64::INFINITY, f64::NAN] {
            assert!(VariableExtents::new([invalid]).is_none());
        }
        assert!(VariableExtents::new([f64::MAX, f64::MAX]).is_none());
        assert!(VariableExtents::new([1e30, 1.0]).is_none());
    }

    #[test]
    fn matches_linear_intersection_for_small_variable_layouts() {
        for a in 1..=4 {
            for b in 1..=4 {
                for c in 1..=4 {
                    let extents = VariableExtents::new([a as f64, b as f64, c as f64]).unwrap();
                    for start in -2..=a + b + c + 2 {
                        for end in start..=a + b + c + 2 {
                            let (s, e) = (start as f64, end as f64);
                            let hits: Vec<_> = (0..extents.len())
                                .filter(|&i| {
                                    let span = extents.item_span(i).unwrap();
                                    s < e && span.end > s && span.start < e
                                })
                                .collect();
                            let first = (0..extents.len())
                                .take_while(|&i| extents.item_span(i).unwrap().end <= s)
                                .count();
                            let expected = if hits.is_empty() {
                                first..first
                            } else {
                                hits[0]..hits[hits.len() - 1] + 1
                            };
                            assert_eq!(extents.visible_range(s..e, 0), Some(expected));
                        }
                    }
                }
            }
        }
    }
}

pub fn show_variable_rows(
    ui: &mut egui::Ui,
    area: egui::ScrollArea,
    extents: &VariableExtents,
    overscan: usize,
    key: impl FnMut(usize) -> egui::IdSalt,
    row: impl FnMut(&mut egui::Ui, usize),
) -> egui::scroll_area::ScrollAreaOutput<Option<std::ops::Range<usize>>> {
    show_variable_items(ui, area, false, extents, overscan, key, row)
}

pub fn show_variable_columns(
    ui: &mut egui::Ui,
    area: egui::ScrollArea,
    extents: &VariableExtents,
    overscan: usize,
    key: impl FnMut(usize) -> egui::IdSalt,
    column: impl FnMut(&mut egui::Ui, usize),
) -> egui::scroll_area::ScrollAreaOutput<Option<std::ops::Range<usize>>> {
    show_variable_items(ui, area, true, extents, overscan, key, column)
}

fn show_variable_items(
    ui: &mut egui::Ui,
    area: egui::ScrollArea,
    horizontal: bool,
    extents: &VariableExtents,
    overscan: usize,
    mut key: impl FnMut(usize) -> egui::IdSalt,
    mut item: impl FnMut(&mut egui::Ui, usize),
) -> egui::scroll_area::ScrollAreaOutput<Option<std::ops::Range<usize>>> {
    area.content_margin(egui::Margin::ZERO)
        .show_viewport(ui, |ui, viewport| {
            let total = extents.total_extent() as f32;
            if !total.is_finite() || total > 16_777_216.0 {
                return None;
            }
            let (start, end, cross) = if horizontal {
                (viewport.left(), viewport.right(), ui.available_height())
            } else {
                (viewport.top(), viewport.bottom(), ui.available_width())
            };
            let visible = extents.visible_range(f64::from(start)..f64::from(end), overscan)?;
            let origin = ui.max_rect().min;
            let cross = cross.max(0.0);
            let mut slots = Vec::with_capacity(visible.len());
            for index in visible.clone() {
                let span = extents.item_span(index)?;
                let (min, max) = if horizontal {
                    (
                        egui::vec2(span.start as f32, 0.0),
                        egui::vec2(span.end as f32, cross),
                    )
                } else {
                    (
                        egui::vec2(0.0, span.start as f32),
                        egui::vec2(cross, span.end as f32),
                    )
                };
                let rect = egui::Rect::from_min_max(origin + min, origin + max);
                if !rect.is_finite() || !rect.is_positive() {
                    return None;
                }
                slots.push((index, rect));
            }
            if horizontal {
                ui.set_width(total);
                ui.set_min_height(cross);
            } else {
                ui.set_height(total);
                ui.set_min_width(cross);
            }
            for (index, rect) in slots {
                let mut child = ui.new_child(
                    egui::UiBuilder::new()
                        .id_salt(key(index))
                        .max_rect(rect)
                        .layout(egui::Layout::top_down(egui::Align::Min)),
                );
                child.set_clip_rect(ui.clip_rect().intersect(rect));
                child.set_width(rect.width());
                child.set_height(rect.height());
                item(&mut child, index);
            }
            Some(visible)
        })
}

#[cfg(test)]
mod native_variable_rows_tests {
    use super::*;

    #[test]
    fn large_variable_list_uses_native_viewport_and_stable_row_ids() {
        let ctx = egui::Context::default();
        let extents =
            VariableExtents::new((0..10_000).map(|i| if i % 2 == 0 { 20.0 } else { 40.0 }))
                .unwrap();
        let mut first = Vec::new();
        let mut second = Vec::new();
        for (offset, seen) in [(0.0, &mut first), (60.0, &mut second)] {
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                seen.clear();
                let result = show_variable_rows(
                    ui,
                    egui::ScrollArea::vertical()
                        .id_salt("native-variable-fixture")
                        .max_height(120.0)
                        .vertical_scroll_offset(offset),
                    &extents,
                    1,
                    egui::IdSalt::new,
                    |ui, i| {
                        seen.push((i, ui.scope_id()));
                        ui.label(format!("Row {i}"));
                    },
                );
                let visible = result.inner.unwrap();
                assert_eq!(seen.len(), visible.len());
                assert!(!seen.is_empty() && seen.len() < 20);
                assert!((result.content_size.y - 300_000.0).abs() < 1.0);
            });
            output.textures_delta.clear();
        }
        assert_eq!(first[0].0, 0);
        assert!(second[0].0 > first[0].0);
        let mut shared = 0;
        for (index, id) in &first {
            if let Some((_, next)) = second.iter().find(|(i, _)| i == index) {
                assert_eq!(id, next);
                shared += 1;
            }
        }
        assert!(shared > 0);
    }

    #[test]
    fn horizontal_collection_jumps_to_uninstantiated_column() {
        let ctx = egui::Context::default();
        let extents =
            VariableExtents::new((0..1000).map(|i| if i % 2 == 0 { 30.0 } else { 50.0 })).unwrap();
        let offset = extents
            .offset_for_item(500, 160.0, 0.0, ItemAlignment::Start)
            .unwrap();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            ui.set_width(160.0);
            ui.set_height(80.0);
            let mut seen = Vec::new();
            let result = show_variable_columns(
                ui,
                egui::ScrollArea::horizontal()
                    .max_width(160.0)
                    .horizontal_scroll_offset(offset as f32),
                &extents,
                0,
                egui::IdSalt::new,
                |ui, i| {
                    seen.push(i);
                    ui.label("Column");
                },
            );
            assert!(seen.contains(&500));
            assert!(seen.len() < 10);
            assert_eq!(seen.len(), result.inner.unwrap().len());
            assert!((result.content_size.x - 40_000.0).abs() < 1.0);
        });
        output.textures_delta.clear();
    }
}
