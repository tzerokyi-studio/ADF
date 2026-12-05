
use std::borrow::Cow;

use super::{
    feedback_action::{Button, ButtonVariant},
    feedback_theme::ThemeMode,
};
use egui::{
    Align2, Color32, CornerRadius, EventFilter, FontId, Key, Modifiers, Popup, PopupCloseBehavior,
    Rect, Response, Role, Sense, Ui, UiBuilder, WidgetInfo, vec2,
};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum NavHeadingMenuSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl NavHeadingMenuSize {
    #[must_use]
    pub const fn min_width(self) -> f32 {
        match self {
            Self::Small => 160.0,
            Self::Medium => 200.0,
            Self::Large => 240.0,
        }
    }
    const fn padding(self) -> f32 {
        match self {
            Self::Small => 4.0,
            Self::Medium => 8.0,
            Self::Large => 12.0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct NavHeadingMenuItem<'a> {
    pub key: Cow<'a, str>,
    pub label: Cow<'a, str>,
    pub description: Option<Cow<'a, str>>,
    pub href: Option<Cow<'a, str>>,
    pub disabled: bool,
}

impl<'a> NavHeadingMenuItem<'a> {
    #[must_use]
    pub fn new(key: impl Into<Cow<'a, str>>, label: impl Into<Cow<'a, str>>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            description: None,
            href: None,
            disabled: false,
        }
    }
    #[must_use]
    pub fn description(mut self, text: impl Into<Cow<'a, str>>) -> Self {
        self.description = Some(text.into());
        self
    }
    #[must_use]
    pub fn href(mut self, url: impl Into<Cow<'a, str>>) -> Self {
        self.href = Some(url.into());
        self
    }
    #[must_use]
    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }
}

#[derive(Debug)]
pub struct NavHeadingMenuResponse {
    pub trigger: Response,
    pub popup_rect: Option<Rect>,
    pub open: bool,
    pub changed: bool,
    pub selected: Option<String>,
    pub selected_href: Option<String>,
    pub focused_key: Option<String>,
}

pub struct NavHeadingMenu<'a> {
    id: Cow<'a, str>,
    heading: Cow<'a, str>,
    items: Vec<NavHeadingMenuItem<'a>>,
    size: NavHeadingMenuSize,
    min_width: Option<f32>,
    connected_width: Option<f32>,
    theme: Option<ThemeMode>,
    disabled: bool,
}

#[derive(Clone, Copy, Debug, Default)]
struct FocusState {
    was_open: bool,
    focused: Option<usize>,
}

impl<'a> NavHeadingMenu<'a> {
    #[must_use]
    pub fn new(id: impl Into<Cow<'a, str>>, heading: impl Into<Cow<'a, str>>) -> Self {
        Self {
            id: id.into(),
            heading: heading.into(),
            items: Vec::new(),
            size: NavHeadingMenuSize::Medium,
            min_width: None,
            connected_width: None,
            theme: None,
            disabled: false,
        }
    }
    #[must_use]
    pub fn item(mut self, value: NavHeadingMenuItem<'a>) -> Self {
        self.items.push(value);
        self
    }
    #[must_use]
    pub fn items(mut self, values: impl IntoIterator<Item = NavHeadingMenuItem<'a>>) -> Self {
        self.items.extend(values);
        self
    }
    #[must_use]
    pub fn size(mut self, value: NavHeadingMenuSize) -> Self {
        self.size = value;
        self
    }
    #[must_use]
    pub fn min_width(mut self, value: f32) -> Self {
        if value.is_finite() && value > 0.0 {
            self.min_width = Some(value);
        }
        self
    }
    #[must_use]
    pub fn connected_width(mut self, value: f32) -> Self {
        if value.is_finite() && value > 0.0 {
            self.connected_width = Some(value);
        }
        self
    }

    #[must_use]
    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }
    #[must_use]
    pub fn theme(mut self, value: ThemeMode) -> Self {
        self.theme = Some(value);
        self
    }

    pub fn show(self, ui: &mut Ui, open: &mut bool) -> NavHeadingMenuResponse {
        ui.push_id(self.id.as_ref(), |ui| {
            let previous_open = *open;
            let mut state = ui
                .ctx()
                .memory(|m| m.data.get_temp::<FocusState>(ui.scope_id().with("focus")))
                .unwrap_or_default();
            let theme = self.theme.unwrap_or_else(|| ThemeMode::from_ui(ui));
            let mut trigger_button = Button::new(self.heading.as_ref())
                .variant(ButtonVariant::Ghost)
                .theme(theme)
                .disabled(self.disabled);
            if let Some(width) = self.connected_width {
                trigger_button = trigger_button.width(width);
            }
            let trigger = trigger_button.show(ui);
            if self.disabled {
                *open = false;
            } else if trigger.clicked() {
                *open = !*open;
            }
            let new_open = *open && !state.was_open;
            if new_open {
                state.focused = self.items.iter().position(|x| !x.disabled);
            }
            let mut selected = None;
            let mut selected_href = None;
            let width = self.min_width.unwrap_or(self.size.min_width()).max(1.0);
            let popup_frame = egui::Frame::popup(ui.style())
                .fill(if theme == ThemeMode::Dark {
                    Color32::from_rgb(29, 30, 32)
                } else {
                    Color32::WHITE
                })
                .stroke(egui::Stroke::new(
                    1.0,
                    if theme == ThemeMode::Dark {
                        Color32::from_rgb(66, 69, 73)
                    } else {
                        Color32::from_rgb(210, 218, 227)
                    },
                ));
            let popup_frame = if self.connected_width.is_some() {
                popup_frame.inner_margin(egui::Margin::same(0))
            } else {
                popup_frame
            };
            let mut popup = Popup::menu(&trigger).frame(popup_frame);
            if self.connected_width.is_some() {
                popup = popup.gap(0.0);
            }
            let output = popup
                .open_bool(open)
                .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
                .accessible_name(self.heading.as_ref())
                .show(|popup_ui| {
                    *popup_ui.visuals_mut() = if theme == ThemeMode::Dark {
                        egui::Visuals::dark()
                    } else {
                        egui::Visuals::light()
                    };
                    if let Some(connected_width) = self.connected_width {
                        popup_ui.set_width(connected_width);
                        popup_ui.set_max_width(connected_width);
                    } else {
                        popup_ui.set_min_width(width);
                    }
                    popup_ui.scope_builder(UiBuilder::new().id_salt("nav-menu"), |ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        let mut rows = Vec::<(usize, Response)>::new();
                        for (index, item) in self.items.iter().enumerate() {
                            let row_width = self.connected_width.unwrap_or(width);
                            let response = ui
                                .push_id(index, |ui| {
                                    draw_row(ui, item, row_width, self.size, theme)
                                })
                                .inner;
                            rows.push((index, response));
                        }

                        let observed = rows.iter().find(|(_, r)| r.has_focus()).map(|(i, _)| *i);
                        if let Some(focused) = observed {
                            state.focused = Some(focused);
                        }
                        if let Some(focused) = state.focused
                            && let Some((_, response)) = rows.iter().find(|(i, _)| *i == focused)
                        {
                            ui.ctx().memory_mut(|m| {
                                m.set_focus_lock_filter(
                                    response.id,
                                    EventFilter {
                                        vertical_arrows: true,
                                        ..EventFilter::default()
                                    },
                                );
                            });
                        }
                        if new_open {
                            if let Some(index) = state.focused
                                && let Some((_, response)) = rows.iter().find(|(i, _)| *i == index)
                            {
                                ui.ctx().memory_mut(|m| m.request_focus(response.id));
                            }
                        } else if let Some(current) = state.focused
                            && let Some(next) = navigation_target(ui, current, &self.items)
                        {
                            state.focused = Some(next);
                            if let Some((_, response)) = rows.iter().find(|(i, _)| *i == next) {
                                ui.ctx().memory_mut(|m| m.request_focus(response.id));
                                ui.scroll_to_rect(response.rect, Some(egui::Align::Center));
                            }
                        }

                        let activated_index = rows
                            .iter()
                            .find(|(_, response)| response.clicked())
                            .map(|(index, _)| *index);
                        let keyboard_activate = state.focused.is_some()
                            && ui.input_mut(|i| {
                                i.consume_key(Modifiers::NONE, Key::Enter)
                                    || i.consume_key(Modifiers::NONE, Key::Space)
                            });
                        let target = activated_index.or(if keyboard_activate {
                            state.focused
                        } else {
                            None
                        });
                        if let Some(index) = target
                            && let Some(item) = self.items.get(index)
                            && !item.disabled
                        {
                            selected = Some(item.key.to_string());
                            selected_href = item.href.as_ref().map(ToString::to_string);
                            ui.close();
                        }
                    });
                });
            if selected.is_some() {
                *open = false;
            }
            if !*open {
                state.focused = None;
            }
            state.was_open = *open;
            ui.ctx()
                .memory_mut(|m| m.data.insert_temp(ui.scope_id().with("focus"), state));
            NavHeadingMenuResponse {
                trigger,
                popup_rect: output.map(|r| r.response.rect),
                open: *open,
                changed: *open != previous_open,
                selected,
                selected_href,
                focused_key: state
                    .focused
                    .and_then(|i| self.items.get(i))
                    .map(|item| item.key.to_string()),
            }
        })
        .inner
    }
}

fn draw_row(
    ui: &mut Ui,
    item: &NavHeadingMenuItem<'_>,
    width: f32,
    size: NavHeadingMenuSize,
    theme: ThemeMode,
) -> Response {
    let padding = size.padding();
    let height = if item.description.is_some() {
        56.0
    } else {
        24.0 + padding * 2.0
    };
    let actual_width = width.min(ui.available_width().max(1.0));
    let (rect, response) = ui.allocate_exact_size(vec2(actual_width, height), Sense::click());
    response
        .widget_info(|| WidgetInfo::labeled(Role::MenuItem, !item.disabled, item.label.as_ref()));
    let painter = ui.painter().with_clip_rect(rect);
    let focused = response.has_focus();
    if response.hovered() || focused {
        let tint = if theme == ThemeMode::Dark {
            Color32::from_rgba_unmultiplied(223, 226, 229, 35)
        } else {
            Color32::from_rgba_unmultiplied(5, 54, 89, 20)
        };
        painter.rect_filled(rect, CornerRadius::same(5), tint);
    }
    let colors = theme.colors();
    let ink = if item.disabled {
        colors.disabled
    } else {
        colors.primary
    };
    let left = rect.left() + padding;
    let top = rect.top()
        + if item.description.is_some() {
            8.0
        } else {
            height * 0.5
        };
    let alignment = if item.description.is_some() {
        Align2::LEFT_TOP
    } else {
        Align2::LEFT_CENTER
    };
    painter.text(
        egui::pos2(left, top),
        alignment,
        item.label.as_ref(),
        FontId::proportional(14.0),
        ink,
    );
    if let Some(description) = &item.description {
        painter.text(
            egui::pos2(left, rect.top() + 29.0),
            Align2::LEFT_TOP,
            description.as_ref(),
            FontId::proportional(12.0),
            if item.disabled {
                colors.disabled
            } else {
                colors.secondary
            },
        );
    }
    response
}

fn navigation_target(
    ui: &mut Ui,
    current: usize,
    items: &[NavHeadingMenuItem<'_>],
) -> Option<usize> {
    if items.is_empty() {
        return None;
    }
    let next = ui.input_mut(|i| {
        if i.consume_key(Modifiers::NONE, Key::Home) {
            Some(0)
        } else if i.consume_key(Modifiers::NONE, Key::End) {
            Some(items.len() - 1)
        } else if i.consume_key(Modifiers::NONE, Key::ArrowDown) {
            Some((current + 1) % items.len())
        } else if i.consume_key(Modifiers::NONE, Key::ArrowUp) {
            Some((current + items.len() - 1) % items.len())
        } else {
            None
        }
    });
    if next.is_some() {
        return next;
    }
    let input = ui.input(|i| {
        i.events.iter().find_map(|event| match event {
            egui::Event::Text(text) if !text.is_empty() => Some(
                text.chars()
                    .next()
                    .unwrap_or_default()
                    .to_lowercase()
                    .to_string(),
            ),
            _ => None,
        })
    })?;
    (1..=items.len())
        .map(|delta| (current + delta) % items.len())
        .find(|&index| items[index].label.to_lowercase().starts_with(&input))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_size_widths_and_boundaries() {
        assert_eq!(NavHeadingMenuSize::Small.min_width(), 160.0);
        assert_eq!(NavHeadingMenuSize::Medium.min_width(), 200.0);
        assert_eq!(NavHeadingMenuSize::Large.min_width(), 240.0);
        let menu = NavHeadingMenu::new("nav", "Navigation");
        assert_eq!(menu.size, NavHeadingMenuSize::Medium);
        assert!(menu.min_width(f32::NAN).min_width.is_none());
    }

    #[test]
    fn connected_width_is_opt_in_and_does_not_change_action_menus() {
        let action = NavHeadingMenu::new("action", "Open");
        assert!(action.connected_width.is_none());
        let connected = NavHeadingMenu::new("picker", "Sort").connected_width(192.0);
        assert_eq!(connected.connected_width, Some(192.0));
        assert!(
            NavHeadingMenu::new("picker", "Sort")
                .connected_width(f32::NAN)
                .connected_width
                .is_none()
        );
    }

    #[test]
    fn attached_menu_aligns_on_the_first_open_frame() {
        let ctx = egui::Context::default();
        let mut open = true;
        let mut measured = None;
        let mut output = ctx.run_ui(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let response = NavHeadingMenu::new("first-open", "정렬")
                    .connected_width(190.0)
                    .item(NavHeadingMenuItem::new(
                        "one",
                        "Long localized option 이름 가나다",
                    ))
                    .show(ui, &mut open);
                measured = Some((response.trigger.rect, response.popup_rect));
            });
        });
        output.textures_delta.clear();
        let (trigger, popup) = measured.expect("menu was rendered");
        let popup = popup.expect("first-open popup was rendered");
        assert!(
            (popup.left() - trigger.left()).abs() <= 2.0,
            "detached left edge: trigger={trigger:?}, popup={popup:?}"
        );
        assert!(
            (popup.top() - trigger.bottom()).abs() <= 2.0,
            "detached vertical edge: trigger={trigger:?}, popup={popup:?}"
        );
        assert!(
            (popup.width() - trigger.width()).abs() <= 2.0,
            "width mismatch: trigger={trigger:?}, popup={popup:?}"
        );
    }

    #[test]
    fn disabled_links_keep_label_but_not_activatable() {
        let item = NavHeadingMenuItem::new("delete", "Delete")
            .href("https://example.com")
            .disabled(true);
        assert!(item.disabled);
        assert_eq!(item.href.as_deref(), Some("https://example.com"));
    }
}
