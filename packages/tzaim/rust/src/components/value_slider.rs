use crate::{Theme, motion::held_scale, tokens::space};
use egui::{Rect, Response, Ui, pos2, vec2};
use std::ops::RangeInclusive;
pub const ROW_HEIGHT: f32 = 22.0;
pub const RAIL_HEIGHT: f32 = 4.0;
pub const THUMB_WIDTH: f32 = 7.0;
pub const THUMB_HEIGHT: f32 = 14.0;
pub const THUMB_RADIUS: f32 = 1.0;
const ASPECT: f32 = 0.5;
const PRESS_SECONDS: f32 = 0.10;

#[derive(Clone, Copy, Debug)]
pub struct Geometry {
    pub rail: Rect,
    pub fill: Rect,
    pub thumb: Rect,
}

pub fn fraction(value: f64, start: f64, end: f64) -> f32 {
    if !value.is_finite() || !start.is_finite() || !end.is_finite() || start == end {
        return 0.0;
    }
    ((value - start) / (end - start)).clamp(0.0, 1.0) as f32
}

pub fn logarithmic_fraction(value: f64, start: f64, end: f64) -> Option<f32> {
    if !value.is_finite()
        || !start.is_finite()
        || !end.is_finite()
        || start <= 0.0
        || end <= 0.0
        || start == end
    {
        return None;
    }
    let value = value.clamp(start.min(end), start.max(end));
    let (start, end) = (start.log10(), end.log10());
    let span = end - start;
    if span == 0.0 {
        return None;
    }
    Some(((value.log10() - start) / span).clamp(0.0, 1.0) as f32)
}

pub fn geometry(hit: Rect, fraction: f32, hold: f32) -> Geometry {
    let inset = (hit.height() / 2.5 * ASPECT).min(hit.width() * 0.5);
    let left = hit.left() + inset;
    let right = hit.right() - inset;
    let t = if fraction.is_finite() {
        fraction.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let x = egui::lerp(left..=right, t);
    let rail = Rect::from_center_size(hit.center(), vec2((right - left).max(0.0), RAIL_HEIGHT));
    let fill = super::progress::fill_rect(rail, t)
        .unwrap_or_else(|| Rect::from_min_max(rail.min, pos2(rail.left(), rail.bottom())));
    let scale = held_scale(hold);
    let size = vec2(THUMB_WIDTH.min(hit.width()), THUMB_HEIGHT.min(hit.height())) * scale;
    let thumb = Rect::from_center_size(pos2(x, rail.center().y), size);
    Geometry { rail, fill, thumb }
}

pub fn show<T: egui::emath::Numeric>(
    ui: &mut Ui,
    value: &mut T,
    range: RangeInclusive<T>,
    step: Option<f64>,
    label: &str,
    width: f32,
    theme: Theme,
) -> Response {
    show_scaled(ui, value, (range, false), step, label, width, theme)
}

pub fn show_logarithmic<T: egui::emath::Numeric>(
    ui: &mut Ui,
    value: &mut T,
    range: RangeInclusive<T>,
    step: Option<f64>,
    label: &str,
    width: f32,
    theme: Theme,
) -> Option<Response> {
    logarithmic_fraction(value.to_f64(), range.start().to_f64(), range.end().to_f64())?;
    Some(show_scaled(
        ui,
        value,
        (range, true),
        step,
        label,
        width,
        theme,
    ))
}

fn show_scaled<T: egui::emath::Numeric>(
    ui: &mut Ui,
    value: &mut T,
    scale: (RangeInclusive<T>, bool),
    step: Option<f64>,
    label: &str,
    width: f32,
    theme: Theme,
) -> Response {
    let (range, logarithmic) = scale;
    let start = range.start().to_f64();
    let end = range.end().to_f64();
    let response = ui
        .scope(|ui| {
            let style = ui.style_mut();
            style.spacing.slider_width = width.max(space::XXL);
            style.spacing.interact_size.y = ROW_HEIGHT;
            style.spacing.slider_rail_height = RAIL_HEIGHT;
            style.visuals.selection.bg_fill = egui::Color32::TRANSPARENT;
            for widget in [
                &mut style.visuals.widgets.inactive,
                &mut style.visuals.widgets.hovered,
                &mut style.visuals.widgets.active,
                &mut style.visuals.widgets.noninteractive,
            ] {
                widget.bg_fill = egui::Color32::TRANSPARENT;
                widget.weak_bg_fill = egui::Color32::TRANSPARENT;
                widget.bg_stroke = egui::Stroke::NONE;
                widget.fg_stroke = egui::Stroke::NONE;
                widget.expansion = 0.0;
            }
            let mut slider = egui::Slider::new(value, range)
                .logarithmic(logarithmic)
                .show_value(false)
                .handle_shape(egui::style::HandleShape::Rect {
                    aspect_ratio: ASPECT,
                })
                .trailing_fill(false);
            if let Some(step) = step {
                slider = slider.step_by(step);
            }
            ui.add(slider)
        })
        .inner;
    response.widget_info(|| egui::WidgetInfo::slider(ui.is_enabled(), value.to_f64(), label));
    let pressed = ui.is_enabled() && response.is_pointer_button_down_on();
    let hold = if ui.style().animation_time <= 0.0 {
        if pressed { 1.0 } else { 0.0 }
    } else {
        ui.ctx()
            .animate_bool_with_time(response.id.with("thumb-hold"), pressed, PRESS_SECONDS)
    };
    let fraction = if logarithmic {
        logarithmic_fraction(value.to_f64(), start, end).unwrap_or(0.0)
    } else {
        fraction(value.to_f64(), start, end)
    };
    let g = geometry(response.rect, fraction, hold);
    let painter = ui.painter();
    let opacity = if ui.is_enabled() { 1.0 } else { 0.5 };
    super::progress::paint(
        painter,
        g.rail,
        fraction,
        theme.rail.gamma_multiply(opacity),
        theme.focus.gamma_multiply(opacity),
    );
    let emphasized = response.hovered() || pressed || response.has_focus();
    let ink = if emphasized { theme.ink } else { theme.muted };
    painter.rect_filled(g.thumb, THUMB_RADIUS, ink.gamma_multiply(opacity));
    if response.has_focus() && ui.is_enabled() {
        painter.rect_stroke(
            response.rect,
            space::XS,
            egui::Stroke::new(1.0, theme.focus),
            egui::StrokeKind::Inside,
        );
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn thin_thumb_fill_and_hold_keep_same_value_position() {
        let hit = Rect::from_min_size(pos2(10.0, 30.0), vec2(240.0, ROW_HEIGHT));
        for t in [0.0, 0.25, 0.5, 1.0] {
            let a = geometry(hit, t, 0.0);
            let b = geometry(hit, t, 1.0);
            assert!((a.thumb.height() / a.thumb.width() - 2.0).abs() < 0.001);
            assert!(a.thumb.width() < a.thumb.height());
            assert_eq!(a.thumb.center(), b.thumb.center());
            assert!(b.thumb.height() < a.thumb.height());
            assert_eq!(a.rail, b.rail);
            assert_eq!(a.fill, b.fill);
            assert!((a.fill.width() - a.rail.width() * t).abs() < 0.001);
            assert!(hit.contains(a.thumb.min) && hit.contains(a.thumb.max));
        }
        assert_eq!(fraction(1.0, 1.0, 1.0), 0.0);
        assert_eq!(fraction(0.0, 10.0, 0.0), 1.0);
    }

    #[test]
    fn logarithmic_rail_matches_decades_and_reversed_range() {
        assert_eq!(logarithmic_fraction(1.0, 1.0, 1000.0), Some(0.0));
        assert_eq!(logarithmic_fraction(10.0, 1.0, 1000.0), Some(1.0 / 3.0));
        assert_eq!(logarithmic_fraction(100.0, 1.0, 1000.0), Some(2.0 / 3.0));
        assert_eq!(logarithmic_fraction(100.0, 1000.0, 1.0), Some(1.0 / 3.0));
        assert_eq!(logarithmic_fraction(1000.0, 1.0, 1000.0), Some(1.0));
        assert_eq!(logarithmic_fraction(1.0, 0.0, 100.0), None);
    }
}
