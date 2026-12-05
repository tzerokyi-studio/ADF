#![forbid(unsafe_code)]

pub mod action_audit;
pub mod ambient_veil;
pub mod components;
#[cfg(feature = "native-lint")]
pub mod contract_gate;
pub mod elevation;
pub mod gestures;
pub mod layout;
pub mod materials;
pub mod motion;
pub mod scroll;
pub mod theme;
pub mod tokens;
pub mod visuals;

pub mod edge_hud;
pub mod heading;
pub mod silhouette;
pub mod slide_sidebar;
pub mod status_bar;
pub mod workspace_anchor;

pub use components::segmented::{Segment, SegmentResponse, SegmentedControl};
pub use theme::Theme;
