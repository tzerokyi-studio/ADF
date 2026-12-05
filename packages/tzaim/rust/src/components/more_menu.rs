use egui::{Role, Ui, UiBuilder, WidgetInfo};
use std::borrow::Cow;
#[derive(Clone, Debug)]
pub enum MoreMenuItem<'a> {
    Action {
        key: Cow<'a, str>,
        label: Cow<'a, str>,
        shortcut: Option<Cow<'a, str>>,
        disabled: bool,
    },
    Divider,
    Section {
        title: Cow<'a, str>,
        items: Vec<Self>,
    },
}
impl<'a> MoreMenuItem<'a> {
    #[must_use]
    pub fn action(key: impl Into<Cow<'a, str>>, label: impl Into<Cow<'a, str>>) -> Self {
        Self::Action {
            key: key.into(),
            label: label.into(),
            shortcut: None,
            disabled: false,
        }
    }
    #[must_use]
    pub fn shortcut(self, text: impl Into<Cow<'a, str>>) -> Self {
        match self {
            Self::Action {
                key,
                label,
                disabled,
                ..
            } => Self::Action {
                key,
                label,
                disabled,
                shortcut: Some(text.into()),
            },
            other => other,
        }
    }

    pub fn disabled(self, value: bool) -> Self {
        match self {
            Self::Action {
                key,
                label,
                shortcut,
                ..
            } => Self::Action {
                key,
                label,
                shortcut,
                disabled: value,
            },
            other => other,
        }
    }
    #[must_use]
    pub const fn divider() -> Self {
        Self::Divider
    }
    #[must_use]
    pub fn section(title: impl Into<Cow<'a, str>>, items: Vec<Self>) -> Self {
        Self::Section {
            title: title.into(),
            items,
        }
    }
}

pub(crate) fn show_items(ui: &mut Ui, items: &[MoreMenuItem<'_>], selected: &mut Option<String>) {
    for (index, item) in items.iter().enumerate() {
        ui.push_id(index, |ui| match item {
            MoreMenuItem::Action {
                key,
                label,
                shortcut,
                disabled,
            } => {
                let (rect, response) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width().max(160.0), 32.0),
                    egui::Sense::click(),
                );
                let visuals = ui.visuals();
                if !*disabled && (response.hovered() || response.has_focus()) {
                    ui.painter().rect_filled(
                        rect.shrink2(egui::vec2(3.0, 1.0)),
                        egui::CornerRadius::same(7),
                        visuals.widgets.hovered.bg_fill.gamma_multiply(0.38),
                    );
                }
                let ink = if *disabled {
                    visuals.weak_text_color().gamma_multiply(0.6)
                } else {
                    visuals.text_color()
                };
                ui.painter().text(
                    rect.left_center() + egui::vec2(11.0, 0.0),
                    egui::Align2::LEFT_CENTER,
                    label.as_ref(),
                    egui::FontId::proportional(13.0),
                    ink,
                );
                if let Some(keys) = shortcut {
                    ui.painter().text(
                        rect.right_center() - egui::vec2(11.0, 0.0),
                        egui::Align2::RIGHT_CENTER,
                        keys.as_ref(),
                        egui::FontId::proportional(11.0),
                        visuals.weak_text_color(),
                    );
                }
                response.widget_info(|| {
                    WidgetInfo::labeled(Role::MenuItem, !*disabled, label.as_ref())
                });
                if !*disabled && response.clicked() {
                    *selected = Some(key.to_string());
                    ui.close();
                }
            }
            MoreMenuItem::Divider => {
                ui.separator();
            }
            MoreMenuItem::Section { title, items } => {
                ui.scope_builder(
                    UiBuilder::new()
                        .id_salt("section")
                        .accessibility_role(Role::Group)
                        .accessibility_label(title.to_string()),
                    |ui| {
                        ui.label(egui::RichText::new(title.as_ref()).strong().small());
                        show_items(ui, items, selected);
                    },
                );
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn disabled_action_keeps_intent_but_blocks_activation() {
        let item = MoreMenuItem::action("delete", "Delete").disabled(true);
        assert!(matches!(item, MoreMenuItem::Action { disabled: true, .. }));
        assert!(matches!(MoreMenuItem::divider(), MoreMenuItem::Divider));
        let with_hint = MoreMenuItem::action("select-all", "Select all").shortcut("Ctrl+A");
        assert!(matches!(
            with_hint,
            MoreMenuItem::Action {
                shortcut: Some(_),
                ..
            }
        ));
    }
}
