use egui::{Color32, Ui};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ThemeMode {
    Dark,
    Light,
}

#[derive(Clone, Copy, Debug)]
pub struct FeedbackColors {
    pub primary: Color32,
    pub secondary: Color32,
    pub disabled: Color32,
    pub accent: Color32,
    pub emphasized_border: Color32,
}

impl ThemeMode {
    pub fn from_ui(ui: &Ui) -> Self {
        if ui.visuals().dark_mode {
            Self::Dark
        } else {
            Self::Light
        }
    }

    pub fn colors(self) -> FeedbackColors {
        let theme = match self {
            Self::Dark => crate::Theme::dark(),
            Self::Light => crate::Theme::light(),
        };
        FeedbackColors {
            primary: theme.ink,
            secondary: theme.muted,
            disabled: theme.disabled,
            accent: theme.focus,
            emphasized_border: theme.rail_rim,
        }
    }
}
