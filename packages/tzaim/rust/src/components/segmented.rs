use crate::{Theme, materials::paint_segment_rail, tokens};
use egui::{
    Align2, Color32, EventFilter, FontId, Id, Key, Modifiers, Painter, Pos2, Rect, Response, Role,
    Sense, Stroke, StrokeKind, Ui, UiBuilder, WidgetInfo, pos2, vec2,
};

pub type IconPainter = fn(&Painter, Pos2, f32, Color32);

#[derive(Clone, Copy)]
pub struct Segment<'a> {
    pub key: &'a str,
    pub label: &'a str,
    pub icon: Option<IconPainter>,
    pub disabled: bool,
}

impl<'a> Segment<'a> {
    pub fn new(key: &'a str, label: &'a str) -> Self {
        Self {
            key,
            label,
            icon: None,
            disabled: false,
        }
    }

    pub fn icon(mut self, painter: IconPainter) -> Self {
        self.icon = Some(painter);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

pub struct SegmentResponse {
    pub changed: bool,
    pub overflow: bool,
    pub compact: bool,
    pub segments: Vec<Response>,
}

pub struct SegmentedControl<'a> {
    pub id: Id,
    pub label: &'a str,
    pub items: &'a [Segment<'a>],
    pub theme: Option<Theme>,
    pub reduced_motion: bool,
}

fn rail_width(widths: &[f32], gap: f32) -> f32 {
    widths.iter().sum::<f32>()
        + gap * widths.len().saturating_sub(1) as f32
        + 2.0 * tokens::RAIL_INSET_X
}

#[derive(Debug, PartialEq)]
enum Layout {
    Normal,
    Compact,
    Overflow,
}

fn choose_layout(widths: &[f32], icons: bool, available: f32) -> Layout {
    if rail_width(widths, tokens::SEGMENT_GAP) <= available {
        Layout::Normal
    } else if icons
        && rail_width(
            &vec![tokens::SEGMENT_COMPACT_WIDTH; widths.len()],
            tokens::SEGMENT_COMPACT_GAP,
        ) <= available
    {
        Layout::Compact
    } else {
        Layout::Overflow
    }
}

fn next_enabled(enabled: &[bool], focused: usize, step: isize) -> Option<usize> {
    let len = enabled.len();
    if len == 0 || focused >= len {
        return None;
    }
    (1..=len)
        .map(|offset| (focused as isize + step * offset as isize).rem_euclid(len as isize) as usize)
        .find(|&index| enabled[index])
}

fn keyboard_target(ui: &mut Ui, focused: usize, enabled: &[bool]) -> Option<usize> {
    ui.input_mut(|input| {
        if input.consume_key(Modifiers::NONE, Key::ArrowRight) {
            next_enabled(enabled, focused, 1)
        } else if input.consume_key(Modifiers::NONE, Key::ArrowLeft) {
            next_enabled(enabled, focused, -1)
        } else if input.consume_key(Modifiers::NONE, Key::Home) {
            enabled.iter().position(|value| *value)
        } else if input.consume_key(Modifiers::NONE, Key::End) {
            enabled.iter().rposition(|value| *value)
        } else {
            None
        }
    })
}

impl<'a> SegmentedControl<'a> {
    pub fn new(id: Id, label: &'a str, items: &'a [Segment<'a>]) -> Self {
        Self {
            id,
            label,
            items,
            theme: None,
            reduced_motion: false,
        }
    }

    pub fn show(self, ui: &mut Ui, selected: &mut usize) -> SegmentResponse {
        let theme = self.theme.unwrap_or_else(|| Theme::from_ui(ui));
        let font = FontId::proportional(tokens::CAPTION_SIZE);
        let widths: Vec<_> = self
            .items
            .iter()
            .map(|item| {
                let text = ui
                    .painter()
                    .layout_no_wrap(item.label.to_owned(), font.clone(), theme.ink)
                    .size()
                    .x;
                let icon = if item.icon.is_some() {
                    tokens::ICON_SIZE + tokens::ICON_GAP
                } else {
                    0.0
                };
                (text + icon + 2.0 * tokens::SEGMENT_PADDING).max(tokens::SEGMENT_HEIGHT)
            })
            .collect();
        let layout = choose_layout(
            &widths,
            self.items.iter().all(|item| item.icon.is_some()),
            ui.available_width(),
        );
        if self.items.is_empty() || layout == Layout::Overflow {
            return SegmentResponse {
                changed: false,
                overflow: !self.items.is_empty(),
                compact: false,
                segments: Vec::new(),
            };
        }
        let compact = layout == Layout::Compact;
        let widths = if compact {
            vec![tokens::SEGMENT_COMPACT_WIDTH; widths.len()]
        } else {
            widths
        };
        let gap = if compact {
            tokens::SEGMENT_COMPACT_GAP
        } else {
            tokens::SEGMENT_GAP
        };
        ui.scope_builder(
            UiBuilder::new()
                .id_salt(self.id)
                .sense(Sense::hover())
                .accessibility_role(Role::RadioGroup)
                .accessibility_label(self.label.to_owned()),
            |ui| {
                let (rail, _) = ui.allocate_exact_size(
                    vec2(
                        rail_width(&widths, gap),
                        tokens::SEGMENT_HEIGHT + 2.0 * tokens::RAIL_INSET_Y,
                    ),
                    Sense::hover(),
                );
                let mut x = rail.left() + tokens::RAIL_INSET_X;
                let rects: Vec<_> = widths
                    .iter()
                    .map(|width| {
                        let rect = Rect::from_min_size(
                            pos2(x, rail.top() + tokens::RAIL_INSET_Y),
                            vec2(*width, tokens::SEGMENT_HEIGHT),
                        );
                        x += width + gap;
                        rect
                    })
                    .collect();
                let enabled: Vec<_> = self
                    .items
                    .iter()
                    .map(|item| ui.is_enabled() && !item.disabled)
                    .collect();
                let mut responses: Vec<_> = self
                    .items
                    .iter()
                    .zip(&rects)
                    .zip(&enabled)
                    .map(|((item, rect), enabled)| {
                        let sense = if *enabled {
                            Sense::click()
                        } else {
                            Sense::hover()
                        };
                        ui.interact(*rect, ui.make_persistent_id(item.key), sense)
                    })
                    .collect();
                let before = *selected;
                if let Some(index) = responses
                    .iter()
                    .enumerate()
                    .position(|(index, response)| enabled[index] && response.clicked())
                {
                    *selected = index;
                } else if let Some(focused) = responses.iter().position(Response::has_focus) {
                    ui.ctx().memory_mut(|memory| {
                        memory.set_focus_lock_filter(
                            responses[focused].id,
                            EventFilter {
                                horizontal_arrows: true,
                                ..Default::default()
                            },
                        );
                    });
                    if let Some(index) = keyboard_target(ui, focused, &enabled) {
                        *selected = index;
                        ui.ctx()
                            .memory_mut(|memory| memory.request_focus(responses[index].id));
                    }
                }
                let changed = *selected != before;
                if changed {
                    responses[*selected].mark_changed();
                    ui.ctx().request_repaint();
                }
                let target = rects
                    .get(*selected)
                    .map(|rect| (ui.make_persistent_id(self.items[*selected].key), *rect));
                paint_segment_rail(
                    ui,
                    ui.make_persistent_id("rail"),
                    rail,
                    target,
                    theme,
                    1.0,
                    self.reduced_motion,
                );
                for (index, ((item, rect), response)) in
                    self.items.iter().zip(&rects).zip(&responses).enumerate()
                {
                    let active = index == *selected;
                    response.widget_info(|| {
                        WidgetInfo::selected(Role::RadioButton, enabled[index], active, item.label)
                    });
                    let highlighted =
                        enabled[index] && (response.hovered() || response.has_focus());
                    let hover = crate::theme::state_progress(
                        ui,
                        response.id.with("hover"),
                        highlighted,
                        self.reduced_motion,
                    );
                    let painter = ui.painter().with_clip_rect(*rect);
                    if !active && hover > 0.0 {
                        painter.rect_filled(
                            rect.shrink(1.0),
                            9.0,
                            theme.hover.gamma_multiply(hover),
                        );
                    }
                    if response.has_focus() {
                        painter.rect_stroke(
                            rect.shrink(1.0),
                            9.0,
                            Stroke::new(1.0, theme.focus),
                            StrokeKind::Inside,
                        );
                    }
                    let ink = if !enabled[index] {
                        theme.disabled
                    } else if active || highlighted {
                        theme.ink
                    } else {
                        theme.muted
                    };
                    if let Some(icon) = item.icon {
                        let text_width = if compact {
                            0.0
                        } else {
                            painter
                                .layout_no_wrap(item.label.to_owned(), font.clone(), ink)
                                .size()
                                .x
                        };
                        let center = if compact {
                            rect.center()
                        } else {
                            pos2(
                                rect.center().x - (text_width + tokens::ICON_GAP) / 2.0,
                                rect.center().y,
                            )
                        };
                        icon(&painter, center, tokens::ICON_SIZE, ink);
                        if !compact {
                            painter.text(
                                pos2(
                                    center.x + tokens::ICON_SIZE / 2.0 + tokens::ICON_GAP,
                                    center.y,
                                ),
                                Align2::LEFT_CENTER,
                                item.label,
                                font.clone(),
                                ink,
                            );
                        }
                    } else {
                        painter.text(
                            rect.center(),
                            Align2::CENTER_CENTER,
                            item.label,
                            font.clone(),
                            ink,
                        );
                    }
                }
                SegmentResponse {
                    changed,
                    overflow: false,
                    compact,
                    segments: responses,
                }
            },
        )
        .inner
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_get_unequal_cells_and_compact_fallback_is_bounded() {
        let widths = [40.0, 85.0, 60.0];
        assert_eq!(rail_width(&widths, 4.0), 197.0);
        assert_eq!(choose_layout(&widths, true, 197.0), Layout::Normal);
        assert_eq!(choose_layout(&widths, true, 100.0), Layout::Compact);
        assert_eq!(choose_layout(&widths, true, 40.0), Layout::Overflow);
        assert_eq!(choose_layout(&widths, false, 100.0), Layout::Overflow);
    }

    #[test]
    fn radio_navigation_skips_disabled_and_wraps() {
        let enabled = [true, false, true];
        assert_eq!(next_enabled(&enabled, 0, 1), Some(2));
        assert_eq!(next_enabled(&enabled, 0, -1), Some(2));
        assert_eq!(next_enabled(&enabled, 2, 1), Some(0));
        assert_eq!(next_enabled(&[false, false], 0, 1), None);
    }
}
