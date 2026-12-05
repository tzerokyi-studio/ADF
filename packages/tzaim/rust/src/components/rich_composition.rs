use super::{composition, flat, markdown, selection, status};
use crate::{
    Theme,
    tokens::{geometry, space, text},
};
use egui::{Align2, Frame, Margin, Modal, RichText, Ui, Vec2};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawerSide {
    Left,
    Right,
}
#[allow(clippy::too_many_arguments)]
fn edge_panel<R>(
    ui: &mut Ui,
    id: &str,
    title: &str,
    open: &mut bool,
    close: &str,
    anchor: Align2,
    size: Vec2,
    body: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    if !*open {
        return None;
    }
    let ctx = ui.ctx().clone();
    let t = Theme::from_ui(ui);
    let viewport = ctx.content_rect();
    let size = size.min(viewport.size()).max(Vec2::splat(1.0));
    let id = egui::Id::unique(id);
    let modal = Modal::new(id)
        .area(Modal::default_area(id).anchor(anchor, Vec2::ZERO))
        .frame(
            Frame::popup(ui.style())
                .fill(t.modal_surface)
                .inner_margin(Margin::same(space::MD as i8))
                .corner_radius(geometry::MODAL_RADIUS),
        )
        .show(&ctx, |ui| {
            ui.set_min_size((size - Vec2::splat(space::LG * 2.0)).max(Vec2::splat(1.0)));
            ui.set_max_width((size.x - space::LG * 2.0).max(1.0));
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(title).size(text::HEADING).strong());
                if flat::action(ui, close, t).clicked() {
                    *open = false;
                }
            });
            egui::ScrollArea::vertical()
                .max_height((size.y - space::LG * 5.0).max(1.0))
                .show(ui, body)
                .inner
        });
    if modal.backdrop_response.clicked()
        || modal.is_top_modal
            && !modal.any_popup_open
            && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
    {
        *open = false;
    }
    Some(modal.inner)
}
#[allow(clippy::too_many_arguments)]
pub fn drawer<R>(
    ui: &mut Ui,
    id: &str,
    title: &str,
    open: &mut bool,
    close: &str,
    side: DrawerSide,
    width: f32,
    body: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    let viewport = ui.ctx().content_rect();
    edge_panel(
        ui,
        id,
        title,
        open,
        close,
        if side == DrawerSide::Left {
            Align2::LEFT_TOP
        } else {
            Align2::RIGHT_TOP
        },
        egui::vec2(width, viewport.height()),
        body,
    )
}
#[derive(Clone, Copy, Debug, Default)]
pub struct SheetState {
    pub open: bool,
    pub detent: usize,
}
pub fn bottom_sheet<R>(
    ui: &mut Ui,
    id: &str,
    title: &str,
    state: &mut SheetState,
    close: &str,
    detents: &[f32],
    body: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    let viewport = ui.ctx().content_rect();
    if detents.is_empty() {
        state.detent = 0;
    } else {
        state.detent = state.detent.min(detents.len() - 1);
    }
    let fraction = detents
        .get(state.detent)
        .copied()
        .filter(|v| v.is_finite())
        .unwrap_or(0.5)
        .clamp(0.25, 1.0);
    let mut open = state.open;
    let result = edge_panel(
        ui,
        id,
        title,
        &mut open,
        close,
        Align2::CENTER_BOTTOM,
        egui::vec2(viewport.width(), viewport.height() * fraction),
        |ui| {
            let (r, response) = ui.allocate_exact_size(
                egui::vec2(ui.available_width(), space::LG),
                egui::Sense::drag(),
            );
            let theme = Theme::from_ui(ui);
            ui.painter().rect_filled(
                egui::Rect::from_center_size(r.center(), egui::vec2(space::XXL, space::XS)),
                space::XS,
                theme.muted,
            );
            let drag_id = response.id.with("sheet-delta");
            if response.drag_started() {
                ui.ctx().data_mut(|d| d.insert_temp(drag_id, 0.0_f32));
            }
            if let Some(delta) = response.total_drag_delta() {
                ui.ctx().data_mut(|d| d.insert_temp(drag_id, delta.y));
            }
            if response.drag_stopped() {
                let delta = ui.ctx().data(|d| d.get_temp::<f32>(drag_id)).unwrap_or(0.0);
                if delta > space::XXL {
                    state.detent = state.detent.saturating_sub(1);
                } else if delta < -space::XXL {
                    state.detent = (state.detent + 1).min(detents.len().saturating_sub(1));
                }
            }
            body(ui)
        },
    );
    state.open = open;
    result
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sender {
    User,
    Assistant,
}
#[derive(Clone, Debug)]
pub struct ChatMessage {
    pub sender: Sender,
    pub body: String,
    pub blocks: Vec<markdown::MarkdownBlock>,
}
impl ChatMessage {
    pub fn new(sender: Sender, body: String) -> Self {
        let blocks = markdown::parse_markdown(&body);
        Self {
            sender,
            body,
            blocks,
        }
    }
}
#[derive(Clone, Debug, Default)]
pub struct ChatState {
    pub messages: Vec<ChatMessage>,
    pub draft: String,
    pub streaming: bool,
}
#[derive(Debug, Default)]
pub struct ChatIntent {
    pub send: Option<String>,
    pub stop: bool,
    pub link: Option<String>,
    pub copy: Option<String>,
}
pub struct ChatLabels<'a> {
    pub hint: &'a str,
    pub send: &'a str,
    pub stop: &'a str,
    pub user: &'a str,
    pub assistant: &'a str,
    pub copy: &'a str,
}
pub fn chat(ui: &mut Ui, state: &mut ChatState, labels: &ChatLabels<'_>) -> ChatIntent {
    let theme = Theme::from_ui(ui);
    let mut result = ChatIntent::default();
    egui::ScrollArea::vertical()
        .max_height(360.0)
        .show(ui, |ui| {
            for (index, message) in state.messages.iter().enumerate() {
                ui.push_id(index, |ui| {
                    let name = if message.sender == Sender::User {
                        labels.user
                    } else {
                        labels.assistant
                    };
                    composition::section(
                        ui,
                        if message.sender == Sender::User {
                            composition::SectionSurface::Quiet
                        } else {
                            composition::SectionSurface::Plain
                        },
                        |ui| {
                            ui.label(
                                RichText::new(name)
                                    .size(text::CAPTION)
                                    .strong()
                                    .color(theme.muted),
                            );
                            let response = markdown::markdown(ui, &message.blocks, labels.copy);
                            if response.link_clicked.is_some() {
                                result.link = response.link_clicked;
                            }
                            if response.copy_requested.is_some() {
                                result.copy = response.copy_requested;
                            }
                        },
                    );
                });
            }
        });
    ui.add(
        flat::multiline(&mut state.draft, theme)
            .hint_text(labels.hint)
            .desired_rows(3)
            .desired_width(ui.available_width()),
    );
    if state.streaming {
        result.stop = flat::action(ui, labels.stop, theme).clicked();
    } else if ui
        .add_enabled_ui(!state.draft.trim().is_empty(), |ui| {
            flat::action(ui, labels.send, theme)
        })
        .inner
        .clicked()
    {
        result.send = Some(std::mem::take(&mut state.draft));
    }
    result
}
#[derive(Clone, Debug, PartialEq)]
pub enum FilterValue {
    Text(String),
    Integer(i64),
    Float(f64),
    Choice(String),
    Empty,
}
#[derive(Clone, Copy, Debug)]
pub enum ValueKind<'a> {
    Text,
    Integer { min: i64, max: i64 },
    Float { min: f64, max: f64 },
    Choice(&'a [(&'a str, &'a str)]),
    Empty,
}
impl ValueKind<'_> {
    pub fn parse(self, s: &str) -> Option<FilterValue> {
        let s = s.trim();
        match self {
            Self::Text => (!s.is_empty()).then(|| FilterValue::Text(s.to_owned())),
            Self::Integer { min, max } => s
                .parse::<i64>()
                .ok()
                .filter(|v| *v >= min && *v <= max)
                .map(FilterValue::Integer),
            Self::Float { min, max } => s
                .parse::<f64>()
                .ok()
                .filter(|v| v.is_finite() && *v >= min && *v <= max)
                .map(FilterValue::Float),
            Self::Choice(values) => values
                .iter()
                .any(|(id, _)| *id == s)
                .then(|| FilterValue::Choice(s.to_owned())),
            Self::Empty => Some(FilterValue::Empty),
        }
    }
}
impl FilterValue {
    pub fn display(&self) -> String {
        match self {
            Self::Text(s) | Self::Choice(s) => s.clone(),
            Self::Integer(v) => v.to_string(),
            Self::Float(v) => v.to_string(),
            Self::Empty => String::new(),
        }
    }
}
pub struct FilterOperator<'a> {
    pub id: &'a str,
    pub label: &'a str,
    pub kind: ValueKind<'a>,
}
pub struct FilterField<'a> {
    pub id: &'a str,
    pub label: &'a str,
    pub operators: &'a [FilterOperator<'a>],
}
#[derive(Clone, Debug, PartialEq)]
pub struct Filter {
    pub field: String,
    pub operator: String,
    pub value: FilterValue,
    pub read_only: bool,
}
#[derive(Clone, Debug, Default)]
pub struct PowerSearchState {
    pub filters: Vec<Filter>,
    pub field: usize,
    pub operator: usize,
    pub draft: String,
}
pub struct FilterLabels<'a> {
    pub add: &'a str,
    pub remove: &'a str,
    pub value: &'a str,
    pub invalid: &'a str,
}
pub fn power_search(
    ui: &mut Ui,
    fields: &[FilterField<'_>],
    state: &mut PowerSearchState,
    labels: &FilterLabels<'_>,
) -> bool {
    let theme = Theme::from_ui(ui);
    let mut changed = false;
    let mut remove = None;
    composition::stack(ui, composition::Flow::Wrap, space::XS, |ui| {
        for (index, filter) in state.filters.iter().enumerate() {
            let field = fields.iter().find(|f| f.id == filter.field);
            let operator = field.and_then(|f| f.operators.iter().find(|o| o.id == filter.operator));
            let value = filter.value.display();
            let label = format!(
                "{} {} {}",
                field.map_or(filter.field.as_str(), |f| f.label),
                operator.map_or(filter.operator.as_str(), |o| o.label),
                value
            );
            ui.push_id(index, |ui| {
                if selection::token(ui, &label, (!filter.read_only).then_some(labels.remove)) {
                    remove = Some(index);
                }
            });
        }
    });
    if let Some(index) = remove {
        state.filters.remove(index);
        changed = true;
    }
    if fields.is_empty() {
        return changed;
    }
    state.field = state.field.min(fields.len() - 1);
    let field_choices: Vec<_> = fields
        .iter()
        .enumerate()
        .map(|(i, f)| (i, f.label))
        .collect();
    if flat::collection_choice(
        ui,
        "filter-field",
        fields[state.field].label,
        &mut state.field,
        &field_choices,
    ) {
        state.operator = 0;
        state.draft.clear();
    }
    let field = &fields[state.field];
    if field.operators.is_empty() {
        return changed;
    }
    state.operator = state.operator.min(field.operators.len() - 1);
    let ops: Vec<_> = field
        .operators
        .iter()
        .enumerate()
        .map(|(i, o)| (i, o.label))
        .collect();
    if flat::collection_choice(
        ui,
        "filter-operator",
        field.operators[state.operator].label,
        &mut state.operator,
        &ops,
    ) {
        state.draft.clear();
    }
    let operator = &field.operators[state.operator];
    match operator.kind {
        ValueKind::Empty => {}
        ValueKind::Choice(options) => {
            let mut selected = options
                .iter()
                .position(|(id, _)| *id == state.draft)
                .unwrap_or(0);
            if let Some((id, label)) = options.get(selected) {
                let choices: Vec<_> = options
                    .iter()
                    .enumerate()
                    .map(|(i, (_, label))| (i, *label))
                    .collect();
                if flat::collection_choice(ui, "filter-value", label, &mut selected, &choices) {
                    state.draft = options[selected].0.to_owned();
                } else if state.draft.is_empty() {
                    state.draft = (*id).to_owned();
                }
            }
        }
        _ => {
            ui.add(
                flat::singleline(&mut state.draft, theme)
                    .hint_text(labels.value)
                    .desired_width(ui.available_width()),
            );
        }
    }
    let parsed = operator.kind.parse(&state.draft);
    if !state.draft.is_empty() && parsed.is_none() {
        status::field_status(ui, status::Tone::Warning, labels.invalid);
    }
    if ui
        .add_enabled_ui(parsed.is_some(), |ui| flat::action(ui, labels.add, theme))
        .inner
        .clicked()
        && let Some(value) = parsed
    {
        state.filters.push(Filter {
            field: field.id.to_owned(),
            operator: operator.id.to_owned(),
            value,
            read_only: false,
        });
        state.draft.clear();
        changed = true;
    }
    changed
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn typed_filters_reject_invalid_or_out_of_range() {
        assert_eq!(ValueKind::Integer { min: 0, max: 10 }.parse("11"), None);
        assert_eq!(
            ValueKind::Integer { min: 0, max: 10 }.parse("5"),
            Some(FilterValue::Integer(5))
        );
        assert!(
            ValueKind::Float { min: 0.0, max: 1.0 }
                .parse("NaN")
                .is_none()
        );
    }
}
