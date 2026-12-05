use super::{composition, flat, layers};
use crate::{
    Theme,
    tokens::{geometry, space, text},
};
use egui::{Frame, Key, Modifiers, Response, RichText, Role, Sense, Ui, WidgetInfo, vec2};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug)]
pub struct OptionItem<'a> {
    pub id: &'a str,
    pub label: &'a str,
    pub keywords: &'a str,
    pub disabled: bool,
}
impl<'a> OptionItem<'a> {
    pub fn new(id: &'a str, label: &'a str) -> Self {
        Self {
            id,
            label,
            keywords: "",
            disabled: false,
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChoiceMode {
    #[default]
    Single,
    Multiple,
}
#[derive(Clone, Debug, Default)]
pub struct ChoiceState {
    pub selected: BTreeSet<String>,
    pub query: String,
    pub highlighted: Option<String>,
    pub open: bool,
}
impl ChoiceState {
    pub fn choose(&mut self, item: OptionItem<'_>, mode: ChoiceMode) -> bool {
        if item.disabled {
            return false;
        }
        let old = self.selected.clone();
        if mode == ChoiceMode::Single {
            self.selected.clear();
            self.selected.insert(item.id.to_owned());
        } else if !self.selected.remove(item.id) {
            self.selected.insert(item.id.to_owned());
        }
        self.selected != old
    }
    pub fn select_visible(&mut self, items: &[OptionItem<'_>]) {
        let visible = matching(items, &self.query);
        let enabled: Vec<_> = visible
            .into_iter()
            .filter(|&i| !items[i].disabled)
            .collect();
        let all = enabled.iter().all(|&i| self.selected.contains(items[i].id));
        for i in enabled {
            if all {
                self.selected.remove(items[i].id);
            } else {
                self.selected.insert(items[i].id.to_owned());
            }
        }
    }
}
pub fn matching(items: &[OptionItem<'_>], query: &str) -> Vec<usize> {
    let query = query.trim().to_lowercase();
    items
        .iter()
        .enumerate()
        .filter_map(|(i, item)| {
            (query.is_empty()
                || item.label.to_lowercase().contains(&query)
                || item.keywords.to_lowercase().contains(&query))
            .then_some(i)
        })
        .collect()
}
pub fn radio_list(ui: &mut Ui, items: &[OptionItem<'_>], state: &mut ChoiceState) -> bool {
    let t = Theme::from_ui(ui);
    let mut changed = false;
    for &item in items {
        ui.push_id(item.id, |ui| {
            let response = ui
                .add_enabled_ui(!item.disabled, |ui| {
                    ui.scope(|ui| {
                        ui.visuals_mut().selection.bg_fill = t.focus;
                        ui.visuals_mut().widgets.inactive.fg_stroke.color = t.ink;
                        ui.radio(state.selected.contains(item.id), item.label)
                    })
                    .inner
                })
                .inner;
            if response.clicked() {
                changed |= state.choose(item, ChoiceMode::Single);
            }
        });
    }
    changed
}
pub fn checkbox_list(ui: &mut Ui, items: &[OptionItem<'_>], state: &mut ChoiceState) -> bool {
    let theme = Theme::from_ui(ui);
    let mut changed = false;
    for &item in items {
        let mut on = state.selected.contains(item.id);
        let response = ui
            .push_id(item.id, |ui| {
                ui.add_enabled_ui(!item.disabled, |ui| {
                    flat::checkbox(ui, &mut on, item.label, theme)
                })
                .inner
            })
            .inner;
        if response.changed() {
            changed |= state.choose(item, ChoiceMode::Multiple);
        }
    }
    changed
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Mark {
    #[default]
    Off,
    On,
    Mixed,
}
pub fn check_indicator(
    ui: &mut Ui,
    mark: Mark,
    paint: impl FnOnce(&egui::Painter, egui::Rect, egui::Color32),
) {
    if mark == Mark::Off {
        return;
    }
    let theme = Theme::from_ui(ui);
    let (r, _) = ui.allocate_exact_size(vec2(space::LG, space::LG), Sense::hover());
    paint(ui.painter(), r, theme.focus);
}
pub fn checkbox_indicator(
    ui: &mut Ui,
    mark: Mark,
    enabled: bool,
    paint: impl FnOnce(&egui::Painter, egui::Rect, egui::Color32),
) {
    let theme = Theme::from_ui(ui);
    let (r, _) = ui.allocate_exact_size(vec2(space::XL, space::XL), Sense::hover());
    let color = if enabled { theme.focus } else { theme.disabled };
    ui.painter().rect_filled(
        r,
        space::XS,
        if mark == Mark::Off { theme.rail } else { color },
    );
    ui.painter().rect_stroke(
        r,
        space::XS,
        egui::Stroke::new(1.0, color),
        egui::StrokeKind::Inside,
    );
    if mark != Mark::Off {
        paint(ui.painter(), r.shrink(space::XS), theme.workspace);
    }
}
pub fn radio_indicator(ui: &mut Ui, selected: bool, enabled: bool) {
    let t = Theme::from_ui(ui);
    let (r, _) = ui.allocate_exact_size(vec2(space::XL, space::XL), Sense::hover());
    let c = if enabled { t.focus } else { t.disabled };
    ui.painter()
        .circle_stroke(r.center(), r.width() * 0.45, egui::Stroke::new(1.0, c));
    if selected {
        ui.painter().circle_filled(r.center(), r.width() * 0.23, c);
    }
}
pub fn toggle_button(ui: &mut Ui, label: &str, selected: &mut bool) -> Response {
    let t = Theme::from_ui(ui);
    let r = flat::selection_row(ui, *selected, label, t);
    if r.clicked() {
        *selected = !*selected;
    }
    r.widget_info(|| WidgetInfo::selected(Role::Button, ui.is_enabled(), *selected, label));
    r
}
pub fn token(ui: &mut Ui, label: &str, remove_label: Option<&str>) -> bool {
    let theme = Theme::from_ui(ui);
    Frame::new()
        .fill(theme.rail)
        .corner_radius(space::MD)
        .inner_margin(egui::Margin::symmetric(space::SM as i8, space::XS as i8))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(label).size(text::CAPTION));
                remove_label.is_some_and(|remove| flat::action(ui, remove, theme).clicked())
            })
            .inner
        })
        .inner
}
fn keyboard(
    ui: &mut Ui,
    field: &Response,
    items: &[OptionItem<'_>],
    state: &mut ChoiceState,
    visible: &[usize],
    mode: ChoiceMode,
) -> bool {
    let enabled: Vec<_> = visible
        .iter()
        .copied()
        .filter(|&i| !items[i].disabled)
        .collect();
    if enabled.is_empty() {
        state.highlighted = None;
        return false;
    }
    let mut index = enabled
        .iter()
        .position(|&i| state.highlighted.as_deref() == Some(items[i].id))
        .unwrap_or(0);
    let focus = field.has_focus() || field.lost_focus();
    if focus {
        if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowDown)) {
            index = (index + 1) % enabled.len();
        }
        if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowUp)) {
            index = (index + enabled.len() - 1) % enabled.len();
        }
    }
    state.highlighted = Some(items[enabled[index]].id.to_owned());
    focus
        && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter))
        && state.choose(items[enabled[index]], mode)
}
fn rows(
    ui: &mut Ui,
    items: &[OptionItem<'_>],
    visible: &[usize],
    state: &mut ChoiceState,
    mode: ChoiceMode,
) -> bool {
    let theme = Theme::from_ui(ui);
    let mut changed = false;
    egui::ScrollArea::vertical()
        .max_height(geometry::ROW_HEIGHT * 6.0)
        .show(ui, |ui| {
            for &i in visible {
                let item = items[i];
                ui.push_id(item.id, |ui| {
                    let selected = state.selected.contains(item.id);
                    let row = ui
                        .add_enabled_ui(!item.disabled, |ui| {
                            if mode == ChoiceMode::Multiple {
                                let mut checked = selected;
                                flat::checkbox(ui, &mut checked, item.label, theme)
                            } else {
                                flat::selection_row(
                                    ui,
                                    selected || state.highlighted.as_deref() == Some(item.id),
                                    item.label,
                                    theme,
                                )
                            }
                        })
                        .inner;
                    if row.clicked() && !item.disabled {
                        state.highlighted = Some(item.id.to_owned());
                        changed |= state.choose(item, mode);
                    }
                });
            }
        });
    changed
}
pub struct SearchLabels<'a> {
    pub hint: &'a str,
    pub empty: &'a str,
    pub all: &'a str,
}
pub fn search_panel(
    ui: &mut Ui,
    items: &[OptionItem<'_>],
    state: &mut ChoiceState,
    mode: ChoiceMode,
    labels: &SearchLabels<'_>,
) -> bool {
    let t = Theme::from_ui(ui);
    let field = ui.add(
        flat::singleline(&mut state.query, t)
            .hint_text(labels.hint)
            .desired_width(ui.available_width()),
    );
    let visible = matching(items, &state.query);
    let mut changed = keyboard(ui, &field, items, state, &visible, mode);
    if visible.is_empty() {
        ui.label(
            RichText::new(labels.empty)
                .size(text::CAPTION)
                .color(t.muted),
        );
    } else {
        if mode == ChoiceMode::Multiple && flat::action(ui, labels.all, t).clicked() {
            state.select_visible(items);
            changed = true;
        }
        changed |= rows(ui, items, &visible, state, mode);
    }
    changed
}
pub fn selector(
    ui: &mut Ui,
    id: &str,
    label: &str,
    items: &[OptionItem<'_>],
    state: &mut ChoiceState,
    mode: ChoiceMode,
    labels: &SearchLabels<'_>,
) -> bool {
    let theme = Theme::from_ui(ui);
    let trigger = flat::action(ui, label, theme);
    let mut open = state.open;
    if trigger.clicked() {
        open = !open;
    }
    let result = layers::popover(
        ui,
        id,
        &trigger,
        &mut open,
        label,
        trigger.rect.width().max(180.0),
        |ui| search_panel(ui, items, state, mode, labels),
    );
    let changed = result.unwrap_or(false);
    if changed && mode == ChoiceMode::Single {
        open = false;
        trigger.request_focus();
    }
    state.open = open;
    changed
}
pub fn typeahead(
    ui: &mut Ui,
    id: &str,
    items: &[OptionItem<'_>],
    state: &mut ChoiceState,
    labels: &SearchLabels<'_>,
) -> bool {
    let theme = Theme::from_ui(ui);
    let field = ui.add(
        flat::singleline(&mut state.query, theme)
            .hint_text(labels.hint)
            .desired_width(ui.available_width()),
    );
    let visible = matching(items, &state.query);
    let mut changed = keyboard(ui, &field, items, state, &visible, ChoiceMode::Single);
    if field.changed() || field.gained_focus() {
        state.open = true;
    }
    let mut open = state.open;
    if changed {
        open = false;
    }
    changed |= layers::popover(
        ui,
        id,
        &field,
        &mut open,
        labels.hint,
        field.rect.width(),
        |ui| {
            if visible.is_empty() {
                ui.label(labels.empty);
                false
            } else {
                rows(ui, items, &visible, state, ChoiceMode::Single)
            }
        },
    )
    .unwrap_or(false);
    if changed {
        if let Some(item) = items.iter().find(|item| state.selected.contains(item.id)) {
            state.query = item.label.to_owned();
        }
        open = false;
    }
    state.open = open;
    changed
}
pub fn tokenizer(
    ui: &mut Ui,
    id: &str,
    items: &[OptionItem<'_>],
    state: &mut ChoiceState,
    labels: &SearchLabels<'_>,
    remove: &str,
) -> bool {
    let mut removed = None;
    composition::stack(ui, composition::Flow::Wrap, space::XS, |ui| {
        for item in items.iter().filter(|x| state.selected.contains(x.id)) {
            ui.push_id(item.id, |ui| {
                if token(ui, item.label, Some(remove)) {
                    removed = Some(item.id);
                }
            });
        }
    });
    let mut changed = removed.is_some_and(|id| state.selected.remove(id));
    changed |= selector(
        ui,
        id,
        labels.hint,
        items,
        state,
        ChoiceMode::Multiple,
        labels,
    );
    changed
}
pub fn command_palette(
    ui: &mut Ui,
    id: &str,
    title: &str,
    items: &[OptionItem<'_>],
    state: &mut ChoiceState,
    labels: &SearchLabels<'_>,
    close: &str,
) -> bool {
    if !state.open {
        return false;
    }
    let mut open = state.open;
    let result = layers::dialog(ui, id, title, &mut open, close, |ui| {
        search_panel(ui, items, state, ChoiceMode::Single, labels)
    })
    .unwrap_or(false);
    state.open = open && !result;
    result
}
pub fn overflow_count(width: f32, widths: &[f32], gap: f32, more: f32) -> usize {
    let total = widths.iter().map(|w| w.max(0.0)).sum::<f32>()
        + gap.max(0.0) * widths.len().saturating_sub(1) as f32;
    if total <= width {
        return widths.len();
    }
    let mut used = more.max(0.0);
    for (i, w) in widths.iter().enumerate() {
        used += gap.max(0.0) + w.max(0.0);
        if used > width {
            return i;
        }
    }
    widths.len()
}
pub fn overflow_list(
    ui: &mut Ui,
    labels: &[&str],
    more: &str,
    mut item: impl FnMut(&mut Ui, usize),
    mut overflow: impl FnMut(&mut Ui, &[&str]),
) {
    let t = Theme::from_ui(ui);
    let font = egui::FontId::proportional(text::BODY);
    let width = |s: &str| {
        ui.painter()
            .layout_no_wrap(s.to_owned(), font.clone(), t.ink)
            .size()
            .x
            + space::LG
    };
    let widths: Vec<_> = labels.iter().map(|label| width(label)).collect();
    let count = overflow_count(ui.available_width(), &widths, space::SM, width(more));
    ui.horizontal(|ui| {
        for i in 0..count {
            item(ui, i);
        }
        if count < labels.len() {
            overflow(ui, &labels[count..]);
        }
    });
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selection_and_filter_keep_ids_and_disabled_guards() {
        let mut b = OptionItem::new("b", "Beta");
        b.disabled = true;
        let options = [
            OptionItem::new("a", "Alpha"),
            b,
            OptionItem::new("c", "가나다"),
        ];
        let mut state = ChoiceState::default();
        assert!(state.choose(options[0], ChoiceMode::Single));
        assert!(!state.choose(options[1], ChoiceMode::Single));
        state.query = "가".into();
        state.select_visible(&options);
        assert!(state.selected.contains("a") && state.selected.contains("c"));
        assert_eq!(matching(&options, "BETA"), vec![1]);
    }
    #[test]
    fn overflow_does_not_reserve_space_when_everything_fits() {
        assert_eq!(overflow_count(100.0, &[40.0, 40.0], 8.0, 32.0), 2);
        assert_eq!(overflow_count(70.0, &[40.0, 40.0], 8.0, 32.0), 0);
        assert_eq!(overflow_count(90.0, &[40.0, 40.0, 40.0], 8.0, 32.0), 1);
    }
}

pub fn rating_choice(value: usize, maximum: usize, mark: usize, enabled: bool) -> Option<usize> {
    if !enabled || mark == 0 || mark > maximum || value > maximum {
        return None;
    }
    Some(if mark <= value { mark - 1 } else { mark })
}

pub fn rating(
    ui: &mut Ui,
    id: egui::IdSalt,
    value: &mut usize,
    maximum: usize,
    label: impl Fn(usize) -> String,
    mut paint: impl FnMut(&Ui, egui::Pos2, f32, egui::Color32, bool),
) -> bool {
    if maximum == 0 || *value > maximum {
        return false;
    }
    let old = *value;
    ui.push_id(id, |ui| {
        composition::stack(ui, composition::Flow::Wrap, space::XS, |ui| {
            for mark in 1..=maximum {
                ui.push_id(mark, |ui| {
                    let response = flat::icon_action(
                        ui,
                        "rating-mark",
                        &label(mark),
                        |ui, pos, size, color| {
                            paint(ui, pos, size, color, mark <= old);
                        },
                    );
                    if response.clicked()
                        && let Some(next) = rating_choice(old, maximum, mark, ui.is_enabled())
                    {
                        *value = next;
                    }
                });
            }
        });
    });
    *value != old
}

#[cfg(test)]
mod rating_tests {
    use super::*;

    #[test]
    fn rating_uses_controlled_value_and_existing_icon_targets() {
        assert_eq!(rating_choice(4, 5, 3, true), Some(2));
        assert_eq!(rating_choice(2, 5, 5, true), Some(5));
        assert_eq!(rating_choice(2, 5, 0, true), None);
        assert_eq!(rating_choice(2, 5, 5, false), None);
        let ctx = egui::Context::default();
        let mut value = 3;
        let mut marks = Vec::new();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            marks.clear();
            assert!(!rating(
                ui,
                egui::IdSalt::new("rating"),
                &mut value,
                5,
                |i| format!("{i} of 5"),
                |_, _, _, _, selected| marks.push(selected)
            ));
        });
        output.textures_delta.clear();
        assert_eq!(marks, vec![true, true, true, false, false]);
    }
}
