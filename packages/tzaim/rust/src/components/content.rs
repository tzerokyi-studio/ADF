use super::{composition, flat};
use crate::{
    Theme,
    tokens::{space, text},
};
use egui::{Frame, InnerResponse, Margin, Response, RichText, Sense, Ui, vec2};
pub fn safe_external_url(raw: &str) -> Option<&str> {
    let url = raw.trim();
    if url.is_empty()
        || url
            .chars()
            .any(|c| c.is_control() || c.is_whitespace() || c == '\\')
    {
        return None;
    }
    let (scheme, remainder) = url.split_once("://")?;
    if !scheme.eq_ignore_ascii_case("https") && !scheme.eq_ignore_ascii_case("http") {
        return None;
    }
    let authority = remainder.split(['/', '?', '#']).next()?;
    if authority.is_empty() || authority.contains('@') || authority.starts_with(':') {
        return None;
    }
    Some(url)
}
pub fn link(ui: &mut Ui, label: &str, url: Option<&str>, enabled: bool) -> Option<String> {
    let t = Theme::from_ui(ui);
    let safe = url.and_then(safe_external_url);
    let response = ui
        .add_enabled_ui(enabled && safe.is_some(), |ui| {
            ui.add(
                egui::Label::new(RichText::new(label).color(t.focus).underline())
                    .sense(Sense::click()),
            )
        })
        .inner;
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Link, enabled && safe.is_some(), label)
    });
    if response.clicked() {
        safe.map(str::to_owned)
    } else {
        None
    }
}
pub fn citation(ui: &mut Ui, number: u32, title: &str, url: Option<&str>) -> Option<String> {
    let label = format!("[{number}] {title}");
    if url.and_then(safe_external_url).is_some() {
        link(ui, &label, url, true)
    } else {
        super::status::badge(ui, super::status::Tone::Neutral, &label);
        None
    }
}
pub fn blockquote(ui: &mut Ui, quote: &str, citation: Option<&str>) {
    let theme = Theme::from_ui(ui);
    Frame::new()
        .fill(theme.rail)
        .corner_radius(space::SM)
        .inner_margin(Margin::same(space::MD as i8))
        .show(ui, |ui| {
            ui.label(RichText::new(quote).italics().color(theme.muted));
            if let Some(cite) = citation {
                ui.label(RichText::new(cite).size(text::CAPTION).color(theme.ink));
            }
        });
}
pub fn code(ui: &mut Ui, value: &str) -> Response {
    let t = Theme::from_ui(ui);
    Frame::new()
        .fill(t.rail)
        .corner_radius(space::XS)
        .inner_margin(Margin::symmetric(space::XS as i8, 0))
        .show(ui, |ui| {
            ui.add(
                egui::Label::new(RichText::new(value).monospace().size(text::BODY))
                    .selectable(true),
            )
        })
        .inner
}
pub fn code_block(
    ui: &mut Ui,
    source: &str,
    language: Option<&str>,
    copy_label: &str,
    line_numbers: bool,
    max_height: f32,
) -> Option<String> {
    let theme = Theme::from_ui(ui);
    let mut copy = None;
    Frame::new()
        .fill(theme.rail)
        .corner_radius(space::SM)
        .inner_margin(Margin::same(space::MD as i8))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                if let Some(language) = language.filter(|s| !s.is_empty()) {
                    ui.label(
                        RichText::new(language)
                            .size(text::CAPTION)
                            .color(theme.muted),
                    );
                }
                if flat::action(ui, copy_label, theme).clicked() {
                    copy = Some(source.to_owned());
                }
            });
            egui::ScrollArea::both()
                .max_height(max_height.max(space::LG))
                .show(ui, |ui| {
                    ui.horizontal_top(|ui| {
                        if line_numbers {
                            let line_count = source.split('\n').count();
                            let numbers = (1..=line_count)
                                .map(|n| n.to_string())
                                .collect::<Vec<_>>()
                                .join("\n");
                            ui.add(
                                egui::Label::new(
                                    RichText::new(numbers)
                                        .monospace()
                                        .size(text::BODY)
                                        .color(theme.muted),
                                )
                                .selectable(false),
                            );
                        }
                        ui.add(
                            egui::Label::new(RichText::new(source).monospace().size(text::BODY))
                                .selectable(true),
                        );
                    });
                });
        });
    copy
}
pub fn kbd(ui: &mut Ui, keys: &[&str]) {
    let theme = Theme::from_ui(ui);
    composition::stack(ui, composition::Flow::Wrap, space::XS, |ui| {
        for key in keys {
            Frame::new()
                .fill(theme.rail)
                .corner_radius(space::XS)
                .inner_margin(Margin::symmetric(space::SM as i8, space::XS as i8))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(*key)
                            .monospace()
                            .size(text::CAPTION)
                            .color(theme.ink),
                    );
                });
        }
    });
}
pub fn item<R>(
    ui: &mut Ui,
    label: &str,
    description: Option<&str>,
    trailing: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
    let theme = Theme::from_ui(ui);
    ui.horizontal_wrapped(|ui| {
        ui.vertical(|ui| {
            ui.label(RichText::new(label).size(text::BODY).strong());
            if let Some(description) = description {
                ui.label(
                    RichText::new(description)
                        .size(text::CAPTION)
                        .color(theme.muted),
                );
            }
        });
        trailing(ui)
    })
}
pub fn clickable_card<R>(
    ui: &mut Ui,
    title: &str,
    action: &str,
    enabled: bool,
    body: impl FnOnce(&mut Ui) -> R,
) -> (R, bool) {
    let theme = Theme::from_ui(ui);
    let result = Frame::new()
        .fill(theme.rail)
        .corner_radius(space::MD)
        .inner_margin(Margin::same(space::MD as i8))
        .show(ui, |ui| {
            ui.label(RichText::new(title).size(text::SUBHEADING).strong());
            let value = body(ui);
            let clicked = ui
                .add_enabled_ui(enabled, |ui| flat::action(ui, action, theme))
                .inner
                .clicked();
            (value, clicked)
        });
    result.inner
}
pub fn selectable_card<R>(
    ui: &mut Ui,
    title: &str,
    select_label: &str,
    selected: &mut bool,
    enabled: bool,
    body: impl FnOnce(&mut Ui) -> R,
) -> R {
    let t = Theme::from_ui(ui);
    Frame::new()
        .fill(if *selected { t.selection } else { t.rail })
        .corner_radius(space::MD)
        .inner_margin(Margin::same(space::MD as i8))
        .show(ui, |ui| {
            ui.label(RichText::new(title).size(text::SUBHEADING).strong());
            let value = body(ui);
            ui.add_enabled_ui(enabled, |ui| flat::checkbox(ui, selected, select_label, t));
            value
        })
        .inner
}
pub fn nav_icon(ui: &mut Ui, paint: impl FnOnce(&egui::Painter, egui::Rect, egui::Color32)) {
    let theme = Theme::from_ui(ui);
    let (r, _) = ui.allocate_exact_size(
        vec2(super::flat::ACTION_HEIGHT, super::flat::ACTION_HEIGHT),
        Sense::hover(),
    );
    ui.painter()
        .circle_filled(r.center(), r.width() * 0.5, theme.selection);
    paint(ui.painter(), r.shrink(space::SM), theme.ink);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn safe_external_intents_only() {
        assert_eq!(
            safe_external_url("https://example.com"),
            Some("https://example.com")
        );
        for bad in [
            "javascript:alert(1)",
            "https://user@example.com",
            "https://",
            "https://a b",
        ] {
            assert!(safe_external_url(bad).is_none());
        }
    }
}
