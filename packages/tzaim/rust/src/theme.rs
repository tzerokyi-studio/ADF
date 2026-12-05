use egui::{self, Color32, Ui};

#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub rail: Color32,
    pub rail_rim: Color32,
    pub selection: Color32,
    pub selection_rim: Color32,
    pub highlight: Color32,
    pub shadow: Color32,
    pub ink: Color32,
    pub muted: Color32,
    pub disabled: Color32,
    pub hover: Color32,
    pub focus: Color32,
    pub header: Color32,
    pub navigation: Color32,
    pub workspace: Color32,
    pub status_surface: Color32,
    pub selected_action: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub modal_surface: Color32,
    pub modal_border: Color32,
    pub overlay_scrim: Color32,
    pub warning: Color32,
}

impl Theme {
    pub fn from_ui(ui: &Ui) -> Self {
        if ui.visuals().dark_mode {
            Self::dark()
        } else {
            Self::light()
        }
    }

    pub fn dark() -> Self {
        Self {
            rail: Color32::from_black_alpha(116),
            rail_rim: Color32::from_white_alpha(17),
            selection: Color32::from_rgb(45, 52, 62),
            selection_rim: Color32::from_white_alpha(56),
            highlight: Color32::from_white_alpha(88),
            shadow: Color32::from_black_alpha(83),
            ink: Color32::from_gray(246),
            muted: Color32::from_gray(179),
            disabled: Color32::from_gray(115),
            hover: Color32::from_white_alpha(17),
            focus: Color32::from_rgb(164, 191, 221),
            header: Color32::from_rgb(27, 29, 33),
            navigation: Color32::from_rgb(26, 28, 32),
            workspace: Color32::from_rgb(21, 23, 27),
            status_surface: Color32::from_rgb(36, 39, 45),
            selected_action: Color32::from_rgb(61, 67, 76),
            text_primary: Color32::from_rgb(229, 233, 238),
            text_secondary: Color32::from_rgb(159, 164, 173),
            modal_surface: Color32::from_rgb(42, 46, 53),
            modal_border: Color32::from_gray(85),
            overlay_scrim: Color32::from_black_alpha(158),
            warning: Color32::from_rgb(220, 172, 96),
        }
    }

    pub fn light() -> Self {
        Self {
            rail: Color32::from_black_alpha(18),
            rail_rim: Color32::from_black_alpha(22),
            selection: Color32::from_rgb(244, 247, 251),
            selection_rim: Color32::from_black_alpha(45),
            highlight: Color32::from_white_alpha(220),
            shadow: Color32::from_black_alpha(35),
            ink: Color32::from_gray(35),
            muted: Color32::from_gray(82),
            disabled: Color32::from_gray(145),
            hover: Color32::from_black_alpha(14),
            focus: Color32::from_rgb(51, 104, 162),
            header: Color32::from_rgb(240, 242, 245),
            navigation: Color32::from_rgb(237, 239, 243),
            workspace: Color32::from_rgb(249, 250, 251),
            status_surface: Color32::from_rgb(229, 233, 239),
            selected_action: Color32::from_rgb(218, 225, 233),
            text_primary: Color32::from_rgb(37, 43, 50),
            text_secondary: Color32::from_rgb(92, 99, 111),
            modal_surface: Color32::from_rgb(253, 254, 255),
            modal_border: Color32::from_gray(179),
            overlay_scrim: Color32::from_black_alpha(95),
            warning: Color32::from_rgb(143, 89, 24),
        }
    }
}

pub fn mix_ink(from: egui::Color32, to: egui::Color32, amount: f32) -> egui::Color32 {
    let t = amount.clamp(0.0, 1.0);
    let channel = |a: u8, b: u8| ((a as f32 * (1.0 - t) + b as f32 * t).round()) as u8;
    egui::Color32::from_rgb(
        channel(from.r(), to.r()),
        channel(from.g(), to.g()),
        channel(from.b(), to.b()),
    )
}

#[cfg(test)]
mod mix_tests {
    use super::*;
    #[test]
    fn accent_mix_reaches_both_endpoints() {
        let c = Color32::from_gray(170);
        assert_eq!(mix_ink(c, crate::tokens::ACCENT, 0.0), c);
        assert_eq!(
            mix_ink(c, crate::tokens::ACCENT, 1.0),
            crate::tokens::ACCENT
        );
    }
}

#[cfg(test)]
mod design_contract_tests {
    use super::*;

    const _: () = {
        assert!(crate::tokens::geometry::SMALL_PAD > 0.0);
        assert!(crate::tokens::typography::BODY > crate::tokens::typography::CAPTION);
    };

    fn luminance(color: Color32) -> f64 {
        let channel = |value: u8| {
            let s = f64::from(value) / 255.0;
            if s <= 0.04045 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        };
        channel(color.r()) * 0.2126 + channel(color.g()) * 0.7152 + channel(color.b()) * 0.0722
    }
    fn contrast(a: Color32, b: Color32) -> f64 {
        let la = luminance(a);
        let lb = luminance(b);
        (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
    }
    #[test]
    fn both_themes_keep_readable_text_ink() {
        for t in [Theme::dark(), Theme::light()] {
            for surface in [t.workspace, t.navigation, t.header] {
                assert!(
                    contrast(t.text_primary, surface) >= 4.5,
                    "theme text has insufficient contrast: {t:?}"
                );
                assert!(
                    contrast(t.text_secondary, surface) >= 4.5,
                    "muted theme text has insufficient contrast: {t:?}"
                );
            }
            assert_eq!(t.modal_surface.a(), 255);
        }
    }
    #[test]
    fn shared_geometry_is_finite_and_capsule_radius_matches_height() {
        let g = crate::tokens::geometry::ACTION_HEIGHT;
        let r = crate::tokens::geometry::ACTION_RADIUS;
        assert!(g.is_finite() && g >= 24.0);
        assert!((r - g / 2.0).abs() < f32::EPSILON);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ControlState {
    pub enabled: bool,
    pub selected: bool,
    pub hovered: bool,
    pub focused: bool,
    pub pressed: bool,
}
impl ControlState {
    pub fn from_response(ui: &Ui, response: &egui::Response, selected: bool) -> Self {
        let enabled = ui.is_enabled() && response.enabled();
        Self {
            enabled,
            selected,
            hovered: enabled && response.hovered(),
            focused: enabled && response.has_focus(),
            pressed: enabled && response.is_pointer_button_down_on(),
        }
    }
    pub fn emphasized(self) -> bool {
        self.enabled && (self.hovered || self.focused || self.pressed)
    }
    pub fn ink(self, theme: Theme) -> Color32 {
        if !self.enabled {
            theme.disabled
        } else if self.selected || self.emphasized() {
            theme.ink
        } else {
            theme.muted
        }
    }
}

pub fn state_progress(ui: &Ui, id: egui::Id, active: bool, reduced_motion: bool) -> f32 {
    if reduced_motion || ui.style().animation_time <= 0.0 {
        if active { 1.0 } else { 0.0 }
    } else {
        ui.ctx()
            .animate_bool_with_time(id, active, crate::tokens::HOVER_SECONDS)
    }
}

#[cfg(test)]
mod control_state_tests {
    use super::*;
    #[test]
    fn disabled_state_has_priority_over_selection_and_hover() {
        let theme = Theme::light();
        let disabled = ControlState {
            enabled: false,
            selected: true,
            hovered: true,
            focused: true,
            pressed: true,
        };
        assert_eq!(disabled.ink(theme), theme.disabled);
        assert!(!disabled.emphasized());
        let normal = ControlState {
            enabled: true,
            selected: false,
            hovered: false,
            focused: false,
            pressed: false,
        };
        assert_eq!(normal.ink(theme), theme.muted);
        assert_eq!(
            ControlState {
                selected: true,
                ..normal
            }
            .ink(theme),
            theme.ink
        );
    }
}
