use super::{
    composition, flat,
    status::{self, Tone},
};
use crate::{
    Theme,
    tokens::{space, text},
};
use egui::{Align, Frame, Layout, Margin, Response, RichText, Sense, Ui};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Optionality {
    #[default]
    Unspecified,
    Required,
    Optional,
}
pub struct Field<'a> {
    pub label: &'a str,
    pub description: Option<&'a str>,
    pub optionality: Optionality,
    pub indicator: Option<&'a str>,
    pub enabled: bool,
    pub feedback: Option<(Tone, &'a str)>,
}
impl<'a> Field<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            description: None,
            optionality: Optionality::Unspecified,
            indicator: None,
            enabled: true,
            feedback: None,
        }
    }
    pub fn show(self, ui: &mut Ui, control: impl FnOnce(&mut Ui) -> Response) -> Response {
        let theme = Theme::from_ui(ui);
        let label = field_label(
            ui,
            self.label,
            self.indicator
                .filter(|_| self.optionality != Optionality::Unspecified),
        );
        let response = ui.add_enabled_ui(self.enabled, control).inner;
        if label.clicked() && self.enabled {
            response.request_focus();
        }
        if let Some(description) = self.description {
            ui.label(
                RichText::new(description)
                    .size(text::CAPTION)
                    .color(theme.muted),
            );
        }
        if let Some((tone, message)) = self.feedback {
            status::field_status(ui, tone, message);
        }
        response
    }
}
pub fn field_label(ui: &mut Ui, label: &str, indicator: Option<&str>) -> Response {
    let theme = Theme::from_ui(ui);
    ui.horizontal_wrapped(|ui| {
        let response = ui.add(
            egui::Label::new(RichText::new(label).strong().size(text::BODY)).sense(Sense::click()),
        );
        if let Some(indicator) = indicator {
            ui.label(
                RichText::new(indicator)
                    .size(text::CAPTION)
                    .color(theme.muted),
            );
        }
        response
    })
    .inner
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FormDirection {
    #[default]
    Vertical,
    Adaptive,
}
pub fn form_layout(
    ui: &mut Ui,
    direction: FormDirection,
    minimum: f32,
    count: usize,
    mut field: impl FnMut(&mut Ui, usize),
) {
    if count == 0 {
        return;
    }
    let columns = if direction == FormDirection::Adaptive
        && ui.available_width() >= minimum.max(1.0) * 2.0 + space::MD
    {
        2
    } else {
        1
    };
    for row in (0..count).step_by(columns) {
        if columns == 2 {
            ui.columns(2, |uis| {
                for (index, ui) in uis.iter_mut().enumerate() {
                    if row + index < count {
                        ui.push_id(row + index, |ui| field(ui, row + index));
                    }
                }
            });
        } else {
            ui.push_id(row, |ui| field(ui, row));
        }
        if row + columns < count {
            ui.add_space(space::MD);
        }
    }
}
pub fn input_group(
    ui: &mut Ui,
    value: &mut String,
    prefix: Option<&str>,
    suffix: Option<&str>,
    hint: &str,
) -> Response {
    let theme = Theme::from_ui(ui);
    Frame::new()
        .fill(theme.rail)
        .corner_radius(flat::INPUT_RADIUS)
        .inner_margin(Margin::symmetric(space::SM as i8, 0))
        .show(ui, |ui| {
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                let font = egui::FontId::proportional(text::BODY);
                if let Some(prefix) = prefix {
                    ui.label(RichText::new(prefix).color(theme.muted));
                }
                let suffix_width = suffix.map_or(0.0, |s| {
                    ui.painter()
                        .layout_no_wrap(s.to_owned(), font.clone(), theme.muted)
                        .size()
                        .x
                        + ui.spacing().item_spacing.x
                });
                let desired = (ui.available_width() - suffix_width).max(1.0);
                let response = ui.add(
                    flat::singleline(value, theme)
                        .frame(Frame::new())
                        .hint_text(hint)
                        .desired_width(desired),
                );
                if let Some(suffix) = suffix {
                    ui.label(RichText::new(suffix).color(theme.muted));
                }
                response
            })
            .inner
        })
        .inner
}
pub fn button_group(ui: &mut Ui, labels: &[&str], enabled: bool) -> Option<usize> {
    let theme = Theme::from_ui(ui);
    ui.add_enabled_ui(enabled, |ui| {
        composition::stack(ui, composition::Flow::Wrap, space::SM, |ui| {
            let mut clicked = None;
            for (index, label) in labels.iter().enumerate() {
                ui.push_id(index, |ui| {
                    if flat::action(ui, *label, theme).clicked() {
                        clicked = Some(index);
                    }
                });
            }
            clicked
        })
        .inner
    })
    .inner
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn adaptive_form_invokes_each_field_once() {
        let ctx = egui::Context::default();
        let mut seen = vec![];
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            form_layout(ui, FormDirection::Adaptive, 140.0, 5, |_, index| {
                seen.push(index)
            });
        });
        output.textures_delta.clear();
        assert_eq!(seen, vec![0, 1, 2, 3, 4]);
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct CodeInput {
    value: String,
    length: usize,
}

impl CodeInput {
    pub fn new(length: usize) -> Option<Self> {
        (1..=64).contains(&length).then(|| Self {
            value: String::new(),
            length,
        })
    }

    pub fn value(&self) -> &str {
        &self.value
    }

    pub fn complete(&self) -> bool {
        self.value.len() == self.length
    }
}

impl egui::TextBuffer for CodeInput {
    fn is_mutable(&self) -> bool {
        true
    }

    fn as_str(&self) -> &str {
        &self.value
    }

    fn insert_text(&mut self, text: &str, index: egui::text::CharIndex) -> usize {
        let available = self.length - self.value.len();
        let digits: String = text
            .chars()
            .filter_map(|c| match c {
                '0'..='9' => Some(c),
                '０'..='９' => char::from_u32('0' as u32 + c as u32 - '０' as u32),
                _ => None,
            })
            .take(available)
            .collect();
        self.value
            .insert_str(index.0.min(self.value.len()), &digits);
        digits.len()
    }

    fn delete_char_range(&mut self, range: std::ops::Range<egui::text::CharIndex>) {
        let start = range.start.0.min(self.value.len());
        let end = range.end.0.min(self.value.len());
        if start <= end {
            self.value.replace_range(start..end, "");
        }
    }

    fn type_id(&self) -> std::any::TypeId {
        std::any::TypeId::of::<Self>()
    }
}

pub struct CodeInputResponse {
    pub response: Response,
    pub completed: bool,
}

pub fn code_input(
    ui: &mut Ui,
    state: &mut CodeInput,
    label: &str,
    masked: bool,
) -> CodeInputResponse {
    let theme = Theme::from_ui(ui);
    let response = Field::new(label).show(ui, |ui| {
        ui.add(flat::singleline(state, theme).password(masked))
    });
    let completed = response.changed() && state.complete();
    CodeInputResponse {
        response,
        completed,
    }
}

#[cfg(test)]
mod code_input_tests {
    use super::*;
    use egui::{TextBuffer, text::CharIndex};

    #[test]
    fn code_buffer_filters_caps_deletes_and_keeps_leading_zero() {
        let mut code = CodeInput::new(4).unwrap();
        assert_eq!(code.insert_text("０a12９8", CharIndex(0)), 4);
        assert_eq!(code.value(), "0129");
        assert!(code.complete());
        assert_eq!(code.insert_text("5", CharIndex(4)), 0);
        code.delete_char_range(CharIndex(1)..CharIndex(3));
        assert_eq!(code.value(), "09");
        assert!(!code.complete());
        assert_eq!(code.insert_text("３4", CharIndex(1)), 2);
        assert_eq!(code.value(), "0349");
        assert!(CodeInput::new(0).is_none());
    }
}
