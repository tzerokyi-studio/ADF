
use std::borrow::Cow;

use super::{feedback_theme::ThemeMode, more_menu::MoreMenuItem};
use egui::{
    Color32, Key, Modifiers, Popup, PopupCloseBehavior, Rect, Response, ScrollArea, Ui, Vec2,
};

pub type ContextMenuItem<'a> = MoreMenuItem<'a>;

#[derive(Clone, Debug, Default)]
pub struct ContextMenuState {
    pub open: bool,
    anchor_offset: Option<Vec2>,
}

#[derive(Debug)]
pub struct ContextMenuResponse {
    pub popup_rect: Option<Rect>,
    pub open: bool,
    pub changed: bool,
    pub selected: Option<String>,
}

pub struct ContextMenu<'a> {
    id: Cow<'a, str>,
    label: Cow<'a, str>,
    items: Vec<ContextMenuItem<'a>>,
    width: f32,
    disabled: bool,
    theme: Option<ThemeMode>,
}

fn anchored_position(rect: Rect, offset: Option<Vec2>) -> egui::Pos2 {
    offset.map_or(rect.left_bottom(), |delta| rect.min + delta)
}

impl<'a> ContextMenu<'a> {
    #[must_use]
    pub fn new(id: impl Into<Cow<'a, str>>) -> Self {
        Self {
            id: id.into(),
            label: Cow::Borrowed("Context menu"),
            items: Vec::new(),
            width: 160.0,
            disabled: false,
            theme: None,
        }
    }

    #[must_use]
    pub fn label(mut self, value: impl Into<Cow<'a, str>>) -> Self {
        self.label = value.into();
        self
    }

    #[must_use]
    pub fn item(mut self, value: ContextMenuItem<'a>) -> Self {
        self.items.push(value);
        self
    }

    #[must_use]
    pub fn items(mut self, values: impl IntoIterator<Item = ContextMenuItem<'a>>) -> Self {
        self.items.extend(values);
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
    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }

    #[must_use]
    pub fn theme(mut self, value: ThemeMode) -> Self {
        self.theme = Some(value);
        self
    }

    pub fn show(
        self,
        ui: &mut Ui,
        trigger: &Response,
        state: &mut ContextMenuState,
    ) -> ContextMenuResponse {
        let old = state.open;
        let enabled = ui.is_enabled() && trigger.enabled() && !self.disabled;
        if !enabled {
            state.open = false;
        } else {
            let right_click = trigger.secondary_clicked() || trigger.container_secondary_clicked();
            let keyboard = trigger.has_focus()
                && ui.input_mut(|input| input.consume_key(Modifiers::SHIFT, Key::F10));
            if right_click || keyboard {
                let position = if right_click {
                    ui.input(|input| input.pointer.interact_pos())
                        .unwrap_or(trigger.rect.left_bottom())
                } else {
                    trigger.rect.left_bottom()
                };
                state.anchor_offset = Some(position - trigger.rect.min);
                state.open = true;
            } else if trigger.clicked() || trigger.container_clicked() {
                state.open = false;
            }
        }
        let anchor = anchored_position(trigger.rect, state.anchor_offset);
        let escape = ui.input(|input| input.key_pressed(Key::Escape));
        let theme = self.theme.unwrap_or_else(|| ThemeMode::from_ui(ui));
        let mut selected = None;
        let frame = egui::Frame::popup(ui.style()).fill(if theme == ThemeMode::Dark {
            Color32::from_rgb(29, 30, 32)
        } else {
            Color32::WHITE
        });
        let output = Popup::menu(trigger)
            .id(ui.make_persistent_id(("context-menu", self.id.as_ref())))
            .at_position(anchor)
            .open_bool(&mut state.open)
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .accessible_name(self.label.as_ref())
            .frame(frame)
            .show(|popup| {
                *popup.visuals_mut() = if theme == ThemeMode::Dark {
                    egui::Visuals::dark()
                } else {
                    egui::Visuals::light()
                };
                popup.set_min_width(self.width.min(popup.ctx().content_rect().width()).max(1.0));
                ScrollArea::vertical().max_height(300.0).show(popup, |ui| {
                    super::more_menu::show_items(ui, &self.items, &mut selected);
                });
            });
        if selected.is_some() {
            state.open = false;
        }
        if old && !state.open && (selected.is_some() || escape) {
            trigger.request_focus();
        }
        ContextMenuResponse {
            popup_rect: output.map(|result| result.response.rect),
            open: state.open,
            changed: state.open != old,
            selected,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn popup_anchor_tracks_owning_row_without_screen_space_animation() {
        let row = Rect::from_min_size(egui::pos2(14.0, 98.0), egui::vec2(160.0, 34.0));
        let clicked = Some(egui::vec2(41.0, 12.0));
        assert_eq!(anchored_position(row, clicked), egui::pos2(55.0, 110.0));
        assert_eq!(anchored_position(row, None), row.left_bottom());
        let moved = row.translate(egui::vec2(0.0, -70.0));
        assert_eq!(anchored_position(moved, clicked), egui::pos2(55.0, 40.0));
        assert_eq!(anchored_position(moved, None), moved.left_bottom());
    }
}
