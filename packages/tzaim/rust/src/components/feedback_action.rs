use super::feedback_theme::ThemeMode;
use egui::{Color32, Response, RichText, Ui};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ButtonVariant {
    #[default]
    Secondary,
    Ghost,
    Destructive,
    Primary,
}

pub struct Button<'a> {
    label: &'a str,
    variant: ButtonVariant,
    width: Option<f32>,
    loading: bool,
    disabled: bool,
    theme: Option<ThemeMode>,
}

impl<'a> Button<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            variant: ButtonVariant::Secondary,
            width: None,
            loading: false,
            disabled: false,
            theme: None,
        }
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn width(mut self, value: f32) -> Self {
        if value.is_finite() && value > 0.0 {
            self.width = Some(value);
        }
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn theme(mut self, theme: ThemeMode) -> Self {
        self.theme = Some(theme);
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let colors = self
            .theme
            .unwrap_or_else(|| ThemeMode::from_ui(ui))
            .colors();
        let (fill, text, border) = match self.variant {
            ButtonVariant::Secondary => (
                Color32::from_rgb(70, 74, 80),
                Color32::from_rgb(248, 248, 248),
                colors.emphasized_border,
            ),
            ButtonVariant::Ghost => (Color32::TRANSPARENT, colors.primary, Color32::TRANSPARENT),
            ButtonVariant::Destructive => (
                Color32::from_rgb(167, 46, 62),
                Color32::WHITE,
                Color32::TRANSPARENT,
            ),
            ButtonVariant::Primary => (colors.accent, Color32::BLACK, Color32::TRANSPARENT),
        };
        let widget = egui::Button::new(RichText::new(self.label).color(text))
            .fill(fill)
            .stroke(egui::Stroke::new(1.0, border))
            .corner_radius(egui::CornerRadius::same(8));
        if let Some(width) = self.width {
            ui.add_enabled_ui(!(self.loading || self.disabled), |ui| {
                ui.add_sized([width, 32.0], widget)
            })
            .inner
        } else {
            ui.add_enabled(!(self.loading || self.disabled), widget)
        }
    }
}
