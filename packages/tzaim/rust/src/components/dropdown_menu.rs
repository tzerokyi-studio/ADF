
use std::borrow::Cow;

use super::{
    feedback_theme::ThemeMode,
    nav_heading_menu::{
        NavHeadingMenu, NavHeadingMenuItem, NavHeadingMenuResponse, NavHeadingMenuSize,
    },
};
use egui::Ui;

#[derive(Clone, Debug)]
pub struct DropdownMenuItem<'a> {
    pub key: Cow<'a, str>,
    pub label: Cow<'a, str>,
    pub description: Option<Cow<'a, str>>,
    pub href: Option<Cow<'a, str>>,
    pub disabled: bool,
}

impl<'a> DropdownMenuItem<'a> {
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
    pub fn description(mut self, value: impl Into<Cow<'a, str>>) -> Self {
        self.description = Some(value.into());
        self
    }

    #[must_use]
    pub fn href(mut self, value: impl Into<Cow<'a, str>>) -> Self {
        self.href = Some(value.into());
        self
    }

    #[must_use]
    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }

    fn into_native(self) -> NavHeadingMenuItem<'a> {
        NavHeadingMenuItem {
            key: self.key,
            label: self.label,
            description: self.description,
            href: self.href,
            disabled: self.disabled,
        }
    }
}

pub type DropdownMenuResponse = NavHeadingMenuResponse;

pub struct DropdownMenu<'a> {
    id: Cow<'a, str>,
    label: Cow<'a, str>,
    items: Vec<DropdownMenuItem<'a>>,
    width: Option<f32>,
    theme: Option<ThemeMode>,
    enabled: bool,
}

impl<'a> DropdownMenu<'a> {
    #[must_use]
    pub fn new(id: impl Into<Cow<'a, str>>, label: impl Into<Cow<'a, str>>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            items: Vec::new(),
            width: None,
            theme: None,
            enabled: true,
        }
    }

    #[must_use]
    pub fn item(mut self, item: DropdownMenuItem<'a>) -> Self {
        self.items.push(item);
        self
    }

    #[must_use]
    pub fn items(mut self, items: impl IntoIterator<Item = DropdownMenuItem<'a>>) -> Self {
        self.items.extend(items);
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
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = value;
        self
    }

    pub fn show(self, ui: &mut Ui, open: &mut bool) -> DropdownMenuResponse {
        let mut native = NavHeadingMenu::new(self.id, self.label)
            .size(NavHeadingMenuSize::Medium)
            .disabled(!self.enabled)
            .items(self.items.into_iter().map(DropdownMenuItem::into_native));
        if let Some(width) = self.width {
            native = native.min_width(width).connected_width(width);
        }
        if let Some(theme) = self.theme {
            native = native.theme(theme);
        }
        native.show(ui, open)
    }
}
