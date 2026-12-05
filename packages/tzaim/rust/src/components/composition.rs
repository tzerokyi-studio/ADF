use crate::{
    Theme,
    tokens::{geometry, space},
};
use egui::{
    Align, Frame, InnerResponse, Layout, Margin, Rect, Sense, Stroke, Ui, Vec2, pos2, vec2,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Flow {
    #[default]
    Vertical,
    Horizontal,
    Wrap,
}
pub fn stack<R>(
    ui: &mut Ui,
    flow: Flow,
    gap: f32,
    body: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing = vec2(gap.max(0.0), gap.max(0.0));
        match flow {
            Flow::Vertical => ui.vertical(body).inner,
            Flow::Horizontal => ui.horizontal(body).inner,
            Flow::Wrap => ui.horizontal_wrapped(body).inner,
        }
    })
}
pub fn hstack<R>(ui: &mut Ui, body: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
    stack(ui, Flow::Horizontal, space::SM, body)
}
pub fn vstack<R>(ui: &mut Ui, body: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
    stack(ui, Flow::Vertical, space::SM, body)
}
pub fn center<R>(ui: &mut Ui, size: Vec2, body: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
    ui.allocate_ui_with_layout(
        size.max(Vec2::ZERO),
        Layout::top_down(Align::Center),
        |ui| {
            ui.with_layout(
                Layout::centered_and_justified(egui::Direction::TopDown),
                body,
            )
            .inner
        },
    )
}
pub fn aspect_size(width: f32, ratio: f32) -> Vec2 {
    let width = if width.is_finite() {
        width.max(0.0)
    } else {
        0.0
    };
    let ratio = if ratio.is_finite() && ratio > 0.0 {
        ratio
    } else {
        1.0
    };
    vec2(width, (width / ratio).min(f32::MAX))
}
pub fn aspect_ratio<R>(
    ui: &mut Ui,
    ratio: f32,
    body: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
    let size = aspect_size(ui.available_width(), ratio);
    center(ui, size, body)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GridSpan {
    pub columns: usize,
    pub rows: usize,
}
impl Default for GridSpan {
    fn default() -> Self {
        Self {
            columns: 1,
            rows: 1,
        }
    }
}
#[derive(Clone, Debug)]
pub struct GridPlan {
    pub columns: usize,
    pub size: Vec2,
    pub cells: Vec<Rect>,
}
pub fn plan_grid(
    width: f32,
    minimum: f32,
    max_columns: usize,
    row_height: f32,
    gap: f32,
    spans: &[GridSpan],
) -> GridPlan {
    let finite = |v: f32| if v.is_finite() { v.max(0.0) } else { 0.0 };
    let width = finite(width);
    let gap = finite(gap);
    let minimum = finite(minimum).max(1.0);
    let row_height = finite(row_height);
    let columns =
        (((width + gap) / (minimum + gap)).floor() as usize).clamp(1, max_columns.clamp(1, 64));
    let track = ((width - gap * (columns - 1) as f32) / columns as f32).max(0.0);
    let mut occupied: Vec<Vec<bool>> = Vec::new();
    let mut cells = Vec::with_capacity(spans.len());
    for span in spans {
        let w = span.columns.clamp(1, columns);
        let h = span.rows.clamp(1, 64);
        let mut row = 0;
        let col = loop {
            while occupied.len() < row + h {
                occupied.push(vec![false; columns]);
            }
            if let Some(c) = (0..=columns - w)
                .find(|&c| (row..row + h).all(|y| (c..c + w).all(|x| !occupied[y][x])))
            {
                break c;
            }
            row += 1;
        };
        for line in &mut occupied[row..row + h] {
            line[col..col + w].fill(true);
        }
        let origin = pos2(col as f32 * (track + gap), row as f32 * (row_height + gap));
        cells.push(Rect::from_min_size(
            origin,
            vec2(
                track * w as f32 + gap * (w - 1) as f32,
                row_height * h as f32 + gap * (h - 1) as f32,
            ),
        ));
    }
    GridPlan {
        columns,
        size: vec2(
            width,
            if occupied.is_empty() {
                0.0
            } else {
                occupied.len() as f32 * (row_height + gap) - gap
            },
        ),
        cells,
    }
}
pub fn grid(
    ui: &mut Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    minimum: f32,
    max_columns: usize,
    row_height: f32,
    spans: &[GridSpan],
    mut item: impl FnMut(&mut Ui, usize),
) {
    let plan = plan_grid(
        ui.available_width(),
        minimum,
        max_columns,
        row_height,
        space::SM,
        spans,
    );
    let (rect, _) = ui.allocate_exact_size(plan.size, Sense::hover());
    ui.push_id(id, |ui| {
        for (index, cell) in plan.cells.iter().enumerate() {
            let cell = cell.translate(rect.min.to_vec2());
            ui.push_id(index, |ui| {
                ui.scope_builder(egui::UiBuilder::new().max_rect(cell), |ui| {
                    ui.set_clip_rect(ui.clip_rect().intersect(cell));
                    ui.set_width(cell.width());
                    ui.set_max_height(cell.height());
                    item(ui, index);
                });
            });
        }
    });
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SectionSurface {
    #[default]
    Plain,
    Quiet,
    Selected,
}
pub fn section<R>(
    ui: &mut Ui,
    surface: SectionSurface,
    body: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
    let t = Theme::from_ui(ui);
    let fill = match surface {
        SectionSurface::Plain => t.workspace,
        SectionSurface::Quiet => t.rail,
        SectionSurface::Selected => t.selected_action,
    };
    Frame::new()
        .fill(fill)
        .inner_margin(Margin::same(geometry::CONTENT_PAD as i8))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            body(ui)
        })
}
pub fn divider(ui: &mut Ui, vertical: bool, length: f32) {
    let t = Theme::from_ui(ui);
    let size = if vertical {
        vec2(space::SM, length.max(0.0))
    } else {
        vec2(ui.available_width(), space::SM)
    };
    let (r, _) = ui.allocate_exact_size(size, Sense::hover());
    let (a, b) = if vertical {
        (r.center_top(), r.center_bottom())
    } else {
        (r.left_center(), r.right_center())
    };
    ui.painter()
        .line_segment([a, b], Stroke::new(1.0, t.rail_rim));
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn spans_fit_without_overlap_at_all_widths() {
        let spans = [
            GridSpan {
                columns: 2,
                rows: 2,
            },
            GridSpan::default(),
            GridSpan::default(),
            GridSpan {
                columns: 4,
                rows: 1,
            },
        ];
        for width in [0.0, 100.0, 360.0, 760.0, 1440.0] {
            let p = plan_grid(width, 120.0, 4, 40.0, space::SM, &spans);
            for (i, r) in p.cells.iter().enumerate() {
                assert!(r.min.x >= 0.0 && r.max.x <= width + 0.01 && r.max.y <= p.size.y + 0.01);
                for other in &p.cells[..i] {
                    assert!(!r.intersect(*other).is_positive());
                }
            }
        }
    }
    #[test]
    fn invalid_ratio_is_finite() {
        assert_eq!(aspect_size(100.0, 0.0), vec2(100.0, 100.0));
        assert_eq!(aspect_size(160.0, 2.0), vec2(160.0, 80.0));
    }
    #[test]
    fn layout_runs_children_once() {
        let ctx = egui::Context::default();
        let mut count = 0;
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            center(ui, vec2(120.0, 40.0), |_| count += 1);
            vstack(ui, |_| count += 1);
            hstack(ui, |_| count += 1);
        });
        output.textures_delta.clear();
        assert_eq!(count, 3);
    }
}
