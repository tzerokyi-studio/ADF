
use std::{
    borrow::Cow,
    collections::{BTreeMap, HashSet},
};

use super::{
    feedback_theme::ThemeMode,
    segmented::IconPainter,
    text_layout::{caption_y, ellipsize},
};
use egui::{
    Color32, CornerRadius, CursorIcon, FontId, Key, Rect, Response, Role, Sense, Stroke,
    StrokeKind, Ui, UiBuilder, WidgetInfo, pos2, vec2,
};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TreeListDensity {
    Compact,
    #[default]
    Balanced,
    Spacious,
}

impl TreeListDensity {
    const fn row_height(self, description: bool) -> f32 {
        let base = match self {
            Self::Compact => 36.0,
            Self::Balanced => 44.0,
            Self::Spacious => 56.0,
        };
        base + if description { 14.0 } else { 0.0 }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TreeListVariant {
    #[default]
    LineGuides,
    NoGuides,
}

#[derive(Clone, Debug)]
pub struct TreeListItem<'a> {
    pub id: Cow<'a, str>,
    pub label: Cow<'a, str>,
    pub description: Option<Cow<'a, str>>,
    pub trailing: Option<Cow<'a, str>>,
    pub icon: Option<IconPainter>,
    pub children: Vec<TreeListItem<'a>>,
    pub initially_expanded: bool,
    pub selected: bool,
    pub disabled: bool,
    pub actionable: bool,
}

impl<'a> TreeListItem<'a> {
    #[must_use]
    pub fn new(id: impl Into<Cow<'a, str>>, label: impl Into<Cow<'a, str>>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            description: None,
            trailing: None,
            icon: None,
            children: Vec::new(),
            initially_expanded: false,
            selected: false,
            disabled: false,
            actionable: false,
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
    pub fn icon(mut self, painter: IconPainter) -> Self {
        self.icon = Some(painter);
        self
    }

    #[must_use]
    pub fn children(mut self, children: impl IntoIterator<Item = TreeListItem<'a>>) -> Self {
        self.children.extend(children);
        self
    }

    #[must_use]
    pub fn expanded(mut self, value: bool) -> Self {
        self.initially_expanded = value;
        self
    }

    #[must_use]
    pub fn selected(mut self, value: bool) -> Self {
        self.selected = value;
        self
    }

    #[must_use]
    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }

    #[must_use]
    pub fn actionable(mut self, value: bool) -> Self {
        self.actionable = value;
        self
    }
}

struct FlatRow<'n, 'a> {
    item: &'n TreeListItem<'a>,
    depth: usize,
    parent: Option<usize>,
    is_last: bool,
    ancestor_has_next: Vec<bool>,
    expanded: bool,
}

fn flatten<'n, 'a>(
    items: &'n [TreeListItem<'a>],
    parent: Option<usize>,
    depth: usize,
    ancestors: &mut Vec<bool>,
    overrides: &BTreeMap<String, bool>,
    seen: &mut HashSet<String>,
    output: &mut Vec<FlatRow<'n, 'a>>,
) {
    for (index, item) in items.iter().enumerate() {
        if !seen.insert(item.id.to_string()) {
            continue;
        }
        let last = index + 1 == items.len();
        let expanded = !item.children.is_empty()
            && overrides
                .get(item.id.as_ref())
                .copied()
                .unwrap_or(item.initially_expanded);
        let row_index = output.len();
        output.push(FlatRow {
            item,
            depth,
            parent,
            is_last: last,
            ancestor_has_next: ancestors.clone(),
            expanded,
        });
        if expanded {
            ancestors.push(!last);
            flatten(
                &item.children,
                Some(row_index),
                depth + 1,
                ancestors,
                overrides,
                seen,
                output,
            );
            ancestors.pop();
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TreeReorderIntent {
    pub source_id: String,
    pub target_id: String,
    pub after: bool,
}

#[derive(Debug)]
pub struct TreeListResponse {
    pub visible_items: usize,
    pub row_rects: Vec<Rect>,
    pub row_responses: Vec<Response>,
    pub visible_ids: Vec<String>,
    pub activated_id: Option<String>,
    pub toggled_id: Option<String>,
    pub reorder_requested: Option<TreeReorderIntent>,
}

pub struct TreeList<'a> {
    id: Cow<'a, str>,
    header: Option<Cow<'a, str>>,
    items: Vec<TreeListItem<'a>>,
    density: TreeListDensity,
    variant: TreeListVariant,
    reorderable: bool,
    virtualized: bool,
    width: Option<f32>,
    theme: Option<ThemeMode>,
}

impl<'a> TreeList<'a> {
    #[must_use]
    pub fn new(id: impl Into<Cow<'a, str>>) -> Self {
        Self {
            id: id.into(),
            header: None,
            items: Vec::new(),
            density: TreeListDensity::Balanced,
            variant: TreeListVariant::LineGuides,
            reorderable: false,
            virtualized: false,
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
    pub fn item(mut self, value: TreeListItem<'a>) -> Self {
        self.items.push(value);
        self
    }

    #[must_use]
    pub fn items(mut self, values: impl IntoIterator<Item = TreeListItem<'a>>) -> Self {
        self.items.extend(values);
        self
    }

    #[must_use]
    pub fn density(mut self, value: TreeListDensity) -> Self {
        self.density = value;
        self
    }

    #[must_use]
    pub fn variant(mut self, value: TreeListVariant) -> Self {
        self.variant = value;
        self
    }

    #[must_use]
    pub fn reorderable(mut self, value: bool) -> Self {
        self.reorderable = value;
        self
    }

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

    pub fn show(self, ui: &mut Ui) -> TreeListResponse {
        ui.push_id(self.id.as_ref(), |ui| {
            let colors = self
                .theme
                .unwrap_or_else(|| ThemeMode::from_ui(ui))
                .colors();
            if let Some(header) = &self.header {
                ui.label(
                    egui::RichText::new(header.as_ref())
                        .strong()
                        .color(colors.primary),
                );
                ui.add_space(6.0);
            }
            let store_id = ui.scope_id().with("tree-list-overrides");
            let mut overrides = ui.ctx().data_mut(|data| {
                data.get_temp::<BTreeMap<String, bool>>(store_id)
                    .unwrap_or_default()
            });
            let mut flat = Vec::new();
            flatten(
                &self.items,
                None,
                0,
                &mut Vec::new(),
                &overrides,
                &mut HashSet::new(),
                &mut flat,
            );

            let width = self
                .width
                .unwrap_or_else(|| ui.available_width())
                .min(ui.available_width())
                .max(1.0);
            let gap = 2.0;
            let heights: Vec<f32> = flat
                .iter()
                .map(|r| self.density.row_height(r.item.description.is_some()))
                .collect();
            let height = heights.iter().sum::<f32>() + gap * flat.len().saturating_sub(1) as f32;
            let (rect, host) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
            host.widget_info(|| {
                WidgetInfo::labeled(Role::Tree, true, self.header.as_deref().unwrap_or("Tree"))
            });
            let has_branches = flat.iter().any(|r| !r.item.children.is_empty());
            let extents = crate::scroll::VariableExtents::new(
                heights
                    .iter()
                    .enumerate()
                    .map(|(i, h)| f64::from(*h + if i + 1 < heights.len() { gap } else { 0.0 })),
            )
            .unwrap();
            let clip = ui.clip_rect();
            let visible = if self.virtualized {
                extents
                    .visible_range(
                        f64::from(clip.top() - rect.top())..f64::from(clip.bottom() - rect.top()),
                        1,
                    )
                    .unwrap_or(0..0)
            } else {
                0..flat.len()
            };
            let pending_key = ui.scope_id().with("tree-list-pending-focus");
            let mut pending_focus = ui.ctx().data(|data| data.get_temp::<String>(pending_key));
            let mut row_rects = Vec::with_capacity(visible.len());
            let mut row_responses = Vec::with_capacity(visible.len());
            let mut activated_id = None;
            let mut toggled_id = None;
            let drag_state = ui.scope_id().with("tree-list-drag-source");
            let mut drag_source = ui
                .ctx()
                .data_mut(|data| data.get_temp::<String>(drag_state));
            let mut drag_finished = false;
            if drag_source
                .as_ref()
                .is_some_and(|id| !flat.iter().any(|entry| entry.item.id.as_ref() == id))
            {
                drag_source = None;
            }

            for index in visible.clone() {
                let entry = &flat[index];
                let item = entry.item;
                let span = extents.item_span(index).unwrap();
                let row = Rect::from_min_size(
                    pos2(rect.left(), rect.top() + span.start as f32),
                    vec2(width, heights[index]),
                );
                let mut child = ui.new_child(
                    UiBuilder::new()
                        .id_salt((index, item.id.as_ref()))
                        .max_rect(row),
                );
                let draggable = self.reorderable
                    && !item.disabled
                    && item.actionable
                    && item.children.is_empty();
                let (actual, response) = child.allocate_exact_size(
                    row.size(),
                    if draggable {
                        Sense::click_and_drag()
                    } else {
                        Sense::click()
                    },
                );
                if draggable && response.drag_started_by(egui::PointerButton::Primary) {
                    drag_source = Some(item.id.to_string());
                    ui.ctx().request_repaint();
                }
                if draggable && response.dragged() {
                    ui.output_mut(|out| out.cursor_icon = CursorIcon::Grabbing);
                    ui.ctx().request_repaint();
                }
                if draggable && response.drag_stopped() {
                    drag_finished = true;
                }
                if !item.disabled && pending_focus.as_deref() == Some(item.id.as_ref()) {
                    response.request_focus();
                    pending_focus = None;
                }
                let spoken = if let Some(description) = item.description.as_deref() {
                    format!("{}: {description}", item.label)
                } else {
                    item.label.to_string()
                };
                response
                    .widget_info(|| WidgetInfo::labeled(Role::TreeItem, !item.disabled, &spoken));

                let is_branch = !item.children.is_empty();
                let indent = (entry.depth as f32 * 16.0).min(width);
                let chevron_left = actual.left() + 8.0 + indent;
                let chevron_rect = Rect::from_min_size(
                    pos2(chevron_left, actual.center().y - 8.0),
                    vec2(16.0, 16.0),
                );
                let active = !item.disabled;
                let clickable = active && (item.actionable || is_branch);
                if clickable && response.hovered() {
                    ui.output_mut(|out| out.cursor_icon = CursorIcon::PointingHand);
                }
                if active && response.clicked() {
                    let clicked_toggle = is_branch
                        && (!item.actionable
                            || response
                                .interact_pointer_pos()
                                .is_some_and(|pos| chevron_rect.contains(pos)));
                    if clicked_toggle {
                        let new_expanded = !entry.expanded;
                        overrides.insert(item.id.to_string(), new_expanded);
                        toggled_id = Some(item.id.to_string());
                        ui.ctx().request_repaint();
                    } else if item.actionable {
                        activated_id = Some(item.id.to_string());
                    }
                }

                let fill = if item.selected {
                    colors.accent.gamma_multiply(0.14)
                } else if clickable && response.is_pointer_button_down_on() {
                    colors.emphasized_border.gamma_multiply(0.25)
                } else if clickable && response.hovered() {
                    colors.emphasized_border.gamma_multiply(0.16)
                } else {
                    Color32::TRANSPARENT
                };
                if fill != Color32::TRANSPARENT {
                    let content_left = (actual.left() + indent).min(actual.right());
                    let surface = Rect::from_min_max(pos2(content_left, actual.top()), actual.max);
                    ui.painter()
                        .rect_filled(surface, CornerRadius::same(6), fill);
                }

                if self.variant == TreeListVariant::LineGuides && entry.depth > 0 {
                    let guide = Stroke::new(1.0, colors.emphasized_border);
                    for level in 0..entry.depth {
                        let own = level + 1 == entry.depth;
                        let continues = if own {
                            !entry.is_last
                        } else {
                            entry
                                .ancestor_has_next
                                .get(level + 1)
                                .copied()
                                .unwrap_or(false)
                        };
                        if !own && !continues {
                            continue;
                        }
                        let x = actual.left() + 16.0 + 16.0 * level as f32;
                        let end = actual.bottom() + if continues { gap + 0.5 } else { 0.0 };
                        ui.painter()
                            .line_segment([pos2(x, actual.top()), pos2(x, end)], guide);
                    }
                }
                let primary = if item.disabled {
                    colors.disabled
                } else {
                    colors.primary
                };
                let secondary = if item.disabled {
                    colors.disabled
                } else {
                    colors.secondary
                };
                if has_branches && is_branch {
                    let cx = chevron_rect.center().x;
                    let cy = chevron_rect.center().y;
                    let segments = if entry.expanded {
                        [
                            [pos2(cx - 4.0, cy - 2.0), pos2(cx, cy + 2.0)],
                            [pos2(cx, cy + 2.0), pos2(cx + 4.0, cy - 2.0)],
                        ]
                    } else {
                        [
                            [pos2(cx - 2.0, cy - 4.0), pos2(cx + 2.0, cy)],
                            [pos2(cx + 2.0, cy), pos2(cx - 2.0, cy + 4.0)],
                        ]
                    };
                    for line in segments {
                        ui.painter().line_segment(line, Stroke::new(1.6, secondary));
                    }
                }
                let mut label_left =
                    (actual.left() + 8.0 + indent + if has_branches { 20.0 } else { 0.0 })
                        .min(actual.right());
                if let Some(icon) = item.icon {
                    icon(
                        ui.painter(),
                        pos2(label_left + 7.0, actual.center().y),
                        14.0,
                        secondary,
                    );
                    label_left += 20.0;
                }
                let trailing_width = if item.trailing.is_some() { 102.0 } else { 0.0 };
                let available = (actual.right() - label_left - trailing_width - 12.0).max(0.0);
                let galley = ellipsize(
                    ui,
                    item.label.as_ref(),
                    FontId::proportional(14.0),
                    primary,
                    available,
                );
                let label_y = if item.description.is_some() {
                    actual.center().y - 8.0
                } else {
                    actual.center().y
                };
                ui.painter().with_clip_rect(actual).galley(
                    pos2(label_left, caption_y(&galley, label_y)),
                    galley,
                    primary,
                );
                if let Some(description) = &item.description {
                    let galley = ellipsize(
                        ui,
                        description.as_ref(),
                        FontId::proportional(12.0),
                        secondary,
                        available,
                    );
                    ui.painter().with_clip_rect(actual).galley(
                        pos2(label_left, caption_y(&galley, actual.center().y + 10.0)),
                        galley,
                        secondary,
                    );
                }
                if let Some(trailing) = &item.trailing {
                    let galley = ellipsize(
                        ui,
                        trailing.as_ref(),
                        FontId::proportional(12.0),
                        secondary,
                        trailing_width - 10.0,
                    );
                    ui.painter().with_clip_rect(actual).galley(
                        pos2(
                            actual.right() - 10.0 - galley.size().x,
                            caption_y(&galley, actual.center().y),
                        ),
                        galley,
                        secondary,
                    );
                }
                if active && response.has_focus() {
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

            if self.virtualized && drag_source.is_some() {
                let (pointer, released, cancelled) = ui.input(|input| {
                    (
                        input.pointer.latest_pos(),
                        input.pointer.button_released(egui::PointerButton::Primary),
                        input.key_pressed(Key::Escape),
                    )
                });
                if cancelled {
                    drag_source = None;
                } else if released {
                    drag_finished = true;
                } else if let Some(pointer) = pointer {
                    let offset = f64::from((clip.top() - rect.top()).max(0.0));
                    if let Some(next) = crate::gestures::drag_scroll_frame(
                        ui,
                        f64::from(clip.top())..f64::from(clip.bottom()),
                        Some(f64::from(pointer.y)),
                        offset,
                        extents.total_extent(),
                    ) {
                        ui.scroll_with_delta_animation(
                            vec2(0.0, (offset - next) as f32),
                            egui::style::ScrollAnimation::none(),
                        );
                    }
                }
            }
            let hovered_target = drag_source.as_ref().and_then(|source| {
                let pointer = ui.input(|input| input.pointer.latest_pos())?;
                flat[visible.clone()]
                    .iter()
                    .zip(&row_rects)
                    .find(|(entry, row)| {
                        entry.item.id.as_ref() != source
                            && entry.item.actionable
                            && !entry.item.disabled
                            && entry.item.children.is_empty()
                            && row.contains(pointer)
                    })
                    .map(|(entry, row)| {
                        (entry.item.id.to_string(), pointer.y >= row.center().y, *row)
                    })
            });
            if let Some((_, after, target)) = &hovered_target {
                let y = if *after {
                    target.bottom()
                } else {
                    target.top()
                };
                ui.painter().line_segment(
                    [pos2(target.left() + 8.0, y), pos2(target.right() - 8.0, y)],
                    Stroke::new(2.0, colors.accent),
                );
            }
            let reorder_requested = if drag_finished {
                drag_source.take().and_then(|source_id| {
                    hovered_target.map(|(target_id, after, _)| TreeReorderIntent {
                        source_id,
                        target_id,
                        after,
                    })
                })
            } else {
                None
            };
            if let Some(source) = drag_source {
                ui.ctx()
                    .data_mut(|data| data.insert_temp(drag_state, source));
            } else {
                ui.ctx().data_mut(|data| data.remove::<String>(drag_state));
            }

            if let Some(focused) = row_responses.iter().position(Response::has_focus) {
                let focused = focused + visible.start;
                let key = ui.input(|input| {
                    [
                        Key::ArrowDown,
                        Key::ArrowUp,
                        Key::Home,
                        Key::End,
                        Key::ArrowRight,
                        Key::ArrowLeft,
                    ]
                    .into_iter()
                    .find(|key| input.key_pressed(*key))
                });
                let target = match key {
                    Some(Key::ArrowDown) => {
                        ((focused + 1)..flat.len()).find(|&index| !flat[index].item.disabled)
                    }
                    Some(Key::ArrowUp) => {
                        (0..focused).rev().find(|&index| !flat[index].item.disabled)
                    }
                    Some(Key::Home) => flat.iter().position(|r| !r.item.disabled),
                    Some(Key::End) => flat.iter().rposition(|r| !r.item.disabled),
                    Some(Key::ArrowRight) if !flat[focused].item.disabled => {
                        if !flat[focused].item.children.is_empty() {
                            if flat[focused].expanded {
                                ((focused + 1)..flat.len()).find(|&index| {
                                    flat[index].parent == Some(focused)
                                        && !flat[index].item.disabled
                                })
                            } else {
                                let id = flat[focused].item.id.to_string();
                                overrides.insert(id.clone(), true);
                                toggled_id = Some(id);
                                ui.ctx().request_repaint();
                                None
                            }
                        } else {
                            None
                        }
                    }
                    Some(Key::ArrowLeft) if !flat[focused].item.disabled => {
                        if flat[focused].expanded {
                            let id = flat[focused].item.id.to_string();
                            overrides.insert(id.clone(), false);
                            toggled_id = Some(id);
                            ui.ctx().request_repaint();
                            None
                        } else {
                            let mut parent = flat[focused].parent;
                            let mut target = None;
                            while let Some(index) = parent {
                                if !flat[index].item.disabled {
                                    target = Some(index);
                                    break;
                                }
                                parent = flat[index].parent;
                            }
                            target
                        }
                    }
                    _ => None,
                };
                if let Some(index) = target {
                    if visible.contains(&index) {
                        let response = &row_responses[index - visible.start];
                        response.request_focus();
                        response.scroll_to_me(None);
                    } else if let Some(span) = extents.item_span(index) {
                        let target = Rect::from_min_size(
                            pos2(rect.left(), rect.top() + span.start as f32),
                            vec2(width, heights[index]),
                        );
                        pending_focus = Some(flat[index].item.id.to_string());
                        ui.scroll_to_rect_animation(
                            target,
                            None,
                            egui::style::ScrollAnimation::none(),
                        );
                    }
                    ui.ctx().request_repaint();
                }
            }
            ui.ctx().data_mut(|data| {
                data.insert_temp(store_id, overrides);
                if let Some(id) = pending_focus {
                    data.insert_temp(pending_key, id);
                } else {
                    data.remove::<String>(pending_key);
                }
            });
            TreeListResponse {
                visible_items: flat.len(),
                row_rects,
                row_responses,
                visible_ids: flat[visible]
                    .iter()
                    .map(|row| row.item.id.to_string())
                    .collect(),
                activated_id,
                toggled_id,
                reorder_requested,
            }
        })
        .inner
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dragging_is_opt_in_and_does_not_own_a_project_model() {
        let tree = TreeList::new("documents")
            .reorderable(true)
            .item(TreeListItem::new("doc:1", "One").actionable(true));
        assert!(tree.reorderable);
        assert!(!TreeList::new("folders").reorderable);
        let event = TreeReorderIntent {
            source_id: "doc:1".into(),
            target_id: "doc:2".into(),
            after: true,
        };
        assert_eq!(event.target_id, "doc:2");
    }

    #[test]
    fn nested_flattening_respects_defaults_and_overrides() {
        let nodes = vec![
            TreeListItem::new("a", "A").expanded(true).children([
                TreeListItem::new("a1", "A1"),
                TreeListItem::new("a2", "A2").children([TreeListItem::new("a21", "A21")]),
            ]),
            TreeListItem::new("b", "B"),
        ];
        let mut rows = Vec::new();
        flatten(
            &nodes,
            None,
            0,
            &mut Vec::new(),
            &BTreeMap::new(),
            &mut HashSet::new(),
            &mut rows,
        );
        assert_eq!(
            rows.iter().map(|r| r.item.id.as_ref()).collect::<Vec<_>>(),
            ["a", "a1", "a2", "b"]
        );
        assert_eq!(rows[2].parent, Some(0));
        let mut overrides = BTreeMap::new();
        overrides.insert("a".to_owned(), false);
        rows.clear();
        flatten(
            &nodes,
            None,
            0,
            &mut Vec::new(),
            &overrides,
            &mut HashSet::new(),
            &mut rows,
        );
        assert_eq!(rows.len(), 2);
    }

    #[test]
    fn row_height_and_tree_builder_preserve_state() {
        assert_eq!(TreeListDensity::Compact.row_height(false), 36.0);
        assert_eq!(TreeListDensity::Balanced.row_height(true), 58.0);
        let row = TreeListItem::new("id", "A")
            .actionable(true)
            .selected(true)
            .disabled(true)
            .expanded(true)
            .children([TreeListItem::new("leaf", "L")]);
        assert!(row.selected && row.actionable && row.disabled && row.initially_expanded);
        assert_eq!(row.children.len(), 1);
    }

    #[test]
    fn virtual_tree_keeps_expanded_count_and_aligned_visible_ids() {
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            egui::ScrollArea::vertical()
                .max_height(140.0)
                .show(ui, |ui| {
                    let response = TreeList::new("large-tree")
                        .virtualized(true)
                        .item(TreeListItem::new("root", "Root").expanded(true).children(
                            (0..1000).map(|i| {
                                TreeListItem::new(format!("child:{i}"), format!("Child {i}"))
                            }),
                        ))
                        .show(ui);
                    assert_eq!(response.visible_items, 1001);
                    assert!(!response.row_responses.is_empty());
                    assert!(response.row_responses.len() < 20);
                    assert_eq!(response.visible_ids.len(), response.row_responses.len());
                    assert_eq!(response.visible_ids[0], "root");
                });
        });
        output.textures_delta.clear();
    }
}
