use super::feedback_theme::ThemeMode;
use crate::tokens::spacing;
use egui::{Color32, Frame, InnerResponse, Shadow, Stroke, Ui};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CardVariant {
    #[default]
    Default,
    Transparent,
    Muted,
    Blue,
    Cyan,
    Gray,
    Green,
    Orange,
    Pink,
    Purple,
    Red,
    Teal,
    Yellow,
}

impl CardVariant {
    pub const ALL: [Self; 13] = [
        Self::Default,
        Self::Transparent,
        Self::Muted,
        Self::Blue,
        Self::Cyan,
        Self::Gray,
        Self::Green,
        Self::Orange,
        Self::Pink,
        Self::Purple,
        Self::Red,
        Self::Teal,
        Self::Yellow,
    ];

    #[must_use]
    pub fn fill(self, theme: ThemeMode) -> Color32 {
        let tint = |r, g, b, a| Color32::from_rgba_unmultiplied(r, g, b, a);
        match self {
            Self::Default => {
                if theme == ThemeMode::Dark {
                    Color32::from_rgb(32, 35, 40)
                } else {
                    Color32::WHITE
                }
            }
            Self::Transparent => Color32::TRANSPARENT,
            Self::Muted => {
                if theme == ThemeMode::Dark {
                    tint(17, 17, 18, 127)
                } else {
                    tint(5, 54, 89, 12)
                }
            }
            Self::Blue => tint(1, 113, 227, 51),
            Self::Cyan => tint(3, 167, 215, 51),
            Self::Gray => {
                if theme == ThemeMode::Dark {
                    tint(102, 106, 114, 76)
                } else {
                    tint(10, 19, 23, 51)
                }
            }
            Self::Green => tint(36, 187, 94, 51),
            Self::Orange => tint(242, 121, 2, 51),
            Self::Pink => tint(230, 56, 179, 51),
            Self::Purple => tint(121, 82, 255, 51),
            Self::Red => tint(227, 25, 59, 51),
            Self::Teal => tint(13, 183, 175, 51),
            Self::Yellow => tint(226, 164, 0, 51),
        }
    }

    #[must_use]
    pub const fn bordered(self) -> bool {
        matches!(self, Self::Default)
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CardElevation {
    #[default]
    None,
    Low,
    Medium,
    High,
}

impl CardElevation {
    #[must_use]
    pub fn shadow(self, theme: ThemeMode) -> Shadow {
        let (offset, blur, alpha) = match (self, theme) {
            (Self::None, _) => return Shadow::NONE,
            (Self::Low, ThemeMode::Light) => ([0, 2], 8, 26),
            (Self::Low, ThemeMode::Dark) => ([0, 2], 8, 51),
            (Self::Medium, ThemeMode::Light) => ([0, 2], 12, 26),
            (Self::Medium, ThemeMode::Dark) => ([0, 2], 12, 51),
            (Self::High, ThemeMode::Light) => ([0, 8], 24, 26),
            (Self::High, ThemeMode::Dark) => ([0, 8], 24, 77),
        };
        Shadow {
            offset,
            blur,
            spread: 0,
            color: Color32::from_black_alpha(alpha),
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Card {
    variant: CardVariant,
    elevation: CardElevation,
    theme: Option<ThemeMode>,
    padding: f32,
    width: Option<f32>,
    height: Option<f32>,
    max_width: Option<f32>,
    min_height: Option<f32>,
}

impl Card {
    #[must_use]
    pub fn new() -> Self {
        Self {
            padding: 16.0,
            ..Self::default()
        }
    }

    #[must_use]
    pub fn variant(mut self, value: CardVariant) -> Self {
        self.variant = value;
        self
    }

    #[must_use]
    pub fn elevation(mut self, value: CardElevation) -> Self {
        self.elevation = value;
        self
    }

    #[must_use]
    pub fn theme(mut self, value: ThemeMode) -> Self {
        self.theme = Some(value);
        self
    }

    #[must_use]
    pub fn padding_step(mut self, step: f32) -> Self {
        if let Some(value) = spacing::points_for_step(step) {
            self.padding = value;
        }
        self
    }

    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = valid_size(width);
        self
    }

    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = valid_size(height);
        self
    }

    #[must_use]
    pub fn max_width(mut self, width: f32) -> Self {
        self.max_width = valid_size(width);
        self
    }

    #[must_use]
    pub fn min_height(mut self, height: f32) -> Self {
        self.min_height = valid_size(height);
        self
    }

    #[must_use]
    pub fn content_inset(self) -> f32 {
        self.padding
            .max(if self.variant.bordered() { 1.0 } else { 0.0 })
    }

    pub fn show<R>(self, ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        let theme = self.theme.unwrap_or_else(|| ThemeMode::from_ui(ui));
        let border = if self.variant.bordered() { 1.0 } else { 0.0 };
        let stroke = if border > 0.0 {
            let ink = if theme == ThemeMode::Dark {
                Color32::from_rgba_unmultiplied(242, 244, 246, 25)
            } else {
                Color32::from_rgba_unmultiplied(5, 54, 89, 25)
            };
            Stroke::new(border, ink)
        } else {
            Stroke::NONE
        };
        let inset = self.content_inset();
        let max_outer_width = self.max_width.unwrap_or(f32::MAX);
        let available = ui.available_width().max(0.0).min(max_outer_width);
        let requested_width = self.width.map(|width| width.min(available));
        let min_content_height = self
            .min_height
            .map(|height| (height - 2.0 * inset).max(0.0));
        let height = self.height;
        Frame::NONE
            .fill(self.variant.fill(theme))
            .stroke(stroke)
            .corner_radius(12)
            .inner_margin((inset - border).max(0.0))
            .shadow(self.elevation.shadow(theme))
            .show(ui, |ui| {
                let max_content_width = (available - 2.0 * inset).max(0.0);
                ui.set_max_width(max_content_width);
                if let Some(width) = requested_width {
                    ui.set_width((width - 2.0 * inset).max(0.0));
                }
                if let Some(height) = min_content_height {
                    ui.set_min_height(height);
                }
                if let Some(fixed_height) = height {
                    let fixed_content_height = (fixed_height - 2.0 * inset).max(0.0);
                    ui.set_min_height(fixed_content_height);
                    egui::ScrollArea::vertical()
                        .max_height(fixed_content_height)
                        .show(ui, |ui| ui.vertical(add).inner)
                        .inner
                } else {
                    ui.vertical(add).inner
                }
            })
    }
}

fn valid_size(value: f32) -> Option<f32> {
    (value.is_finite() && value >= 0.0).then_some(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_inset_and_spacing_steps() {
        assert_eq!(Card::new().content_inset(), 16.0);
        assert_eq!(Card::new().padding_step(2.0).content_inset(), 8.0);
        assert_eq!(Card::new().padding_step(0.0).content_inset(), 1.0);
        assert_eq!(
            Card::new()
                .variant(CardVariant::Transparent)
                .padding_step(0.0)
                .content_inset(),
            0.0
        );
        assert_eq!(Card::new().padding_step(7.0).content_inset(), 16.0);
    }

    #[test]
    fn source_variants_and_theme_values() {
        assert_eq!(CardVariant::ALL.len(), 13);
        assert!(CardVariant::Default.bordered());
        assert!(!CardVariant::Muted.bordered());
        assert_eq!(CardVariant::Default.fill(ThemeMode::Light), Color32::WHITE);
        assert_eq!(
            CardVariant::Blue.fill(ThemeMode::Dark),
            Color32::from_rgba_unmultiplied(1, 113, 227, 51)
        );
        assert_eq!(CardElevation::None.shadow(ThemeMode::Dark), Shadow::NONE);
        assert!(CardElevation::High.shadow(ThemeMode::Dark).blur > 0);
    }

    #[test]
    fn invalid_dimensions_are_rejected() {
        assert_eq!(Card::new().width(f32::NAN).width, None);
        assert_eq!(Card::new().height(-1.0).height, None);
        assert_eq!(Card::new().max_width(f32::INFINITY).max_width, None);
    }
}
