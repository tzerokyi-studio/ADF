
use std::borrow::Cow;

use super::{
    feedback_theme::ThemeMode,
    text_layout::{caption_y, ellipsize},
};
use egui::{
    Align2, Color32, CornerRadius, CursorIcon, FontId, Rect, Response, Role, Sense, Stroke,
    StrokeKind, Ui, UiBuilder, WidgetInfo, pos2, vec2,
};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ListDensity {
    Compact,
    #[default]
    Balanced,
    Spacious,
}

impl ListDensity {
    fn row_height(self, has_description: bool, interactive: bool) -> f32 {
        let base: f32 = match self {
            Self::Compact => 36.0,
            Self::Balanced => 48.0,
            Self::Spacious => 60.0,
        };
        (base + if has_description { 14.0 } else { 0.0 }).max(if interactive { 44.0 } else { 0.0 })
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ListMarker {
    #[default]
    None,
    Disc,
    Circle,
    Decimal,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ListEdge {
    #[default]
    Padded,
    Flush,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListItem<'a> {
    pub key: Cow<'a, str>,
    pub label: Cow<'a, str>,
    pub description: Option<Cow<'a, str>>,
    pub trailing: Option<Cow<'a, str>>,
    pub interactive: bool,
    pub disabled: bool,
    pub selected: bool,
}

impl<'a> ListItem<'a> {
    #[must_use]
    pub fn new(key: impl Into<Cow<'a, str>>, label: impl Into<Cow<'a, str>>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            description: None,
            trailing: None,
            interactive: false,
            disabled: false,
            selected: false,
        }
    }

    #[must_use]
    pub fn description(mut self, value: impl Into<Cow<'a, str>>) -> Self {
        self.description = Some(value.into());
        self
    }

    #[must_use]
    pub fn trailing(mut self, value: impl Into<Cow<'a, str>>) -> Self {
        self.trailing = Some(value.into());
        self
    }

    #[must_use]
    pub fn interactive(mut self, value: bool) -> Self {
        self.interactive = value;
        self
    }

    #[must_use]
    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }

    #[must_use]
    pub fn selected(mut self, value: bool) -> Self {
        self.selected = value;
        self
    }
}

#[derive(Debug)]
pub struct ListResponse {
    pub items: usize,
    pub row_rects: Vec<Rect>,
    pub row_responses: Vec<Response>,
    pub activated_key: Option<String>,
}

pub struct List<'a> {
    id: Cow<'a, str>,
    header: Option<Cow<'a, str>>,
    items: Vec<ListItem<'a>>,
    density: ListDensity,
    marker: ListMarker,
    edge: ListEdge,
    dividers: bool,
    virtualized: bool,
    start: i64,
    width: Option<f32>,
    theme: Option<ThemeMode>,
}

impl<'a> List<'a> {
    #[must_use]
    pub fn new(id: impl Into<Cow<'a, str>>) -> Self {
        Self {
            id: id.into(),
            header: None,
            items: Vec::new(),
            density: ListDensity::Balanced,
            marker: ListMarker::None,
            edge: ListEdge::Padded,
            dividers: false,
            virtualized: false,
            start: 1,
            width: None,
            theme: None,
        }
    }

    #[must_use]
    pub fn header(mut self, value: impl Into<Cow<'a, str>>) -> Self {
        self.header = Some(value.into());
        self
    }

    #[must_use]
    pub fn item(mut self, value: ListItem<'a>) -> Self {
        self.items.push(value);
        self
    }

    #[must_use]
    pub fn items(mut self, values: impl IntoIterator<Item = ListItem<'a>>) -> Self {
        self.items.extend(values);
        self
    }

    #[must_use]
    pub fn density(mut self, value: ListDensity) -> Self {
        self.density = value;
        self
    }

    #[must_use]
    pub fn marker(mut self, value: ListMarker) -> Self {
        self.marker = value;
        self
    }

    #[must_use]
    pub fn edge(mut self, value: ListEdge) -> Self {
        self.edge = value;
        self
    }

    #[must_use]
    pub fn dividers(mut self, value: bool) -> Self {
        self.dividers = value;
        self
    }

    #[must_use]
    pub fn start(mut self, value: i64) -> Self {
        self.start = value;
        self
    }

    #[must_use]
    pub fn width(mut self, value: f32) -> Self {
        if value.is_finite() && value > 0.0 {
            self.width = Some(value);
        }
        self
    }

    #[must_use]
    pub fn theme(mut self, value: ThemeMode) -> Self {
        self.theme = Some(value);
        self
    }

    #[must_use]
    pub fn virtualized(mut self, enabled: bool) -> Self {
        self.virtualized = enabled;
        self
    }

    pub fn show(self, ui: &mut Ui) -> ListResponse {
        ui.push_id(self.id.as_ref(), |ui| {
            let theme = self.theme.unwrap_or_else(|| ThemeMode::from_ui(ui));
            let colors = theme.colors();
            if let Some(header) = &self.header {
                ui.label(
                    egui::RichText::new(header.as_ref())
                        .strong()
                        .color(colors.primary),
                );
                ui.add_space(6.0);
            }
            let width = self
                .width
                .unwrap_or_else(|| ui.available_width())
                .min(ui.available_width())
                .max(1.0);
            let heights: Vec<f32> = self
                .items
                .iter()
                .map(|item| {
                    self.density
                        .row_height(item.description.is_some(), item.interactive)
                })
                .collect();
            let height: f32 = heights.iter().sum();
            let (rect, container) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
            container.widget_info(|| {
                WidgetInfo::labeled(Role::List, true, self.header.as_deref().unwrap_or("List"))
            });
            let pad = if self.edge == ListEdge::Flush {
                0.0
            } else {
                12.0
            };
            let marker_width = match self.marker {
                ListMarker::None => 0.0,
                ListMarker::Disc | ListMarker::Circle => 23.0,
                ListMarker::Decimal => {
                    let last = self.start.saturating_add(
                        i64::try_from(self.items.len().saturating_sub(1)).unwrap_or(i64::MAX),
                    );
                    ((self.start.to_string().len().max(last.to_string().len()) + 1) as f32 * 8.0
                        + 8.0)
                        .max(30.0)
                }
            };
            let extents =
                crate::scroll::VariableExtents::new(heights.iter().map(|h| f64::from(*h))).unwrap();
            let visible = if self.virtualized {
                let clip = ui.clip_rect();
                extents
                    .visible_range(
                        f64::from(clip.top() - rect.top())..f64::from(clip.bottom() - rect.top()),
                        1,
                    )
                    .unwrap_or(0..0)
            } else {
                0..self.items.len()
            };
            let mut row_rects = Vec::with_capacity(visible.len());
            let mut row_responses = Vec::with_capacity(visible.len());
            let mut activated_key = None;

            for index in visible {
                let item = &self.items[index];
                let span = extents.item_span(index).unwrap();
                let row = Rect::from_min_size(
                    pos2(rect.left(), rect.top() + span.start as f32),
                    vec2(width, heights[index]),
                );
                let mut child = ui.new_child(
                    UiBuilder::new()
                        .id_salt((index, item.key.as_ref()))
                        .max_rect(row),
                );
                let (actual, response) = child.allocate_exact_size(
                    row.size(),
                    if item.interactive {
                        Sense::click()
                    } else {
                        Sense::hover()
                    },
                );
                let accessible_label = match item.description.as_deref() {
                    Some(description) => format!("{}: {}", item.label, description),
                    None => item.label.to_string(),
                };
                response.widget_info(|| {
                    WidgetInfo::labeled(
                        if item.interactive {
                            Role::Button
                        } else {
                            Role::ListItem
                        },
                        !item.disabled,
                        &accessible_label,
                    )
                });
                let can_activate = item.interactive && !item.disabled;
                if can_activate && response.hovered() {
                    ui.output_mut(|output| output.cursor_icon = CursorIcon::PointingHand);
                }
                if can_activate && response.clicked() {
                    activated_key = Some(item.key.to_string());
                }
                let fill = if item.selected {
                    colors.accent.gamma_multiply(0.14)
                } else if can_activate && response.is_pointer_button_down_on() {
                    colors.emphasized_border.gamma_multiply(0.25)
                } else if can_activate && response.hovered() {
                    colors.emphasized_border.gamma_multiply(0.16)
                } else {
                    Color32::TRANSPARENT
                };
                if fill != Color32::TRANSPARENT {
                    ui.painter()
                        .rect_filled(actual, CornerRadius::same(6), fill);
                }
                let foreground = if item.disabled {
                    colors.disabled
                } else {
                    colors.primary
                };
                let secondary = if item.disabled {
                    colors.disabled
                } else {
                    colors.secondary
                };
                let text_x = actual.left() + pad + marker_width;
                let trailing_width = if item.trailing.is_some() { 104.0 } else { 0.0 };
                let available_text = (actual.right() - pad - text_x - trailing_width).max(0.0);
                let label_galley = ellipsize(
                    ui,
                    item.label.as_ref(),
                    FontId::proportional(14.0),
                    foreground,
                    available_text,
                );
                let label_y = if item.description.is_some() {
                    actual.center().y - 9.0
                } else {
                    actual.center().y
                };
                let label_pos = pos2(text_x, caption_y(&label_galley, label_y));
                ui.painter()
                    .with_clip_rect(actual)
                    .galley(label_pos, label_galley, foreground);
                if let Some(description) = &item.description {
                    let description_galley = ellipsize(
                        ui,
                        description.as_ref(),
                        FontId::proportional(12.0),
                        secondary,
                        available_text,
                    );
                    let description_pos = pos2(
                        text_x,
                        caption_y(&description_galley, actual.center().y + 10.0),
                    );
                    ui.painter().with_clip_rect(actual).galley(
                        description_pos,
                        description_galley,
                        secondary,
                    );
                }
                if let Some(trailing) = &item.trailing {
                    let trailing_galley = ellipsize(
                        ui,
                        trailing.as_ref(),
                        FontId::proportional(12.0),
                        secondary,
                        trailing_width - 8.0,
                    );
                    let x = actual.right() - pad - trailing_galley.size().x;
                    ui.painter().with_clip_rect(actual).galley(
                        pos2(x, caption_y(&trailing_galley, actual.center().y)),
                        trailing_galley,
                        secondary,
                    );
                }
                if self.marker != ListMarker::None {
                    let marker_x = actual.left() + pad + 9.0;
                    let marker_y = actual.center().y;
                    match self.marker {
                        ListMarker::Disc => {
                            ui.painter()
                                .circle_filled(pos2(marker_x, marker_y), 3.0, secondary);
                        }
                        ListMarker::Circle => {
                            ui.painter().circle_stroke(
                                pos2(marker_x, marker_y),
                                3.0,
                                Stroke::new(1.5, secondary),
                            );
                        }
                        ListMarker::Decimal => {
                            let number = self
                                .start
                                .saturating_add(i64::try_from(index).unwrap_or(i64::MAX));
                            ui.painter().text(
                                pos2(actual.left() + pad + 1.0, marker_y),
                                Align2::LEFT_CENTER,
                                format!("{number}."),
                                FontId::proportional(13.0),
                                secondary,
                            );
                        }
                        ListMarker::None => {}
                    }
                }
                if self.dividers && index + 1 < self.items.len() {
                    ui.painter().hline(
                        actual.x_range(),
                        actual.bottom() - 0.5,
                        Stroke::new(1.0, colors.emphasized_border),
                    );
                }
                if can_activate && response.has_focus() {
                    ui.painter().rect_stroke(
                        actual.shrink(1.0),
                        CornerRadius::same(5),
                        Stroke::new(2.0, colors.accent),
                        StrokeKind::Inside,
                    );
                }
                row_rects.push(actual);
                row_responses.push(response);
            }
            ListResponse {
                items: self.items.len(),
                row_rects,
                row_responses,
                activated_key,
            }
        })
        .inner
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn density_reserves_touch_target_and_description_height() {
        assert_eq!(ListDensity::Compact.row_height(false, false), 36.0);
        assert_eq!(ListDensity::Compact.row_height(false, true), 44.0);
        assert_eq!(ListDensity::Balanced.row_height(true, false), 62.0);
        assert_eq!(ListDensity::Spacious.row_height(true, true), 74.0);
    }

    #[test]
    fn row_builder_preserves_explicit_state() {
        let row = ListItem::new("a", "Alpha")
            .description("Supporting text")
            .trailing("New")
            .interactive(true)
            .disabled(true)
            .selected(true);
        assert_eq!(row.key, "a");
        assert!(row.interactive && row.disabled && row.selected);
    }

    #[test]
    fn virtual_list_preserves_total_and_culls_native_rows() {
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            egui::ScrollArea::vertical()
                .max_height(140.0)
                .show(ui, |ui| {
                    let response = List::new("large-list")
                        .virtualized(true)
                        .items((0..1000).map(|i| ListItem::new(i.to_string(), format!("Item {i}"))))
                        .show(ui);
                    assert_eq!(response.items, 1000);
                    assert!(!response.row_responses.is_empty());
                    assert!(response.row_responses.len() < 20);
                    assert_eq!(response.row_responses.len(), response.row_rects.len());
                });
        });
        output.textures_delta.clear();
    }
}
