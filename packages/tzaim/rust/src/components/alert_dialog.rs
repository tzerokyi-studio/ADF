
use std::borrow::Cow;

use super::feedback_action::{Button, ButtonVariant};
use super::feedback_theme::ThemeMode;
use egui::{
    Color32, CornerRadius, Frame, Id, Key, Margin, Modal, Modifiers, Response, RichText, Role, Ui,
    UiBuilder,
};

#[derive(Clone, Copy, Debug, Default)]
struct AlertState {
    was_open: bool,
    return_focus: Option<Id>,
}

#[derive(Debug)]
pub struct AlertDialogResponse {
    pub visible: bool,
    pub requested_open: Option<bool>,
    pub action_requested: bool,
    pub cancel_requested: bool,
    pub escaped: bool,
    pub inline: bool,
    pub panel: Option<Response>,
    pub cancel: Option<Response>,
    pub action: Option<Response>,
    pub backdrop: Option<Response>,
}

impl AlertDialogResponse {
    fn hidden(inline: bool) -> Self {
        Self {
            visible: false,
            requested_open: None,
            action_requested: false,
            cancel_requested: false,
            escaped: false,
            inline,
            panel: None,
            cancel: None,
            action: None,
            backdrop: None,
        }
    }
}

struct Controls {
    panel: Response,
    cancel: Response,
    action: Response,
}

pub struct AlertDialog<'a> {
    id: Cow<'a, str>,
    title: Cow<'a, str>,
    description: Cow<'a, str>,
    action_label: Cow<'a, str>,
    cancel_label: Cow<'a, str>,
    action_variant: ButtonVariant,
    action_loading: bool,
    width: f32,
    inline: bool,
    theme: Option<ThemeMode>,
}

impl<'a> AlertDialog<'a> {
    #[must_use]
    pub fn new(
        id: impl Into<Cow<'a, str>>,
        title: impl Into<Cow<'a, str>>,
        description: impl Into<Cow<'a, str>>,
        action_label: impl Into<Cow<'a, str>>,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: description.into(),
            action_label: action_label.into(),
            cancel_label: Cow::Borrowed("Cancel"),
            action_variant: ButtonVariant::Destructive,
            action_loading: false,
            width: 400.0,
            inline: false,
            theme: None,
        }
    }

    #[must_use]
    pub fn cancel_label(mut self, value: impl Into<Cow<'a, str>>) -> Self {
        self.cancel_label = value.into();
        self
    }

    #[must_use]
    pub fn action_variant(mut self, value: ButtonVariant) -> Self {
        self.action_variant = value;
        self
    }

    #[must_use]
    pub fn action_loading(mut self, value: bool) -> Self {
        self.action_loading = value;
        self
    }

    #[must_use]
    pub fn width(mut self, value: f32) -> Self {
        if value.is_finite() && value > 0.0 {
            self.width = value;
        }
        self
    }

    #[must_use]
    pub fn inline(mut self, value: bool) -> Self {
        self.inline = value;
        self
    }

    #[must_use]
    pub fn theme(mut self, value: ThemeMode) -> Self {
        self.theme = Some(value);
        self
    }

    fn frame(&self, ui: &Ui, theme: ThemeMode) -> Frame {
        Frame::popup(ui.style())
            .fill(if theme == ThemeMode::Dark {
                Color32::from_rgb(39, 42, 47)
            } else {
                Color32::WHITE
            })
            .corner_radius(CornerRadius::same(12))
            .inner_margin(Margin::same(18))
    }

    fn contents(&self, ui: &mut Ui, theme: ThemeMode, inner_width: f32, narrow: bool) -> Controls {
        *ui.visuals_mut() = if theme == ThemeMode::Dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        ui.visuals_mut().widgets.noninteractive.fg_stroke.color = theme.colors().primary;
        let result = ui.scope_builder(
            UiBuilder::new()
                .id_salt("alert-content")
                .accessibility_role(if self.inline {
                    Role::Group
                } else {
                    Role::AlertDialog
                })
                .accessibility_label(self.title.to_string()),
            |ui| {
                ui.set_width(inner_width);
                ui.set_max_width(inner_width);
                ui.label(
                    RichText::new(self.title.as_ref())
                        .size(20.0)
                        .strong()
                        .color(theme.colors().primary),
                );
                ui.add_space(8.0);
                ui.label(
                    RichText::new(self.description.as_ref())
                        .size(14.0)
                        .color(theme.colors().secondary),
                );
                ui.add_space(24.0);
                let cancel = || {
                    Button::new(self.cancel_label.as_ref())
                        .variant(ButtonVariant::Ghost)
                        .theme(theme)
                };
                let action = || {
                    Button::new(self.action_label.as_ref())
                        .variant(self.action_variant)
                        .loading(self.action_loading)
                        .theme(theme)
                };
                if narrow {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 8.0;
                        let action = action().width(inner_width).show(ui);
                        let cancel = cancel().width(inner_width).show(ui);
                        (cancel, action)
                    })
                    .inner
                } else {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        let cancel = cancel().show(ui);
                        let action = action().show(ui);
                        (cancel, action)
                    })
                    .inner
                }
            },
        );
        let (cancel, action) = result.inner;
        Controls {
            panel: result.response,
            cancel,
            action,
        }
    }

    pub fn show(self, ui: &mut Ui, is_open: bool) -> AlertDialogResponse {
        let ctx = ui.ctx().clone();
        let id = ui.make_persistent_id(("alert-dialog", self.id.as_ref()));
        let mut state = ctx
            .memory(|m| m.data.get_temp::<AlertState>(id))
            .unwrap_or_default();
        if !is_open {
            if state.was_open
                && !self.inline
                && let Some(target) = state.return_focus
            {
                ctx.memory_mut(|m| m.request_focus(target));
            }
            state.was_open = false;
            state.return_focus = None;
            ctx.memory_mut(|m| m.data.insert_temp(id, state));
            return AlertDialogResponse::hidden(self.inline);
        }
        let newly_opened = !state.was_open;
        if newly_opened && !self.inline {
            state.return_focus = ctx.memory(|m| m.focused());
        }
        state.was_open = true;
        let theme = self.theme.unwrap_or_else(|| ThemeMode::from_ui(ui));
        let viewport = ctx.content_rect();
        let available = if self.inline {
            ui.available_width()
        } else {
            viewport.width()
        };
        let width = self.width.min((available - 32.0).max(1.0));
        let content_width = (width - 36.0).max(1.0);
        let narrow = viewport.width() <= 640.0;

        let (controls, backdrop, escaped) = if self.inline {
            let r = ui.push_id(self.id.as_ref(), |ui| {
                self.frame(ui, theme)
                    .show(ui, |ui| self.contents(ui, theme, content_width, narrow))
                    .inner
            });
            (r.inner, None, false)
        } else {
            let modal = Modal::new(id.with("modal"))
                .frame(self.frame(ui, theme))
                .show(&ctx, |ui| self.contents(ui, theme, content_width, narrow));
            let escaped = modal.is_top_modal
                && !modal.any_popup_open
                && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
            (modal.inner, Some(modal.backdrop_response), escaped)
        };
        if newly_opened && !self.inline {
            ctx.memory_mut(|m| m.request_focus(controls.cancel.id));
            ctx.request_repaint();
        }
        ctx.memory_mut(|m| m.data.insert_temp(id, state));

        let cancel_requested = controls.cancel.clicked() || escaped;
        let action_requested = !cancel_requested && controls.action.clicked();
        AlertDialogResponse {
            visible: true,
            requested_open: cancel_requested.then_some(false),
            action_requested,
            cancel_requested,
            escaped,
            inline: self.inline,
            panel: Some(controls.panel),
            cancel: Some(controls.cancel),
            action: Some(controls.action),
            backdrop,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_destructive_and_cancel_is_least_destructive() {
        let d = AlertDialog::new("id", "Delete?", "Cannot undo", "Delete");
        assert_eq!(d.action_variant, ButtonVariant::Destructive);
        assert_eq!(d.cancel_label, "Cancel");
        assert_eq!(d.width, 400.0);
        assert!(!d.inline);
        assert_eq!(d.width(f32::NAN).width, 400.0);
    }

    #[test]
    fn hidden_surface_has_no_action_or_backdrop() {
        let output = AlertDialogResponse::hidden(false);
        assert!(!output.visible);
        assert!(output.cancel.is_none());
        assert!(output.action.is_none());
        assert!(output.backdrop.is_none());
    }
}
