
use super::{feedback_theme::ThemeMode, segmented::IconPainter, text_layout::ellipsize};
use egui::{
    CornerRadius, EventFilter, FontId, Key, Modifiers, Rect, Response, Role, Sense, Stroke,
    StrokeKind, Ui, UiBuilder, WidgetInfo, pos2, vec2,
};
use std::borrow::Cow;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TabListSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl TabListSize {
    pub const fn dimensions(self) -> (f32, f32) {
        match self {
            Self::Small => (28.0, 14.0),
            Self::Medium => (32.0, 16.0),
            Self::Large => (36.0, 18.0),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TabListPattern {
    #[default]
    Navigation,
    Tabs,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TabListLayout {
    #[default]
    Hug,
    Fill,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TabListOverflow {
    #[default]
    Auto,
    Scroll,
    Visible,
}

#[derive(Clone, Debug)]
pub struct Tab<'a> {
    value: Cow<'a, str>,
    label: Cow<'a, str>,
    icon: Option<IconPainter>,
    selected_icon: Option<IconPainter>,
    hide_label: bool,
    disabled: bool,
    href: Option<Cow<'a, str>>,
    panel_id: Option<Cow<'a, str>>,
    closable: bool,
}

impl<'a> Tab<'a> {
    #[must_use]
    pub fn new(value: impl Into<Cow<'a, str>>, label: impl Into<Cow<'a, str>>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            icon: None,
            selected_icon: None,
            hide_label: false,
            disabled: false,
            href: None,
            panel_id: None,
            closable: false,
        }
    }

    #[must_use]
    pub fn icon(mut self, icon: IconPainter) -> Self {
        self.icon = Some(icon);
        self
    }

    #[must_use]
    pub fn selected_icon(mut self, icon: IconPainter) -> Self {
        self.selected_icon = Some(icon);
        self
    }

    #[must_use]
    pub fn hide_label(mut self, hide: bool) -> Self {
        self.hide_label = hide;
        self
    }

    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    #[must_use]
    pub fn href(mut self, href: impl Into<Cow<'a, str>>) -> Self {
        self.href = Some(href.into());
        self
    }

    #[must_use]
    pub fn panel_id(mut self, id: impl Into<Cow<'a, str>>) -> Self {
        self.panel_id = Some(id.into());
        self
    }

    #[must_use]
    pub fn closable(mut self, yes: bool) -> Self {
        self.closable = yes;
        self
    }
}

#[derive(Debug)]
pub struct TabListResponse {
    pub group: Response,
    pub tabs: Vec<Response>,
    pub changed: bool,
    pub selected: String,
    pub activated_value: Option<String>,
    pub activated_href: Option<String>,
    pub selected_panel_id: Option<String>,
    pub active_indicator: Option<Rect>,
    pub close_requested: Option<String>,
}

pub struct TabList<'a> {
    id: Cow<'a, str>,
    label: Cow<'a, str>,
    tabs: Vec<Tab<'a>>,
    size: Option<TabListSize>,
    pattern: TabListPattern,
    layout: TabListLayout,
    overflow: TabListOverflow,
    has_divider: bool,
    draggable: bool,
    disabled: bool,
    width: Option<f32>,
    theme: Option<ThemeMode>,
}

impl<'a> TabList<'a> {
    #[must_use]
    pub fn new(id: impl Into<Cow<'a, str>>, label: impl Into<Cow<'a, str>>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            tabs: Vec::new(),
            size: None,
            pattern: TabListPattern::Navigation,
            layout: TabListLayout::Hug,
            overflow: TabListOverflow::Auto,
            has_divider: false,
            draggable: false,
            disabled: false,
            width: None,
            theme: None,
        }
    }

    #[must_use]
    pub fn tab(mut self, tab: Tab<'a>) -> Self {
        self.tabs.push(tab);
        self
    }

    #[must_use]
    pub fn tabs(mut self, values: impl IntoIterator<Item = Tab<'a>>) -> Self {
        self.tabs.extend(values);
        self
    }

    #[must_use]
    pub fn size(mut self, size: TabListSize) -> Self {
        self.size = Some(size);
        self
    }

    #[must_use]
    pub fn pattern(mut self, pattern: TabListPattern) -> Self {
        self.pattern = pattern;
        self
    }

    #[must_use]
    pub fn layout(mut self, layout: TabListLayout) -> Self {
        self.layout = layout;
        self
    }

    #[must_use]
    pub fn overflow(mut self, overflow: TabListOverflow) -> Self {
        self.overflow = overflow;
        self
    }

    #[must_use]
    pub fn divider(mut self, visible: bool) -> Self {
        self.has_divider = visible;
        self
    }

    #[must_use]
    pub fn draggable(mut self, enabled: bool) -> Self {
        self.draggable = enabled;
        self
    }

    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = (width.is_finite() && width >= 0.0).then_some(width);
        self
    }

    #[must_use]
    pub fn theme(mut self, theme: ThemeMode) -> Self {
        self.theme = Some(theme);
        self
    }

    pub fn show(self, ui: &mut Ui, selected: &mut String) -> TabListResponse {
        let theme = self.theme.unwrap_or_else(|| ThemeMode::from_ui(ui));
        let colors = theme.colors();
        let size = self.size.unwrap_or_default();
        let (height, _) = size.dimensions();
        let font = FontId::proportional(if size == TabListSize::Small {
            12.0
        } else {
            14.0
        });
        let icon_size = match size {
            TabListSize::Small => 14.0,
            TabListSize::Medium => 16.0,
            TabListSize::Large => 18.0,
        };
        let width = self
            .width
            .unwrap_or_else(|| ui.available_width())
            .min(ui.available_width())
            .max(0.0);
        let intrinsic: Vec<f32> = self
            .tabs
            .iter()
            .map(|tab| {
                let visible_icon = tab.icon.or(tab.selected_icon);
                let label_visible = !tab.hide_label || visible_icon.is_none();
                let text_width = if label_visible {
                    ui.painter()
                        .layout_no_wrap(tab.label.to_string(), font.clone(), colors.primary)
                        .size()
                        .x
                } else {
                    0.0
                };
                let icon_width = if visible_icon.is_some() {
                    icon_size + if label_visible { 4.0 } else { 0.0 }
                } else {
                    0.0
                };
                (text_width + icon_width + 24.0 + if tab.closable { 24.0 } else { 0.0 }).max(height)
            })
            .collect();
        let per_tab: Vec<f32> = if self.layout == TabListLayout::Fill && !intrinsic.is_empty() {
            vec![width / intrinsic.len() as f32; intrinsic.len()]
        } else {
            intrinsic
                .into_iter()
                .map(|width| {
                    if self.pattern == TabListPattern::Tabs {
                        width.min(184.0)
                    } else {
                        width
                    }
                })
                .collect()
        };
        let enabled: Vec<bool> = self
            .tabs
            .iter()
            .map(|t| !self.disabled && !t.disabled)
            .collect();
        let mut tabs = Vec::with_capacity(self.tabs.len());
        let mut changed = false;
        let mut activated_index = None;
        let mut close_requested = None;
        let active_before = selected.clone();
        let group_role = if self.pattern == TabListPattern::Tabs {
            Role::TabList
        } else {
            Role::Navigation
        };
        let group = ui
            .scope_builder(
                UiBuilder::new()
                    .id_salt(("tab-list", self.id.as_ref()))
                    .sense(Sense::hover())
                    .accessibility_role(group_role)
                    .accessibility_label(self.label.to_string()),
                |ui| {
                    ui.set_width(width);
                    let mut render = |ui: &mut Ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 0.0;
                            for (index, tab) in self.tabs.iter().enumerate() {
                                let is_selected = selected.as_str() == tab.value.as_ref();
                                let interactive = enabled[index] && ui.is_enabled();
                                let (rect, _) = ui.allocate_exact_size(
                                    vec2(per_tab[index], height),
                                    Sense::hover(),
                                );
                                let tab_hit = if tab.closable {
                                    Rect::from_min_max(
                                        rect.min,
                                        pos2((rect.right() - 27.0).max(rect.left()), rect.bottom()),
                                    )
                                } else {
                                    rect
                                };
                                let mut response = ui.interact(
                                    tab_hit,
                                    ui.make_persistent_id(("tab", tab.value.as_ref())),
                                    if interactive && self.draggable {
                                        Sense::click_and_drag()
                                    } else if interactive {
                                        Sense::click()
                                    } else {
                                        Sense::hover()
                                    },
                                );
                                if self.pattern == TabListPattern::Tabs {
                                    response.widget_info(|| {
                                        WidgetInfo::selected(
                                            Role::Tab,
                                            interactive,
                                            is_selected,
                                            tab.label.as_ref(),
                                        )
                                    });
                                } else {
                                    let name = if is_selected {
                                        format!("Current: {}", tab.label)
                                    } else {
                                        tab.label.to_string()
                                    };
                                    let role = if tab.href.is_some() {
                                        Role::Link
                                    } else {
                                        Role::Button
                                    };
                                    response.widget_info(|| {
                                        WidgetInfo::labeled(role, interactive, name.clone())
                                    });
                                }
                                if interactive && response.clicked() {
                                    activated_index = Some(index);
                                    if !is_selected {
                                        *selected = tab.value.to_string();
                                        response.mark_changed();
                                        changed = true;
                                    }
                                    ui.ctx().request_repaint();
                                }
                                if ui.is_rect_visible(rect) {
                                    let ink = if !interactive {
                                        colors.disabled
                                    } else if is_selected || response.hovered() {
                                        colors.primary
                                    } else {
                                        colors.secondary
                                    };
                                    if is_selected && self.pattern == TabListPattern::Tabs {
                                        ui.painter().rect_filled(
                                            rect.shrink2(vec2(2.0, 3.0)),
                                            CornerRadius::same(8),
                                            crate::Theme::from_ui(ui).selection,
                                        );
                                    }
                                    if interactive && response.hovered() {
                                        ui.painter().rect_filled(
                                            rect.shrink2(vec2(2.0, 3.0)),
                                            CornerRadius::same(6),
                                            colors.emphasized_border.gamma_multiply(0.16),
                                        );
                                    }
                                    if response.has_focus() {
                                        ui.painter().rect_stroke(
                                            rect.shrink(1.5),
                                            CornerRadius::same(6),
                                            Stroke::new(1.5, colors.accent),
                                            StrokeKind::Inside,
                                        );
                                    }
                                    let icon = if is_selected {
                                        tab.selected_icon.or(tab.icon)
                                    } else {
                                        tab.icon
                                    };
                                    let label_visible = !tab.hide_label || icon.is_none();
                                    let icon_width = if icon.is_some() {
                                        icon_size + if label_visible { 4.0 } else { 0.0 }
                                    } else {
                                        0.0
                                    };
                                    let galley = if label_visible {
                                        Some(ellipsize(
                                            ui,
                                            tab.label.as_ref(),
                                            font.clone(),
                                            ink,
                                            (rect.width()
                                                - 24.0
                                                - icon_width
                                                - if tab.closable { 24.0 } else { 0.0 })
                                            .max(0.0),
                                        ))
                                    } else {
                                        None
                                    };
                                    let text_width = galley.as_ref().map_or(0.0, |g| g.size().x);
                                    let start = rect.center().x
                                        - (text_width + icon_width) * 0.5
                                        - if tab.closable { 9.0 } else { 0.0 };
                                    if let Some(icon) = icon {
                                        icon(
                                            ui.painter(),
                                            pos2(start + icon_size * 0.5, rect.center().y),
                                            icon_size,
                                            ink,
                                        );
                                    }
                                    if let Some(galley) = galley {
                                        ui.painter().with_clip_rect(rect).galley(
                                            pos2(
                                                start + icon_width,
                                                rect.center().y - galley.size().y * 0.5,
                                            ),
                                            galley,
                                            ink,
                                        );
                                    }
                                }
                                if tab.closable && rect.width() >= 38.0 {
                                    let close_rect = Rect::from_center_size(
                                        pos2(rect.right() - 14.0, rect.center().y),
                                        vec2(24.0, height.min(28.0)),
                                    );
                                    let close = ui.interact(
                                        close_rect,
                                        ui.make_persistent_id(("close", tab.value.as_ref())),
                                        if interactive {
                                            Sense::click()
                                        } else {
                                            Sense::hover()
                                        },
                                    );
                                    close.widget_info(|| {
                                        WidgetInfo::labeled(Role::Button, interactive, "Close tab")
                                    });
                                    if interactive && close.clicked() {
                                        close_requested = Some(tab.value.to_string());
                                    }
                                    let color = if close.hovered() {
                                        colors.primary
                                    } else {
                                        colors.secondary
                                    };
                                    if close.hovered() && interactive {
                                        ui.painter().rect_filled(
                                            close_rect.shrink(2.0),
                                            CornerRadius::same(6),
                                            colors.emphasized_border.gamma_multiply(0.25),
                                        );
                                    }
                                    let c = close_rect.center();
                                    let stroke = Stroke::new(1.3, color);
                                    ui.painter().line_segment(
                                        [c + vec2(-3.5, -3.5), c + vec2(3.5, 3.5)],
                                        stroke,
                                    );
                                    ui.painter().line_segment(
                                        [c + vec2(3.5, -3.5), c + vec2(-3.5, 3.5)],
                                        stroke,
                                    );
                                }
                                tabs.push(response);
                            }
                        });
                    };
                    if self.overflow != TabListOverflow::Visible
                        && self.layout == TabListLayout::Hug
                    {
                        egui::ScrollArea::horizontal()
                            .id_salt(("tab-list-scroll", self.id.as_ref()))
                            .max_width(width)
                            .auto_shrink([false, true])
                            .show(ui, |ui| render(ui));
                    } else {
                        render(ui);
                    }
                    ui.add_space(if self.has_divider { 5.0 } else { 3.0 });
                },
            )
            .response;
        if let Some(focused) = tabs.iter().position(Response::has_focus) {
            ui.ctx().memory_mut(|memory| {
                memory.set_focus_lock_filter(
                    tabs[focused].id,
                    EventFilter {
                        horizontal_arrows: true,
                        vertical_arrows: self.pattern == TabListPattern::Navigation,
                        ..EventFilter::default()
                    },
                );
            });
            if !self.disabled
                && let Some(next) = tab_navigation(ui, focused, &enabled, self.pattern)
            {
                ui.ctx()
                    .memory_mut(|memory| memory.request_focus(tabs[next].id));
                ui.ctx().request_repaint();
            }
        }
        let selected_index = self
            .tabs
            .iter()
            .position(|tab| tab.value.as_ref() == selected);
        if self.has_divider && ui.is_rect_visible(group.rect) {
            let y = group.rect.bottom() - 1.0;
            ui.painter().hline(
                group.rect.x_range(),
                y,
                Stroke::new(1.0, colors.emphasized_border),
            );
        }
        let active_indicator = selected_index
            .filter(|_| self.pattern == TabListPattern::Navigation)
            .and_then(|i| tabs.get(i))
            .map(|r| {
                Rect::from_min_size(
                    pos2(
                        r.rect.left() + 8.0,
                        if self.has_divider {
                            group.rect.bottom() - 3.0
                        } else {
                            r.rect.bottom() - 2.0
                        },
                    ),
                    vec2((r.rect.width() - 16.0).max(0.0), 2.0),
                )
            });
        if let Some(active) = active_indicator
            && ui.is_rect_visible(active)
        {
            ui.painter()
                .rect_filled(active, CornerRadius::same(1), colors.accent);
        }
        let activated_value = activated_index.map(|i| self.tabs[i].value.to_string());
        let activated_href = if self.pattern == TabListPattern::Navigation {
            activated_index.and_then(|i| self.tabs[i].href.as_deref().map(str::to_owned))
        } else {
            None
        };
        let selected_panel_id = if self.pattern == TabListPattern::Tabs {
            selected_index.and_then(|i| self.tabs[i].panel_id.as_deref().map(str::to_owned))
        } else {
            None
        };
        if !changed {
            debug_assert_eq!(selected.as_str(), active_before.as_str());
        }
        TabListResponse {
            group,
            tabs,
            changed,
            selected: selected.clone(),
            activated_value,
            activated_href,
            selected_panel_id,
            active_indicator,
            close_requested,
        }
    }
}

fn tab_navigation(
    ui: &mut Ui,
    focused: usize,
    enabled: &[bool],
    pattern: TabListPattern,
) -> Option<usize> {
    let key = ui.input_mut(|input| {
        if input.consume_key(Modifiers::NONE, Key::Home) {
            Some(0)
        } else if input.consume_key(Modifiers::NONE, Key::End) {
            Some(1)
        } else if input.consume_key(Modifiers::NONE, Key::ArrowRight)
            || (pattern == TabListPattern::Navigation
                && input.consume_key(Modifiers::NONE, Key::ArrowDown))
        {
            Some(2)
        } else if input.consume_key(Modifiers::NONE, Key::ArrowLeft)
            || (pattern == TabListPattern::Navigation
                && input.consume_key(Modifiers::NONE, Key::ArrowUp))
        {
            Some(3)
        } else {
            None
        }
    })?;
    if enabled.is_empty() || !enabled.iter().any(|v| *v) {
        return None;
    }
    match key {
        0 => enabled.iter().position(|v| *v),
        1 => enabled.iter().rposition(|v| *v),
        2 => (1..=enabled.len())
            .map(|delta| (focused + delta) % enabled.len())
            .find(|i| enabled[*i]),
        _ => (1..=enabled.len())
            .map(|delta| (focused + enabled.len() - delta) % enabled.len())
            .find(|i| enabled[*i]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tab_selection_and_close_are_separate_intents() {
        let ordinary = Tab::new("doc-1", "Untitled").closable(true);
        assert!(ordinary.closable);
        assert_eq!(ordinary.value.as_ref(), "doc-1");
        assert_eq!(ordinary.label.as_ref(), "Untitled");
        let pinned = Tab::new("welcome", "Welcome");
        assert!(!pinned.closable);
    }

    #[test]
    fn tablist_contract_defaults_and_width_guard() {
        assert_eq!(TabListPattern::default(), TabListPattern::Navigation);
        assert_eq!(TabListLayout::default(), TabListLayout::Hug);
        assert_eq!(TabListOverflow::default(), TabListOverflow::Auto);
        assert!(TabList::new("test", "Test").width(f32::NAN).width.is_none());
    }
}
