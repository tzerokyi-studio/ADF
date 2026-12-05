use super::{composition, flat, selection as choices};
use crate::{
    Theme,
    tokens::{space, text},
};
use egui::{Align2, Color32, FontId, Rect, Response, RichText, Sense, Ui, pos2, vec2};

pub const ROW_HEIGHT: f32 = 36.0;
pub const ROW_GAP: f32 = space::XS;
pub const CAPSULE_HEIGHT: f32 = ROW_HEIGHT - ROW_GAP;
pub const ICON_INK: f32 = 18.0;
pub const CONTENT_INSET: f32 = space::MD;
pub const LABEL_GAP: f32 = space::SM;

#[derive(Debug, Clone, Copy)]
pub struct RowGeometry {
    pub capsule: Rect,
    pub icon: Rect,
    pub label: Rect,
}

pub fn geometry(row: Rect) -> Option<RowGeometry> {
    if row.width() < 2.0 * CONTENT_INSET + ICON_INK || row.height() + 0.01 < CAPSULE_HEIGHT {
        return None;
    }
    let icon = Rect::from_center_size(
        pos2(row.left() + CONTENT_INSET + ICON_INK * 0.5, row.center().y),
        vec2(ICON_INK, ICON_INK),
    );
    let right = row.right() - CONTENT_INSET;
    let left = (icon.right() + LABEL_GAP).min(right);
    Some(RowGeometry {
        capsule: row,
        icon,
        label: Rect::from_min_max(pos2(left, row.top()), pos2(right, row.bottom())),
    })
}

pub fn selection(ui: &Ui, rail: Rect, local_y: f32, height: f32, theme: Theme) {
    let capsule = Rect::from_min_size(rail.min + vec2(0.0, local_y), vec2(rail.width(), height));
    ui.painter()
        .with_clip_rect(rail.intersect(ui.clip_rect()))
        .rect_filled(capsule, height * 0.5, theme.selection);
}

pub const GROUP_HEIGHT: f32 = 30.0;
pub const GROUP_RULE_MAX: f32 = 48.0;

pub fn group_rule(rect: Rect, label_width: f32) -> Option<[egui::Pos2; 2]> {
    let start = rect.left() + CONTENT_INSET + label_width + LABEL_GAP;
    let end = (start + GROUP_RULE_MAX).min(rect.right() - CONTENT_INSET);
    (end - start >= space::SM).then(|| [pos2(start, rect.center().y), pos2(end, rect.center().y)])
}

pub fn group_heading(ui: &Ui, rect: Rect, label: &str, theme: Theme) {
    let font = FontId::proportional(text::CAPTION);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font, theme.muted);
    let width = galley.size().x;
    let p = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    p.galley(
        pos2(
            rect.left() + CONTENT_INSET,
            rect.center().y - galley.size().y * 0.5,
        ),
        galley,
        theme.muted,
    );
    if let Some(mut ends) = group_rule(rect, width) {
        let ppp = ui.ctx().pixels_per_point();
        let y = ((ends[0].y * ppp).floor() + 0.5) / ppp;
        ends[0].y = y;
        ends[1].y = y;
        p.line_segment(
            ends,
            egui::Stroke::new(1.0 / ppp, theme.muted.gamma_multiply(0.35)),
        );
    }
}

pub fn row(
    ui: &Ui,
    rect: Rect,
    id: egui::Id,
    label: &str,
    selected: bool,
    theme: Theme,
    paint_icon: impl FnOnce(&Ui, Rect, Color32),
) -> Option<Response> {
    let geom = geometry(rect)?;
    let response = ui.interact(rect, id, Sense::click());
    let enabled = ui.is_enabled() && response.enabled();
    response
        .widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, enabled, selected, label));
    if enabled && !selected && response.hovered() {
        ui.painter()
            .rect_filled(geom.capsule, rect.height() * 0.5, theme.hover);
    }
    let ink = if !enabled {
        theme.disabled
    } else if selected || response.hovered() || response.has_focus() {
        theme.ink
    } else {
        theme.muted
    };
    paint_icon(ui, geom.icon, ink);
    if geom.label.is_positive() {
        ui.painter()
            .with_clip_rect(geom.label.intersect(ui.clip_rect()))
            .text(
                geom.label.left_center(),
                Align2::LEFT_CENTER,
                label,
                FontId::proportional(text::BODY),
                ink,
            );
    }
    if enabled && response.has_focus() {
        ui.painter().rect_stroke(
            rect.shrink(2.0),
            rect.height() * 0.5,
            egui::Stroke::new(1.0, theme.focus),
            egui::StrokeKind::Inside,
        );
    }
    Some(response)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn icon_never_touches_capsule_and_label_clips_at_right() {
        for width in [42.0, 72.0, 128.0, 208.0, 340.0] {
            let rect = Rect::from_min_size(pos2(17.0, 41.0), vec2(width, CAPSULE_HEIGHT));
            let g = geometry(rect).unwrap();
            assert_eq!(g.icon.left() - g.capsule.left(), CONTENT_INSET);
            assert_eq!(g.icon.center().y, g.capsule.center().y);
            assert_eq!(g.capsule.right() - g.label.right(), CONTENT_INSET);
            assert!(g.label.left() >= g.icon.right());
            if g.label.is_positive() {
                assert!(g.label.left() - g.icon.right() >= LABEL_GAP);
            }
        }
        assert!(
            geometry(Rect::from_min_size(
                egui::Pos2::ZERO,
                vec2(32.0, ROW_HEIGHT)
            ))
            .is_none()
        );
    }
    #[test]
    fn actual_capsule_height_renders_icon_and_label() {
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(400.0, 200.0))),
                ..Default::default()
            },
            |ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(208.0, CAPSULE_HEIGHT), Sense::hover());
                let mut painted = false;
                let response = row(
                    ui,
                    rect,
                    ui.scope_id().with("regression"),
                    "Overview",
                    true,
                    Theme::from_ui(ui),
                    |_, _, _| painted = true,
                );
                assert!(response.is_some() && painted);
            },
        );
        fn contains_label(shape: &egui::Shape) -> bool {
            match shape {
                egui::Shape::Text(t) => t.galley.job.text == "Overview",
                egui::Shape::Vec(shapes) => shapes.iter().any(contains_label),
                _ => false,
            }
        }
        assert!(
            output
                .shapes
                .iter()
                .any(|s| s.clip_rect.is_positive() && contains_label(&s.shape))
        );
        output.textures_delta.clear();
    }

    #[test]
    fn group_rule_is_short_and_does_not_touch_label_or_edge() {
        let rect = Rect::from_min_size(pos2(10.0, 20.0), vec2(208.0, GROUP_HEIGHT));
        let [a, b] = group_rule(rect, 45.0).unwrap();
        assert_eq!(a.x, rect.left() + CONTENT_INSET + 45.0 + LABEL_GAP);
        assert!(b.x - a.x <= GROUP_RULE_MAX && b.x <= rect.right() - CONTENT_INSET);
        assert!(group_rule(rect, 190.0).is_none());
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Number(usize),
    Gap,
}
pub fn page_range(current: usize, total: usize, siblings: usize) -> Vec<Page> {
    if total == 0 {
        return vec![];
    }
    let current = current.clamp(1, total);
    let siblings = siblings.min(8);
    let mut ids = vec![1, total];
    ids.extend(
        current.saturating_sub(siblings).max(1)..=current.saturating_add(siblings).min(total),
    );
    ids.sort_unstable();
    ids.dedup();
    let mut result = vec![];
    let mut last = 0;
    for n in ids {
        if last != 0 && n - last > 1 {
            if n - last == 2 {
                result.push(Page::Number(last + 1));
            } else {
                result.push(Page::Gap);
            }
        }
        result.push(Page::Number(n));
        last = n;
    }
    result
}
pub fn pagination(ui: &mut Ui, page: &mut usize, total: usize, previous: &str, next: &str) -> bool {
    if total == 0 {
        return false;
    }
    *page = (*page).clamp(1, total);
    let before = *page;
    let theme = Theme::from_ui(ui);
    ui.horizontal_wrapped(|ui| {
        if ui
            .add_enabled_ui(*page > 1, |ui| flat::action(ui, previous, theme))
            .inner
            .clicked()
        {
            *page -= 1;
        }
        for entry in page_range(*page, total, 1) {
            match entry {
                Page::Number(n) => {
                    if flat::selection_row(ui, n == *page, n.to_string(), theme).clicked() {
                        *page = n;
                    }
                }
                Page::Gap => {
                    ui.label("…");
                }
            }
        }
        if ui
            .add_enabled_ui(*page < total, |ui| flat::action(ui, next, theme))
            .inner
            .clicked()
        {
            *page += 1;
        }
    });
    before != *page
}
pub fn stepper(
    ui: &mut Ui,
    steps: &[choices::OptionItem<'_>],
    active: &mut usize,
    vertical: bool,
) -> bool {
    let t = Theme::from_ui(ui);
    let before = *active;
    composition::stack(
        ui,
        if vertical {
            composition::Flow::Vertical
        } else {
            composition::Flow::Wrap
        },
        space::SM,
        |ui| {
            for (i, step) in steps.iter().enumerate() {
                ui.push_id(step.id, |ui| {
                    let label = format!("{}  {}", i + 1, step.label);
                    if ui
                        .add_enabled_ui(!step.disabled, |ui| {
                            flat::selection_row(ui, i == *active, label, t)
                        })
                        .inner
                        .clicked()
                    {
                        *active = i;
                    }
                });
            }
        },
    );
    before != *active
}
pub fn breadcrumbs(ui: &mut Ui, items: &[choices::OptionItem<'_>]) -> Option<String> {
    let t = Theme::from_ui(ui);
    let mut selected = None;
    ui.horizontal_wrapped(|ui| {
        for (i, item) in items.iter().enumerate() {
            if i > 0 {
                ui.label(RichText::new("/").color(t.muted));
            }
            if i + 1 == items.len() {
                ui.label(RichText::new(item.label).strong());
            } else if ui
                .add_enabled_ui(!item.disabled, |ui| flat::action(ui, item.label, t))
                .inner
                .clicked()
            {
                selected = Some(item.id.to_owned());
            }
        }
    });
    selected
}
pub struct OutlineItem<'a> {
    pub id: &'a str,
    pub label: &'a str,
    pub level: u8,
}
pub fn outline(ui: &mut Ui, items: &[OutlineItem<'_>], active: Option<&str>) -> Option<String> {
    let theme = Theme::from_ui(ui);
    let mut selected = None;
    for item in items {
        ui.horizontal(|ui| {
            ui.add_space(f32::from(item.level.min(6)) * space::SM);
            if ui
                .push_id(item.id, |ui| {
                    flat::selection_row(ui, active == Some(item.id), item.label, theme)
                })
                .inner
                .clicked()
            {
                selected = Some(item.id.to_owned());
            }
        });
    }
    selected
}
pub fn metadata_list(ui: &mut Ui, items: &[(&str, &str)], stacked: bool) {
    let theme = Theme::from_ui(ui);
    if stacked {
        for (label, value) in items {
            ui.label(RichText::new(*label).size(text::CAPTION).color(theme.muted));
            ui.label(*value);
            ui.add_space(space::XS);
        }
    } else {
        egui::Grid::new(ui.scope_id().with("metadata-grid"))
            .num_columns(2)
            .spacing(vec2(space::MD, space::SM))
            .show(ui, |ui| {
                for (label, value) in items {
                    ui.label(RichText::new(*label).size(text::CAPTION).color(theme.muted));
                    ui.label(*value);
                    ui.end_row();
                }
            });
    }
}
pub struct ToolbarItem<'a> {
    pub id: &'a str,
    pub label: &'a str,
    pub disabled: bool,
}
pub fn toolbar(ui: &mut Ui, groups: [&[ToolbarItem<'_>]; 3]) -> Option<String> {
    let theme = Theme::from_ui(ui);
    let font = egui::FontId::proportional(text::BODY);
    let sizes = groups.map(|items| {
        items
            .iter()
            .map(|i| {
                ui.painter()
                    .layout_no_wrap(i.label.to_owned(), font.clone(), theme.ink)
                    .size()
                    .x
                    + flat::ACTION_PADDING * 2.0
            })
            .sum::<f32>()
            + space::SM * items.len().saturating_sub(1) as f32
    });
    let available = ui.available_width();
    let mut selected = None;
    let mut draw = |ui: &mut Ui, items: &[ToolbarItem<'_>]| {
        for i in items {
            if ui
                .push_id(i.id, |ui| {
                    ui.add_enabled_ui(!i.disabled, |ui| flat::action(ui, i.label, theme))
                        .inner
                })
                .inner
                .clicked()
            {
                selected = Some(i.id.to_owned());
            }
        }
    };
    if sizes[0] + space::SM <= available / 2.0 - sizes[1] / 2.0
        && sizes[2] + space::SM <= available / 2.0 - sizes[1] / 2.0
    {
        let (r, _) = ui.allocate_exact_size(vec2(available, flat::ACTION_HEIGHT), Sense::hover());
        for (i, items) in groups.iter().enumerate() {
            let x = match i {
                0 => r.left(),
                1 => r.center().x - sizes[i] / 2.0,
                _ => r.right() - sizes[i],
            };
            let area =
                egui::Rect::from_min_size(egui::pos2(x, r.top()), vec2(sizes[i], r.height()));
            ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
                ui.set_clip_rect(ui.clip_rect().intersect(area));
                ui.horizontal(|ui| draw(ui, items));
            });
        }
    } else {
        ui.horizontal_wrapped(|ui| {
            for items in groups {
                draw(ui, items);
            }
        });
    }
    selected
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapPaging {
    Item,
    View,
}
pub fn snap_target(
    index: usize,
    count: usize,
    delta: f32,
    stride: usize,
    mode: SnapPaging,
) -> usize {
    if count == 0 {
        return 0;
    }
    let i = index.min(count - 1);
    if !delta.is_finite() || delta.abs() < space::MD {
        return i;
    }
    let step = if mode == SnapPaging::Item {
        1
    } else {
        stride.max(1)
    };
    if delta < 0.0 {
        i.saturating_add(step).min(count - 1)
    } else {
        i.saturating_sub(step)
    }
}
pub fn carousel(
    ui: &mut Ui,
    index: &mut usize,
    count: usize,
    height: f32,
    previous: &str,
    next: &str,
    mut content: impl FnMut(&mut Ui, usize),
) -> bool {
    if count == 0 {
        return false;
    }
    *index = (*index).min(count - 1);
    let before = *index;
    let t = Theme::from_ui(ui);
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height.max(1.0)), Sense::drag());
    ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
        ui.set_clip_rect(ui.clip_rect().intersect(rect));
        ui.set_width(rect.width());
        ui.set_max_height(rect.height());
        content(ui, *index);
    });
    let id = response.id.with("drag");
    if response.drag_started() {
        ui.ctx().data_mut(|d| d.insert_temp(id, 0.0_f32));
    }
    if let Some(delta) = response.total_drag_delta() {
        ui.ctx().data_mut(|d| d.insert_temp(id, delta.x));
    }
    if response.drag_stopped() {
        let delta = ui.ctx().data(|d| d.get_temp::<f32>(id)).unwrap_or(0.0);
        *index = snap_target(*index, count, delta, 1, SnapPaging::Item);
    }
    ui.horizontal_wrapped(|ui| {
        if ui
            .add_enabled_ui(*index > 0, |ui| flat::action(ui, previous, t))
            .inner
            .clicked()
        {
            *index -= 1;
        }
        ui.label(format!("{} / {count}", *index + 1));
        if ui
            .add_enabled_ui(*index + 1 < count, |ui| flat::action(ui, next, t))
            .inner
            .clicked()
        {
            *index += 1;
        }
    });
    before != *index
}
pub fn resize_handle(
    ui: &mut Ui,
    size: &mut f32,
    bounds: std::ops::RangeInclusive<f32>,
    vertical: bool,
    length: f32,
    label: &str,
) -> Response {
    let t = Theme::from_ui(ui);
    let rsize = if vertical {
        vec2(length.max(1.0), space::MD)
    } else {
        vec2(space::MD, length.max(1.0))
    };
    let (rect, r) = ui.allocate_exact_size(rsize, Sense::click_and_drag());
    let cursor = if vertical {
        egui::CursorIcon::ResizeVertical
    } else {
        egui::CursorIcon::ResizeHorizontal
    };
    let r = r.on_hover_cursor(cursor);
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Splitter, ui.is_enabled(), label));
    let delta = if vertical {
        r.drag_delta().y
    } else {
        r.drag_delta().x
    };
    let mut change = if r.dragged() { delta } else { 0.0 };
    if r.has_focus() {
        let (minus, plus) = if vertical {
            (egui::Key::ArrowUp, egui::Key::ArrowDown)
        } else {
            (egui::Key::ArrowLeft, egui::Key::ArrowRight)
        };
        if ui.input(|i| i.key_pressed(minus)) {
            change -= space::SM;
        }
        if ui.input(|i| i.key_pressed(plus)) {
            change += space::SM;
        }
    }
    if change != 0.0
        && bounds.start().is_finite()
        && bounds.end().is_finite()
        && bounds.start() <= bounds.end()
    {
        *size = (*size + change).clamp(*bounds.start(), *bounds.end());
    }
    let (a, b) = if vertical {
        (rect.left_center(), rect.right_center())
    } else {
        (rect.center_top(), rect.center_bottom())
    };
    ui.painter().line_segment(
        [a, b],
        egui::Stroke::new(
            1.0,
            if r.hovered() || r.dragged() {
                t.focus
            } else {
                t.rail_rim
            },
        ),
    );
    r
}
#[cfg(test)]
mod paging_tests {
    use super::*;
    #[test]
    fn paging_bounds() {
        assert_eq!(
            page_range(5, 10, 1),
            vec![
                Page::Number(1),
                Page::Gap,
                Page::Number(4),
                Page::Number(5),
                Page::Number(6),
                Page::Gap,
                Page::Number(10)
            ]
        );
        assert_eq!(snap_target(0, 3, 20.0, 1, SnapPaging::Item), 0);
        assert_eq!(snap_target(1, 3, -20.0, 1, SnapPaging::Item), 2);
    }
}
