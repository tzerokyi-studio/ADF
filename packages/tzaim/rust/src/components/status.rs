use super::{composition, flat};
use crate::{
    Theme,
    tokens::{space, text},
};
use egui::{Color32, Frame, Margin, Response, RichText, Sense, Ui, vec2};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    #[default]
    Neutral,
    Info,
    Success,
    Warning,
    Error,
}
impl Tone {
    pub fn ink(self, theme: Theme, dark: bool) -> Color32 {
        match self {
            Self::Neutral => theme.muted,
            Self::Info => theme.focus,
            Self::Warning => theme.warning,
            Self::Success => {
                if dark {
                    Color32::from_rgb(155, 211, 181)
                } else {
                    Color32::from_rgb(28, 105, 69)
                }
            }
            Self::Error => {
                if dark {
                    Color32::from_rgb(249, 171, 166)
                } else {
                    Color32::from_rgb(169, 45, 48)
                }
            }
        }
    }
}
pub fn status_dot(ui: &mut Ui, tone: Tone, label: &str) -> Response {
    let theme = Theme::from_ui(ui);
    let ink = tone.ink(theme, ui.visuals().dark_mode);
    let (rect, response) = ui.allocate_exact_size(vec2(space::SM, space::SM), Sense::hover());
    ui.painter()
        .circle_filled(rect.center(), rect.width() * 0.5, ink);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, ui.is_enabled(), label));
    response
}
pub fn badge(ui: &mut Ui, tone: Tone, label: &str) -> Response {
    let theme = Theme::from_ui(ui);
    let ink = tone.ink(theme, ui.visuals().dark_mode);
    Frame::new()
        .fill(theme.rail)
        .corner_radius(space::SM)
        .inner_margin(Margin::symmetric(space::SM as i8, space::XS as i8))
        .show(ui, |ui| {
            ui.label(RichText::new(label).size(text::CAPTION).color(ink))
        })
        .inner
}
pub fn field_status(ui: &mut Ui, tone: Tone, message: &str) -> Response {
    let ink = tone.ink(Theme::from_ui(ui), ui.visuals().dark_mode);
    ui.label(RichText::new(message).size(text::CAPTION).color(ink))
}
#[derive(Clone, Copy, Debug, Default)]
pub struct BannerState {
    pub dismissed: bool,
    pub expanded: bool,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BannerIntent {
    pub action: bool,
    pub dismissed: bool,
    pub expanded: bool,
}
pub struct Banner<'a> {
    pub title: &'a str,
    pub message: &'a str,
    pub tone: Tone,
    pub action: Option<&'a str>,
    pub dismiss: Option<&'a str>,
    pub disclosure: Option<(&'a str, &'a str)>,
}
impl Banner<'_> {
    pub fn show(
        self,
        ui: &mut Ui,
        state: &mut BannerState,
        details: impl FnOnce(&mut Ui),
    ) -> BannerIntent {
        if state.dismissed {
            return BannerIntent::default();
        }
        let theme = Theme::from_ui(ui);
        let mut intent = BannerIntent::default();
        Frame::new()
            .fill(theme.rail)
            .corner_radius(space::MD)
            .inner_margin(Margin::same(space::MD as i8))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    status_dot(ui, self.tone, self.title);
                    ui.label(RichText::new(self.title).strong().color(theme.ink));
                });
                ui.label(RichText::new(self.message).color(theme.muted));
                ui.horizontal_wrapped(|ui| {
                    if let Some(label) = self.action {
                        intent.action = flat::action(ui, label, theme).clicked();
                    }
                    if let Some((open, close)) = self.disclosure
                        && flat::action(ui, if state.expanded { close } else { open }, theme)
                            .clicked()
                    {
                        state.expanded = !state.expanded;
                    }
                    if let Some(label) = self.dismiss
                        && flat::action(ui, label, theme).clicked()
                    {
                        state.dismissed = true;
                        intent.dismissed = true;
                    }
                });
                if state.expanded && !state.dismissed {
                    details(ui);
                }
            });
        intent.expanded = state.expanded;
        intent
    }
}
pub fn empty_state(ui: &mut Ui, title: &str, description: &str, action: Option<&str>) -> bool {
    let theme = Theme::from_ui(ui);
    composition::vstack(ui, |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(space::LG);
            ui.label(RichText::new(title).size(text::SUBHEADING).strong());
            ui.label(
                RichText::new(description)
                    .size(text::CAPTION)
                    .color(theme.muted),
            );
            let clicked = action.is_some_and(|label| flat::action(ui, label, theme).clicked());
            ui.add_space(space::LG);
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
    fn dismissed_banner_does_not_draw_details() {
        let ctx = egui::Context::default();
        let mut called = 0;
        let mut state = BannerState {
            dismissed: true,
            expanded: true,
        };
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let result = Banner {
                title: "Notice",
                message: "Test",
                tone: Tone::Info,
                action: None,
                dismiss: None,
                disclosure: None,
            }
            .show(ui, &mut state, |_| called += 1);
            assert_eq!(result, BannerIntent::default());
        });
        output.textures_delta.clear();
        assert_eq!(called, 0);
    }
}
