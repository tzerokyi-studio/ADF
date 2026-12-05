use crate::{
    Theme,
    tokens::{geometry, space},
};
use egui::{Color32, Response, Sense, Stroke, Ui, pos2, vec2};
use std::f32::consts::TAU;
pub struct Series<'a> {
    pub values: &'a [f32],
    pub color: Color32,
}
pub fn line_chart(ui: &mut Ui, series: &[Series<'_>], height: f32) -> Option<usize> {
    let t = Theme::from_ui(ui);
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height.max(1.0)), Sense::hover());
    let plot = rect.shrink(space::SM);
    if !plot.is_positive() {
        return None;
    }
    let mut min = f32::INFINITY;
    let mut max = f32::NEG_INFINITY;
    for v in series
        .iter()
        .flat_map(|s| s.values.iter().copied())
        .filter(|x| x.is_finite())
    {
        min = min.min(v);
        max = max.max(v);
    }
    if !min.is_finite() {
        return None;
    }
    let scale = (max - min).max(f32::EPSILON);
    let count = series.iter().map(|s| s.values.len()).max().unwrap_or(0);
    let painter = ui.painter().with_clip_rect(plot);
    for y in [0.0, 0.5, 1.0] {
        let py = plot.top() + y * plot.height();
        painter.line_segment(
            [pos2(plot.left(), py), pos2(plot.right(), py)],
            Stroke::new(1.0, t.rail_rim),
        );
    }
    for s in series {
        for (i, window) in s.values.windows(2).enumerate() {
            if window.iter().all(|v| v.is_finite()) {
                let point = |j: usize, v: f32| {
                    pos2(
                        plot.left()
                            + j as f32 / count.saturating_sub(1).max(1) as f32 * plot.width(),
                        plot.bottom() - (v - min) / scale * plot.height(),
                    )
                };
                painter.line_segment(
                    [point(i, window[0]), point(i + 1, window[1])],
                    Stroke::new(1.5, s.color),
                );
            }
        }
    }
    response.hover_pos().filter(|p| plot.contains(*p)).map(|p| {
        let idx = (((p.x - plot.left()) / plot.width()) * count.saturating_sub(1) as f32).round()
            as usize;
        let x = plot.left() + idx as f32 / count.saturating_sub(1).max(1) as f32 * plot.width();
        painter.line_segment(
            [pos2(x, plot.top()), pos2(x, plot.bottom())],
            Stroke::new(1.0, t.focus),
        );
        idx
    })
}
pub fn stacked_bar(ui: &mut Ui, values: &[(f32, Color32)], height: f32) -> Response {
    let theme = Theme::from_ui(ui);
    let (r, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height.max(1.0)), Sense::hover());
    let sum: f64 = values
        .iter()
        .filter(|(v, _)| v.is_finite() && *v > 0.0)
        .map(|(v, _)| f64::from(*v))
        .sum();
    let fractions: Vec<_> = values
        .iter()
        .filter_map(|&(v, color)| {
            (sum > 0.0 && v.is_finite() && v > 0.0).then_some(((f64::from(v) / sum) as f32, color))
        })
        .collect();
    super::progress::stacked(ui.painter(), r, theme.rail, &fractions);
    response
}
pub fn skeleton(ui: &mut Ui, size: egui::Vec2, animated: bool, reduced: bool) -> Response {
    let theme = Theme::from_ui(ui);
    let (r, response) = ui.allocate_exact_size(size.max(egui::Vec2::ZERO), Sense::hover());
    let active = animated && !reduced && ui.style().animation_time > 0.0 && ui.is_rect_visible(r);
    let alpha = if active {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(50));
        let t = ui.input(|i| i.time) as f32;
        0.6 + 0.3 * (t * TAU).sin()
    } else {
        0.75
    };
    ui.painter()
        .rect_filled(r, space::XS, theme.selection.gamma_multiply(alpha));
    response
}
pub fn spinner(ui: &mut Ui, label: &str, active: bool, reduced: bool) -> Response {
    let theme = Theme::from_ui(ui);
    let (r, response) = ui.allocate_exact_size(
        vec2(geometry::ACTION_HEIGHT, geometry::ACTION_HEIGHT),
        Sense::hover(),
    );
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::ProgressIndicator, ui.is_enabled(), label)
    });
    let motion = active && !reduced && ui.style().animation_time > 0.0 && ui.is_rect_visible(r);
    let phase = if motion {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(33));
        (ui.input(|i| i.time) as f32 * TAU) % TAU
    } else {
        0.0
    };
    let radius = r.width() * 0.28;
    ui.painter()
        .circle_stroke(r.center(), radius, Stroke::new(2.0, theme.rail_rim));
    let points: Vec<_> = (0..=20)
        .map(|i| {
            let a = phase + TAU * 0.7 * i as f32 / 20.0;
            r.center() + vec2(a.cos(), a.sin()) * radius
        })
        .collect();
    ui.painter()
        .add(egui::Shape::line(points, Stroke::new(2.0, theme.focus)));
    response
}
