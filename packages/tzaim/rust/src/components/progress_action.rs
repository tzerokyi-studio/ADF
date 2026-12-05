
use crate::{
    Theme,
    tokens::{space, text},
};
use egui::{Align2, Color32, FontId, Pos2, Rect, Role, Sense, Stroke, Ui, WidgetInfo, pos2, vec2};
use std::f32::consts::{FRAC_PI_2, TAU};
use std::time::Duration;

const HEIGHT: f32 = super::flat::ACTION_HEIGHT;
const MIN_WIDTH: f32 = 104.0;
const ICON_SLOT: f32 = 18.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ProgressActionState {
    Ready,
    Active {
        progress: Option<f32>,
    },
    Stopping,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgressActionEvent {
    Start,
    Cancel,
}

#[derive(Clone, Copy, Debug)]
pub struct ProgressActionLabels<'a> {
    pub ready: &'a str,
    pub cancel: &'a str,
    pub stopping: &'a str,
}

impl<'a> ProgressActionLabels<'a> {
    pub const fn new(ready: &'a str, cancel: &'a str, stopping: &'a str) -> Self {
        Self {
            ready,
            cancel,
            stopping,
        }
    }
}

impl ProgressActionState {
    fn label<'a>(self, labels: ProgressActionLabels<'a>) -> &'a str {
        match self {
            Self::Ready => labels.ready,
            Self::Active { .. } => labels.cancel,
            Self::Stopping => labels.stopping,
        }
    }

    fn activation(self, enabled: bool) -> Option<ProgressActionEvent> {
        if !enabled {
            return None;
        }
        match self {
            Self::Ready => Some(ProgressActionEvent::Start),
            Self::Active { .. } => Some(ProgressActionEvent::Cancel),
            Self::Stopping => None,
        }
    }

    pub fn fraction(self) -> Option<f32> {
        match self {
            Self::Active { progress: Some(p) } if p.is_finite() => Some(p.clamp(0.0, 1.0)),
            _ => None,
        }
    }
}

fn capsule_width(ui: &Ui, labels: ProgressActionLabels<'_>) -> f32 {
    let font = FontId::proportional(text::BODY);
    let widest = [labels.ready, labels.cancel, labels.stopping]
        .into_iter()
        .map(|text| {
            ui.painter()
                .layout_no_wrap(text.to_owned(), font.clone(), Color32::WHITE)
                .rect
                .width()
        })
        .fold(0.0_f32, f32::max);
    (widest + ICON_SLOT + 2.0 * space::LG).max(MIN_WIDTH)
}

fn paint_meter(ui: &Ui, rect: Rect, fraction: f32, theme: Theme) {
    super::progress::paint(
        ui.painter(),
        rect.shrink(2.0),
        fraction,
        Color32::TRANSPARENT,
        theme.hover,
    );
}

fn paint_spinner(ui: &Ui, center: Pos2, fraction: Option<f32>, spinning: bool, theme: Theme) {
    const RADIUS: f32 = 6.0;
    ui.painter().circle_stroke(
        center,
        RADIUS,
        Stroke::new(1.7, theme.muted.gamma_multiply(0.4)),
    );
    let (start, sweep) = if let Some(value) = fraction {
        (-FRAC_PI_2, TAU * value)
    } else {
        let phase = (ui.input(|i| i.time) as f32 * 0.9).fract();
        (-FRAC_PI_2 + TAU * phase, TAU * 0.67)
    };
    if sweep > 0.0 {
        let points = (0..=18)
            .map(|i| {
                let angle = start + sweep * i as f32 / 18.0;
                pos2(
                    center.x + angle.cos() * RADIUS,
                    center.y + angle.sin() * RADIUS,
                )
            })
            .collect();
        ui.painter()
            .add(egui::Shape::line(points, Stroke::new(2.1, theme.ink)));
    }
    if spinning {
        ui.ctx().request_repaint_after(Duration::from_millis(33));
    }
}

pub fn progress_action(
    ui: &mut Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    state: ProgressActionState,
    labels: ProgressActionLabels<'_>,
    enabled: bool,
) -> Option<ProgressActionEvent> {
    ui.push_id(id, |ui| {
        let label = state.label(labels);
        let can_activate = state.activation(enabled && ui.is_enabled()).is_some();
        let sense = if can_activate {
            Sense::click()
        } else {
            Sense::hover()
        };
        let (rect, response) =
            ui.allocate_exact_size(vec2(capsule_width(ui, labels), HEIGHT), sense);
        response.widget_info(|| WidgetInfo::labeled(Role::Button, can_activate, label));

        let theme = Theme::from_ui(ui);
        let available = enabled && ui.is_enabled();
        let fill = if can_activate
            && (response.has_focus() || response.hovered() || response.is_pointer_button_down_on())
        {
            theme.selection
        } else {
            theme.rail
        };
        ui.painter().rect_filled(rect, HEIGHT * 0.5, fill);
        if can_activate && response.has_focus() {
            ui.painter().rect_stroke(
                rect,
                HEIGHT * 0.5,
                Stroke::new(1.0, theme.focus),
                egui::StrokeKind::Inside,
            );
        }

        if let Some(value) = state.fraction() {
            paint_meter(ui, rect, value, theme);
        }

        let text_width = ui
            .painter()
            .layout_no_wrap(
                label.to_owned(),
                FontId::proportional(text::BODY),
                Color32::WHITE,
            )
            .rect
            .width();
        let has_indicator = !matches!(state, ProgressActionState::Ready);
        let group_width = text_width + if has_indicator { ICON_SLOT + 4.0 } else { 0.0 };
        let start_x = rect.center().x - group_width * 0.5;

        if has_indicator {
            let fraction = state.fraction();
            let spinning = fraction.is_none();
            paint_spinner(
                ui,
                pos2(start_x + 7.0, rect.center().y),
                fraction,
                spinning,
                theme,
            );
        }
        let label_x = start_x + if has_indicator { ICON_SLOT + 4.0 } else { 0.0 };
        ui.painter().text(
            pos2(label_x, rect.center().y),
            Align2::LEFT_CENTER,
            label,
            FontId::proportional(text::BODY),
            if available { theme.ink } else { theme.disabled },
        );

        let activate = can_activate
            && (response.clicked()
                || (response.has_focus()
                    && ui.input(|input| {
                        input.key_pressed(egui::Key::Enter) || input.key_pressed(egui::Key::Space)
                    })));
        if activate {
            state.activation(true)
        } else {
            None
        }
    })
    .inner
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events_follow_host_lifecycle_without_duplicate_cancel() {
        assert_eq!(
            ProgressActionState::Ready.activation(true),
            Some(ProgressActionEvent::Start)
        );
        assert_eq!(
            ProgressActionState::Active { progress: None }.activation(true),
            Some(ProgressActionEvent::Cancel)
        );
        assert_eq!(ProgressActionState::Stopping.activation(true), None);
        for state in [
            ProgressActionState::Ready,
            ProgressActionState::Active {
                progress: Some(0.5),
            },
            ProgressActionState::Stopping,
        ] {
            assert_eq!(state.activation(false), None);
        }
    }

    #[test]
    fn invalid_or_missing_progress_is_not_misrepresented_as_zero() {
        assert_eq!(
            ProgressActionState::Active { progress: None }.fraction(),
            None
        );
        assert_eq!(
            ProgressActionState::Active {
                progress: Some(f32::NAN)
            }
            .fraction(),
            None
        );
        assert_eq!(
            ProgressActionState::Active {
                progress: Some(f32::INFINITY)
            }
            .fraction(),
            None
        );
        assert_eq!(
            ProgressActionState::Active {
                progress: Some(-0.5)
            }
            .fraction(),
            Some(0.0)
        );
        assert_eq!(
            ProgressActionState::Active {
                progress: Some(1.5)
            }
            .fraction(),
            Some(1.0)
        );
        assert_eq!(ProgressActionState::Stopping.fraction(), None);
    }

    #[test]
    fn localized_state_labels_are_selected_without_hidden_english_copy() {
        let labels = ProgressActionLabels::new("시작", "중지", "중지 중");
        assert_eq!(ProgressActionState::Ready.label(labels), "시작");
        assert_eq!(
            ProgressActionState::Active { progress: None }.label(labels),
            "중지"
        );
        assert_eq!(ProgressActionState::Stopping.label(labels), "중지 중");
    }

    #[test]
    fn headless_paint_path_supports_all_states_without_a_worker() {
        let context = egui::Context::default();
        for state in [
            ProgressActionState::Ready,
            ProgressActionState::Active { progress: None },
            ProgressActionState::Active {
                progress: Some(0.4),
            },
            ProgressActionState::Stopping,
        ] {
            let mut output = context.run_ui(egui::RawInput::default(), |ui| {
                progress_action(
                    ui,
                    "headless",
                    state,
                    ProgressActionLabels::new("Start", "Cancel", "Stopping"),
                    true,
                );
            });
            assert!(!output.shapes.is_empty());
            output.textures_delta.clear();
        }
    }
}
