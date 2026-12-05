use super::flat;
use crate::{
    Theme,
    tokens::{geometry, space, text},
};
use egui::{
    Frame, Id, Key, Margin, Modal, Modifiers, Popup, PopupCloseBehavior, Rect, Response, RichText,
    Ui,
};
use std::collections::BTreeSet;

pub fn popover<R>(
    ui: &mut Ui,
    id: &str,
    trigger: &Response,
    open: &mut bool,
    label: &str,
    width: f32,
    body: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    let theme = Theme::from_ui(ui);
    if !trigger.enabled() {
        *open = false;
    }
    let previous = *open;
    let escape = ui.input(|i| i.key_pressed(Key::Escape));
    let frame = Frame::popup(ui.style())
        .fill(theme.modal_surface)
        .stroke(egui::Stroke::NONE)
        .corner_radius(geometry::MODAL_RADIUS)
        .inner_margin(Margin::same(space::SM as i8));
    let result = Popup::menu(trigger)
        .id(ui.make_persistent_id(id))
        .gap(0.0)
        .frame(frame)
        .open_bool(open)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .accessible_name(label)
        .show(|ui| {
            let width = width
                .min(ui.ctx().content_rect().width() - space::LG)
                .max(1.0);
            ui.set_min_width(width);
            ui.set_max_width(width);
            body(ui)
        });
    if previous && !*open && escape {
        trigger.request_focus();
    }
    result.map(|x| x.inner)
}
pub fn complex_selector<R>(
    ui: &mut Ui,
    id: &str,
    label: &str,
    open: &mut bool,
    width: f32,
    body: impl FnOnce(&mut Ui) -> Option<R>,
) -> Option<R> {
    let t = Theme::from_ui(ui);
    let trigger = flat::action(ui, label, t);
    if trigger.clicked() {
        *open = !*open;
    }
    let chosen = popover(ui, id, &trigger, open, label, width, body).flatten();
    if chosen.is_some() {
        *open = false;
        trigger.request_focus();
    }
    chosen
}
pub fn dialog<R>(
    ui: &mut Ui,
    id: &str,
    title: &str,
    open: &mut bool,
    close: &str,
    body: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    if !*open {
        return None;
    }
    let t = Theme::from_ui(ui);
    let ctx = ui.ctx().clone();
    let frame = Frame::popup(ui.style())
        .fill(t.modal_surface)
        .corner_radius(geometry::MODAL_RADIUS)
        .inner_margin(Margin::same(space::LG as i8))
        .stroke(egui::Stroke::NONE);
    let modal = Modal::new(Id::unique(id)).frame(frame).show(&ctx, |ui| {
        ui.set_max_width((ctx.content_rect().width() - space::XXL).clamp(1.0, 480.0));
        ui.label(RichText::new(title).size(text::HEADING).strong());
        let value = body(ui);
        let clicked = flat::action(ui, close, t).clicked();
        (value, clicked)
    });
    let escaped = modal.is_top_modal
        && !modal.any_popup_open
        && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
    if escaped || modal.inner.1 || modal.backdrop_response.clicked() {
        *open = false;
    }
    Some(modal.inner.0)
}
pub fn collapsible<R>(
    ui: &mut Ui,
    label: &str,
    open: &mut bool,
    body: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    let theme = Theme::from_ui(ui);
    let response = flat::selection_row(ui, *open, label, theme);
    if response.clicked() {
        *open = !*open;
    }
    if *open { Some(body(ui)) } else { None }
}
pub fn collapsible_group(
    ui: &mut Ui,
    items: &[(&str, &str)],
    expanded: &mut BTreeSet<String>,
    single: bool,
    mut body: impl FnMut(&mut Ui, &str),
) {
    let theme = Theme::from_ui(ui);
    for &(id, label) in items {
        ui.push_id(id, |ui| {
            let mut open = expanded.contains(id);
            if flat::selection_row(ui, open, label, theme).clicked() {
                open = !open;
                if open {
                    if single {
                        expanded.clear();
                    }
                    expanded.insert(id.to_owned());
                } else {
                    expanded.remove(id);
                }
                ui.ctx().request_repaint();
            }
            if open {
                body(ui, id);
            }
        });
    }
}
pub fn tooltip(trigger: Response, text: &str) -> Response {
    trigger.on_hover_text(text)
}
#[derive(Clone, Copy, Debug, Default)]
pub struct HoverState {
    pub open: bool,
    pub popup: Option<Rect>,
    pub last_active: Option<f64>,
}
pub fn hover_card<R>(
    ui: &mut Ui,
    id: &str,
    trigger: &Response,
    state: &mut HoverState,
    label: &str,
    width: f32,
    body: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    let now = ui.input(|i| i.time);
    let over_popup = state
        .popup
        .is_some_and(|r| ui.input(|i| i.pointer.hover_pos().is_some_and(|p| r.contains(p))));
    let active = trigger.hovered() || trigger.has_focus() || over_popup;
    if active {
        state.last_active = Some(now);
        state.open = true;
    } else if state.last_active.is_some_and(|last| now - last < 0.2) {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(200));
    } else {
        state.open = false;
    }
    if ui.input(|i| i.key_pressed(Key::Escape)) {
        state.open = false;
        state.last_active = None;
    }
    let theme = Theme::from_ui(ui);
    let frame = Frame::popup(ui.style())
        .fill(theme.modal_surface)
        .stroke(egui::Stroke::NONE)
        .corner_radius(geometry::MODAL_RADIUS)
        .inner_margin(Margin::same(space::SM as i8));
    let out = Popup::menu(trigger)
        .id(ui.make_persistent_id(id))
        .frame(frame)
        .gap(0.0)
        .open_bool(&mut state.open)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .accessible_name(label)
        .show(|ui| {
            ui.set_max_width(width.min(ui.ctx().content_rect().width()).max(1.0));
            body(ui)
        });
    state.popup = out.as_ref().map(|r| r.response.rect);
    out.map(|r| r.inner)
}
pub fn info_tip(
    ui: &mut Ui,
    id: &str,
    trigger: &Response,
    open: &mut bool,
    label: &str,
    message: &str,
) {
    if trigger.clicked() {
        *open = !*open;
    }
    popover(ui, id, trigger, open, label, 240.0, |ui| {
        ui.label(RichText::new(message).size(text::BODY));
    });
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hidden_disclosure_and_dialog_skip_children() {
        let ctx = egui::Context::default();
        let mut count = 0;
        let mut open = false;
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            collapsible(ui, "Closed", &mut open, |_| count += 1);
            dialog(ui, "hidden", "Hidden", &mut open, "Close", |_| count += 1);
        });
        output.textures_delta.clear();
        assert_eq!(count, 0);
    }
}
