
use std::borrow::Cow;

use super::feedback_theme::ThemeMode;
use egui::{Color32, Pos2, Rect, RichText, ScrollArea, Stroke, Ui, pos2, vec2};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TableDensity {
    Compact,
    #[default]
    Balanced,
    Spacious,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TableDividers {
    #[default]
    Rows,
    Columns,
    Grid,
    None,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TableTextOverflow {
    #[default]
    Wrap,
    Truncate,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TableColumn<'a> {
    pub key: Cow<'a, str>,
    pub header: Cow<'a, str>,
    pub width: f32,
}

impl<'a> TableColumn<'a> {
    #[must_use]
    pub fn new(key: impl Into<Cow<'a, str>>, header: impl Into<Cow<'a, str>>) -> Self {
        Self {
            key: key.into(),
            header: header.into(),
            width: 140.0,
        }
    }

    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        if width.is_finite() && width >= 24.0 {
            self.width = width;
        }
        self
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TableRow {
    pub cells: Vec<String>,
}

impl TableRow {
    #[must_use]
    pub fn new(values: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            cells: values.into_iter().map(Into::into).collect(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableResponse {
    pub columns: usize,
    pub rows: usize,
    pub empty: bool,
    pub sort_requested: Option<String>,
}

pub struct Table<'a> {
    id: Cow<'a, str>,
    columns: Vec<TableColumn<'a>>,
    rows: Vec<TableRow>,
    density: TableDensity,
    dividers: TableDividers,
    text_overflow: TableTextOverflow,
    striped: bool,
    virtual_rows: Option<(f32, Vec<f32>)>,
    hover: bool,
    sortable: bool,
    active_sort: Option<(String, bool)>,
    empty_text: Cow<'a, str>,
    theme: Option<ThemeMode>,
}

impl<'a> Table<'a> {
    #[must_use]
    pub fn new(id: impl Into<Cow<'a, str>>) -> Self {
        Self {
            id: id.into(),
            columns: Vec::new(),
            rows: Vec::new(),
            density: TableDensity::Balanced,
            dividers: TableDividers::Rows,
            text_overflow: TableTextOverflow::Wrap,
            striped: false,
            virtual_rows: None,
            hover: false,
            sortable: false,
            active_sort: None,
            empty_text: Cow::Borrowed("No data"),
            theme: None,
        }
    }

    #[must_use]
    pub fn column(mut self, column: TableColumn<'a>) -> Self {
        self.columns.push(column);
        self
    }

    #[must_use]
    pub fn columns(mut self, columns: impl IntoIterator<Item = TableColumn<'a>>) -> Self {
        self.columns.extend(columns);
        self
    }

    #[must_use]
    pub fn row(mut self, row: TableRow) -> Self {
        self.rows.push(row);
        self
    }

    #[must_use]
    pub fn rows(mut self, rows: impl IntoIterator<Item = TableRow>) -> Self {
        self.rows.extend(rows);
        self
    }

    #[must_use]
    pub fn density(mut self, density: TableDensity) -> Self {
        self.density = density;
        self
    }

    #[must_use]
    pub fn dividers(mut self, dividers: TableDividers) -> Self {
        self.dividers = dividers;
        self
    }

    #[must_use]
    pub fn text_overflow(mut self, overflow: TableTextOverflow) -> Self {
        self.text_overflow = overflow;
        self
    }

    #[must_use]
    pub fn striped(mut self, enabled: bool) -> Self {
        self.striped = enabled;
        self
    }

    #[must_use]
    pub fn hover(mut self, enabled: bool) -> Self {
        self.hover = enabled;
        self
    }

    #[must_use]
    pub fn sortable(mut self, enabled: bool) -> Self {
        self.sortable = enabled;
        self
    }

    #[must_use]
    pub fn sort_indicator(mut self, key: impl Into<String>, descending: bool) -> Self {
        self.active_sort = Some((key.into(), descending));
        self
    }

    #[must_use]
    pub fn empty_text(mut self, value: impl Into<Cow<'a, str>>) -> Self {
        self.empty_text = value.into();
        self
    }

    #[must_use]
    pub fn theme(mut self, theme: ThemeMode) -> Self {
        self.theme = Some(theme);
        self
    }

    #[must_use]
    pub fn virtual_rows(mut self, viewport_height: f32, heights: Vec<f32>) -> Self {
        if viewport_height.is_finite()
            && viewport_height > 0.0
            && heights.iter().all(|h| h.is_finite() && *h >= 22.0)
        {
            self.virtual_rows = Some((viewport_height, heights));
        }
        self
    }

    pub fn show(mut self, ui: &mut Ui) -> TableResponse {
        let rows = std::mem::take(&mut self.rows);
        let overflow = self.text_overflow;
        self.render(ui, rows.len(), None, |ui, row, index, column, theme| {
            let value = rows[row].cells.get(index).map(String::as_str).unwrap_or("");
            let label = egui::Label::new(RichText::new(value).color(theme.colors().primary))
                .selectable(true);
            let label = match overflow {
                TableTextOverflow::Wrap => label.wrap(),
                TableTextOverflow::Truncate => label.truncate(),
            };
            ui.add_sized(vec2(column.width, 22.0), label)
        })
    }

    pub fn show_cells(
        self,
        ui: &mut Ui,
        row_keys: &[&str],
        mut cell: impl FnMut(&mut Ui, usize, &str),
    ) -> TableResponse {
        self.render(
            ui,
            row_keys.len(),
            Some(row_keys),
            |ui, row, _, column, _| {
                ui.push_id((row_keys[row], column.key.as_ref()), |ui| {
                    ui.allocate_ui_with_layout(
                        vec2(column.width, 22.0),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            ui.set_max_width(column.width);
                            cell(ui, row, column.key.as_ref());
                        },
                    )
                    .response
                })
                .inner
            },
        )
    }

    fn header_cell(
        &self,
        ui: &mut Ui,
        column: &TableColumn<'_>,
        theme: ThemeMode,
        response: &mut TableResponse,
    ) -> egui::Response {
        let colors = theme.colors();
        let sorted_here = self
            .active_sort
            .as_ref()
            .is_some_and(|(key, _)| key == column.key.as_ref());
        let indicator = if sorted_here {
            if self
                .active_sort
                .as_ref()
                .is_some_and(|(_, descending)| *descending)
            {
                " ↓"
            } else {
                " ↑"
            }
        } else {
            ""
        };
        let caption = format!("{}{}", column.header, indicator);
        if self.sortable {
            let cell = ui.add_sized(
                vec2(column.width, 23.0),
                egui::Button::new(RichText::new(caption).strong().color(colors.primary))
                    .frame(false),
            );
            if cell.clicked() {
                response.sort_requested = Some(column.key.to_string());
            }
            cell
        } else {
            ui.add_sized(
                vec2(column.width, 23.0),
                egui::Label::new(RichText::new(caption).strong().color(colors.primary)).truncate(),
            )
        }
    }

    fn render(
        self,
        ui: &mut Ui,
        rows: usize,
        row_keys: Option<&[&str]>,
        mut draw_cell: impl FnMut(&mut Ui, usize, usize, &TableColumn<'_>, ThemeMode) -> egui::Response,
    ) -> TableResponse {
        let columns = self.columns.len();
        let mut response = TableResponse {
            columns,
            rows,
            empty: rows == 0,
            sort_requested: None,
        };
        ui.push_id(self.id.as_ref(), |ui| {
            let theme = self.theme.unwrap_or_else(|| ThemeMode::from_ui(ui));
            let colors = theme.colors();
            if columns == 0 || rows == 0 {
                ui.label(RichText::new(self.empty_text.as_ref()).color(colors.secondary));
                return;
            }
            let gap = match self.density {
                TableDensity::Compact => 4.0,
                TableDensity::Balanced => 8.0,
                TableDensity::Spacious => 14.0,
            };
            let total_width: f32 = self.columns.iter().map(|c| c.width).sum::<f32>()
                + (columns.saturating_sub(1) as f32 * gap);
            let horizontal_lines =
                matches!(self.dividers, TableDividers::Rows | TableDividers::Grid);
            let vertical_lines =
                matches!(self.dividers, TableDividers::Columns | TableDividers::Grid);
            if let Some((height, measured)) = &self.virtual_rows
                && measured.len() == rows
                && let Some(extents) = crate::scroll::VariableExtents::new(
                    std::iter::once(f64::from(23.0 + gap)).chain(
                        measured
                            .iter()
                            .enumerate()
                            .map(|(i, h)| f64::from(*h + if i + 1 == rows { 0.0 } else { gap })),
                    ),
                )
                && extents.total_extent() <= 16_777_216.0
                && total_width.is_finite()
                && total_width > 0.0
            {
                ScrollArea::both()
                    .max_height(*height)
                    .auto_shrink([false, false])
                    .content_margin(egui::Margin::ZERO)
                    .show_viewport(ui, |ui, viewport| {
                        let origin = ui.max_rect().min;
                        ui.set_min_size(vec2(total_width, extents.total_extent() as f32));
                        let Some(visible) = extents.visible_range(
                            f64::from(viewport.top())..f64::from(viewport.bottom()),
                            1,
                        ) else {
                            return;
                        };
                        let stroke = Stroke::new(1.0, colors.emphasized_border);
                        let mut bounds = Vec::with_capacity(columns);
                        let mut x = origin.x;
                        for column in &self.columns {
                            bounds.push(x..x + column.width);
                            x += column.width + gap;
                        }
                        for index in visible {
                            let span = extents.item_span(index).unwrap();
                            let y = origin.y + span.start as f32;
                            let h = if index == 0 {
                                23.0
                            } else {
                                measured[index - 1]
                            };
                            let row_rect =
                                Rect::from_min_size(pos2(origin.x, y), vec2(total_width, h));
                            if self.striped && index % 2 == 1 {
                                ui.painter().rect_filled(
                                    row_rect,
                                    0.0,
                                    ui.visuals().faint_bg_color,
                                );
                            }
                            let row_id = if index == 0 {
                                egui::IdSalt::new("header")
                            } else if let Some(keys) = row_keys {
                                egui::IdSalt::new(("body", keys[index - 1]))
                            } else {
                                egui::IdSalt::new(("body", index))
                            };
                            for (column_index, (column, x)) in
                                self.columns.iter().zip(&bounds).enumerate()
                            {
                                let slot = Rect::from_min_max(pos2(x.start, y), pos2(x.end, y + h));
                                let mut child = ui.new_child(
                                    egui::UiBuilder::new()
                                        .id_salt((row_id, column.key.as_ref()))
                                        .max_rect(slot)
                                        .layout(egui::Layout::top_down(egui::Align::Min)),
                                );
                                child.set_clip_rect(ui.clip_rect().intersect(slot));
                                child.set_width(column.width);
                                let cell = if index == 0 {
                                    self.header_cell(&mut child, column, theme, &mut response)
                                } else {
                                    draw_cell(&mut child, index - 1, column_index, column, theme)
                                };
                                if index > 0 && self.hover && cell.hovered() {
                                    let tint = if theme == ThemeMode::Dark {
                                        Color32::from_rgba_unmultiplied(200, 210, 240, 15)
                                    } else {
                                        Color32::from_rgba_unmultiplied(30, 70, 140, 12)
                                    };
                                    child.painter().rect_filled(
                                        cell.rect.intersect(slot),
                                        2.0,
                                        tint,
                                    );
                                }
                            }
                            if index < rows && (index == 0 || horizontal_lines) {
                                let y = row_rect.bottom() + gap * 0.5;
                                ui.painter().line_segment(
                                    [pos2(origin.x, y), pos2(origin.x + total_width, y)],
                                    stroke,
                                );
                            }
                        }
                        if vertical_lines {
                            for pair in bounds.windows(2) {
                                let x = (pair[0].end + pair[1].start) * 0.5;
                                ui.painter().line_segment(
                                    [
                                        pos2(x, origin.y),
                                        pos2(x, origin.y + extents.total_extent() as f32),
                                    ],
                                    stroke,
                                );
                            }
                        }
                    });
                return;
            }
            ScrollArea::horizontal()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_min_width(total_width.max(1.0));
                    let mut row_bounds = Vec::with_capacity(rows + 1);
                    let mut column_bounds = vec![Rect::NOTHING; columns];
                    egui::Grid::new("table-grid")
                        .striped(self.striped)
                        .spacing(vec2(gap, gap))
                        .show(ui, |ui| {
                            let mut header = Rect::NOTHING;
                            for (i, column) in self.columns.iter().enumerate() {
                                let cell = self.header_cell(ui, column, theme, &mut response);
                                header = header.union(cell.rect);
                                column_bounds[i] = column_bounds[i].union(cell.rect);
                            }
                            row_bounds.push(header);
                            ui.end_row();
                            for row in 0..rows {
                                let mut bounds = Rect::NOTHING;
                                for (i, column) in self.columns.iter().enumerate() {
                                    let cell = draw_cell(ui, row, i, column, theme);
                                    bounds = bounds.union(cell.rect);
                                    column_bounds[i] = column_bounds[i].union(cell.rect);
                                    if self.hover && cell.hovered() {
                                        let tint = if theme == ThemeMode::Dark {
                                            Color32::from_rgba_unmultiplied(200, 210, 240, 15)
                                        } else {
                                            Color32::from_rgba_unmultiplied(30, 70, 140, 12)
                                        };
                                        ui.painter().rect_filled(cell.rect, 2.0, tint);
                                    }
                                }
                                row_bounds.push(bounds);
                                ui.end_row();
                            }
                        });
                    let stroke = Stroke::new(1.0, colors.emphasized_border);
                    for segment in divider_segments(
                        &row_bounds,
                        &column_bounds,
                        horizontal_lines,
                        vertical_lines,
                    ) {
                        ui.painter().line_segment(segment, stroke);
                    }
                });
        });
        response
    }
}

fn divider_segments(
    rows: &[Rect],
    columns: &[Rect],
    horizontal: bool,
    vertical: bool,
) -> Vec<[Pos2; 2]> {
    let (Some(first_row), Some(last_row), Some(first_col), Some(last_col)) =
        (rows.first(), rows.last(), columns.first(), columns.last())
    else {
        return Vec::new();
    };
    let left = first_col.left();
    let right = last_col.right();
    let mut lines = Vec::new();
    for (index, pair) in rows.windows(2).enumerate() {
        if index == 0 || horizontal {
            let y = (pair[0].bottom() + pair[1].top()) * 0.5;
            lines.push([pos2(left, y), pos2(right, y)]);
        }
    }
    if vertical {
        for pair in columns.windows(2) {
            let x = (pair[0].right() + pair[1].left()) * 0.5;
            lines.push([pos2(x, first_row.top()), pos2(x, last_row.bottom())]);
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_dividers_are_continuous_including_header_and_wrapped_rows() {
        let rect = |x1, y1, x2, y2| Rect::from_min_max(pos2(x1, y1), pos2(x2, y2));
        let rows = [
            rect(0.0, 0.0, 108.0, 23.0),
            rect(0.0, 31.0, 108.0, 53.0),
            rect(0.0, 61.0, 108.0, 105.0),
        ];
        let cols = [rect(0.0, 0.0, 50.0, 105.0), rect(58.0, 0.0, 108.0, 105.0)];
        let header = [pos2(0.0, 27.0), pos2(108.0, 27.0)];
        let row = [pos2(0.0, 57.0), pos2(108.0, 57.0)];
        let column = [pos2(54.0, 0.0), pos2(54.0, 105.0)];
        assert_eq!(
            divider_segments(&rows, &cols, true, true),
            [header, row, column]
        );
        assert_eq!(divider_segments(&rows, &cols, true, false), [header, row]);
        assert_eq!(
            divider_segments(&rows, &cols, false, true),
            [header, column]
        );
        assert_eq!(divider_segments(&rows, &cols, false, false), [header]);
    }

    #[test]
    fn invalid_width_is_ignored() {
        assert_eq!(TableColumn::new("id", "ID").width(f32::NAN).width, 140.0);
        assert_eq!(TableColumn::new("id", "ID").width(12.0).width, 140.0);
        assert_eq!(TableColumn::new("id", "ID").width(64.0).width, 64.0);
    }
    #[test]
    fn row_preserves_input_values() {
        let row = TableRow::new(["a", "한글", "x\ny"]);
        assert_eq!(row.cells, ["a", "한글", "x\ny"]);
    }

    #[test]
    fn virtual_table_only_instantiates_viewport_cells() {
        let ctx = egui::Context::default();
        let keys: Vec<_> = (0..10_000).map(|i| i.to_string()).collect();
        let keys: Vec<_> = keys.iter().map(String::as_str).collect();
        let mut seen = Vec::new();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            seen.clear();
            let response = Table::new("virtual-table")
                .column(TableColumn::new("a", "A"))
                .column(TableColumn::new("b", "B"))
                .virtual_rows(
                    160.0,
                    (0..keys.len())
                        .map(|i| if i % 2 == 0 { 22.0 } else { 44.0 })
                        .collect(),
                )
                .show_cells(ui, &keys, |ui, index, key| {
                    seen.push((index, key.to_owned()));
                    ui.label(key);
                });
            assert_eq!(response.rows, keys.len());
            assert!(!seen.is_empty());
            assert!(seen.len() < 40);
            assert_eq!(seen.iter().filter(|(i, _)| *i == 0).count(), 2);
        });
        output.textures_delta.clear();
    }
}
