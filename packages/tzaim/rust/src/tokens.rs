
pub const SEGMENT_HEIGHT: f32 = 28.0;
pub const SEGMENT_COMPACT_WIDTH: f32 = 28.0;
pub const SEGMENT_PADDING: f32 = 8.0;
pub const SEGMENT_GAP: f32 = 4.0;
pub const SEGMENT_COMPACT_GAP: f32 = 2.0;
pub const RAIL_INSET_X: f32 = 2.0;
pub const RAIL_INSET_Y: f32 = RAIL_INSET_X;
pub const SELECTION_RADIUS: f32 = 13.0;
pub const CAPTION_SIZE: f32 = 11.0;
pub const ICON_SIZE: f32 = 16.0;
pub const ICON_GAP: f32 = 6.0;
pub const SELECTION_SECONDS: f64 = 0.11;
pub const HOVER_SECONDS: f32 = 0.14;

pub const TAP_SECONDS: f32 = 0.32;
pub const ACCENT: egui::Color32 = egui::Color32::from_rgb(125, 127, 132);
pub const FIELD_HEIGHT: f32 = 28.0;
pub const FIELD_GAP: f32 = 3.0;
pub const FIELD_RADIUS: f32 = 6.0;

pub const SCROLL_WIDTH: f32 = 4.0;
pub const SCROLL_INNER_GAP: f32 = 6.0;
pub const SCROLL_OUTER_GAP: f32 = 4.0;
pub const SCROLL_LANE: f32 = SCROLL_WIDTH + SCROLL_INNER_GAP + SCROLL_OUTER_GAP;
pub const SCROLL_CORNER_INSET: f32 = 12.0;
pub const SCROLL_THUMB_MIN: f32 = 32.0;

pub const CANVAS: egui::Color32 = egui::Color32::from_rgb(19, 20, 23);

pub const AMBIENT_VEIL_STRENGTH: f32 = 0.80;

pub mod spacing {
    pub fn points_for_step(step: f32) -> Option<f32> {
        const STEPS: [f32; 11] = [0.0, 0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 5.0, 6.0, 8.0, 10.0];
        STEPS.contains(&step).then_some(step * 4.0)
    }
}

pub mod typography {
    pub const OVERLINE: f32 = 10.0;
    pub const METADATA: f32 = 11.0;
    pub const CONTROL: f32 = 13.0;
    pub const CAPTION: f32 = 12.0;
    pub const BODY: f32 = 14.0;
    pub const SUPPORTING_TITLE: f32 = 16.0;
    pub const SECTION: f32 = 18.0;
    pub const PAGE_TITLE: f32 = 24.0;
}

pub mod geometry {
    pub const REGION_GAP: f32 = 0.0;
    pub const CONTENT_PAD: f32 = super::space::LG;
    pub const SMALL_PAD: f32 = super::space::SM;
    pub const TIGHT_GAP: f32 = 6.0;
    pub const COMPACT_GAP: f32 = 10.0;
    pub const LAYOUT_GAP: f32 = super::space::MD;
    pub const SECTION_GAP: f32 = super::space::LG;
    pub const ACTION_HEIGHT: f32 = 28.0;
    pub const ICON_HIT: f32 = 36.0;
    pub const SLIDER_RAIL_HEIGHT: f32 = 4.0;
    pub const SLIDER_KNOB_RADIUS: f32 = 6.0;
    pub const ROW_HEIGHT: f32 = 34.0;
    pub const ACTION_RADIUS: f32 = ACTION_HEIGHT * 0.5;
    pub const SELECTED_ROW_RADIUS: f32 = 7.0;
    pub const MODAL_RADIUS: f32 = 13.0;
}

pub mod space {
    pub const XS: f32 = 4.0;
    pub const SM: f32 = 8.0;
    pub const MD: f32 = 12.0;
    pub const LG: f32 = 16.0;
    pub const XL: f32 = 18.0;
    pub const XXL: f32 = 24.0;
}

pub mod text {
    pub const CAPTION: f32 = super::typography::CAPTION;
    pub const BODY: f32 = super::typography::BODY;
    pub const SUBHEADING: f32 = super::typography::SUPPORTING_TITLE;
    pub const HEADING: f32 = super::typography::SECTION;
    pub const DISPLAY: f32 = super::typography::PAGE_TITLE;

    pub fn install(style: &mut egui::Style) {
        use egui::{FontId, TextStyle};
        for (role, size) in [
            (TextStyle::Small, CAPTION),
            (TextStyle::Body, BODY),
            (TextStyle::Button, BODY),
            (TextStyle::Heading, HEADING),
        ] {
            style.text_styles.insert(role, FontId::proportional(size));
        }
        style
            .text_styles
            .insert(TextStyle::Monospace, FontId::monospace(BODY));
    }
}

#[cfg(test)]
mod semantic_scale_tests {
    use super::{space, text};

    #[test]
    fn semantic_scales_are_strictly_ordered() {
        assert!(
            [
                space::XS,
                space::SM,
                space::MD,
                space::LG,
                space::XL,
                space::XXL
            ]
            .windows(2)
            .all(|pair| pair[0] < pair[1])
        );
        assert!(
            [
                text::CAPTION,
                text::BODY,
                text::SUBHEADING,
                text::HEADING,
                text::DISPLAY
            ]
            .windows(2)
            .all(|pair| pair[0] < pair[1])
        );
    }
}
