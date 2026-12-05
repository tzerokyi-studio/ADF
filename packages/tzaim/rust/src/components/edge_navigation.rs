use egui::{Color32, Mesh, Pos2, Rect, Role, Sense, Ui, WidgetInfo, pos2};

const X_STEPS: usize = 26;
const Y_STEPS: usize = 36;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EdgeDirection {
    Previous,
    Next,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EdgeNavigationStyle {
    pub side_fraction: f32,
    pub min_side: f32,
    pub max_side: f32,
    pub edge_inset: f32,
    pub header_inset: f32,
    pub bottom_inset: f32,
    pub shade_fraction: f32,
    pub peak_alpha: f32,
    pub fade_seconds: f32,
    pub compact_wide_layout: bool,
    pub glass_falloff: bool,
}

impl Default for EdgeNavigationStyle {
    fn default() -> Self {
        Self {
            side_fraction: 0.18,
            min_side: 88.0,
            max_side: 228.0,
            edge_inset: 10.0,
            header_inset: 48.0,
            bottom_inset: 12.0,
            shade_fraction: 1.0 / 3.0,
            peak_alpha: 0.27,
            fade_seconds: 0.17,
            compact_wide_layout: false,
            glass_falloff: false,
        }
    }
}

pub fn edge_side_width(root: Rect, style: EdgeNavigationStyle) -> f32 {
    let normal = (root.width() * style.side_fraction)
        .clamp(style.min_side, style.max_side)
        .min(root.width() * 0.24);
    if !style.compact_wide_layout {
        return normal;
    }
    let aspect = root.width() / root.height().max(1.0);
    let wide = ((aspect - 1.0) / 0.65).clamp(0.0, 1.0);
    let cap = (root.height() * 0.18).clamp(44.0, 84.0);
    egui::lerp(normal..=normal.min(cap), wide)
}

pub fn edge_navigation_zones(root: Rect, style: EdgeNavigationStyle) -> [Rect; 2] {
    let width = edge_side_width(root, style);
    let top = root.top() + style.header_inset;
    let bottom = (root.bottom() - style.bottom_inset).max(top);
    [
        Rect::from_min_max(
            pos2(root.left() + style.edge_inset, top),
            pos2(root.left() + style.edge_inset + width, bottom),
        ),
        Rect::from_min_max(
            pos2(root.right() - style.edge_inset - width, top),
            pos2(root.right() - style.edge_inset, bottom),
        ),
    ]
}

pub fn edge_navigation_center(root: Rect, style: EdgeNavigationStyle) -> Rect {
    let [left, right] = edge_navigation_zones(root, style);
    Rect::from_min_max(
        pos2(left.right() + 3.0, left.top()),
        pos2(right.left() - 3.0, right.bottom()),
    )
}

pub fn edge_shade_rect(
    root: Rect,
    direction: EdgeDirection,
    width: f32,
    style: EdgeNavigationStyle,
) -> Rect {
    let shade_width = width * style.shade_fraction;
    let half_height = (root.height() * 0.36).clamp(90.0, 280.0);
    let x = if direction == EdgeDirection::Previous {
        root.left()
    } else {
        root.right() - shade_width
    };
    Rect::from_min_max(
        pos2(x, root.center().y - half_height),
        pos2(x + shade_width, root.center().y + half_height),
    )
}

pub fn edge_shade_mesh(
    bounds: Rect,
    direction: EdgeDirection,
    strength: f32,
    style: EdgeNavigationStyle,
) -> Mesh {
    let mut mesh = Mesh::default();
    let opacity = strength.clamp(0.0, 1.0) * style.peak_alpha.clamp(0.0, 1.0);
    for row in 0..=Y_STEPS {
        let y_unit = row as f32 / Y_STEPS as f32;
        let yy = 2.0 * y_unit - 1.0;
        let y = egui::lerp(bounds.top()..=bounds.bottom(), y_unit);
        for col in 0..=X_STEPS {
            let x_unit = col as f32 / X_STEPS as f32;
            let xx = if direction == EdgeDirection::Previous {
                x_unit
            } else {
                1.0 - x_unit
            };
            let x = egui::lerp(bounds.left()..=bounds.right(), x_unit);
            let ellipse = (1.0 - xx * xx - yy * yy).max(0.0);
            let falloff = if style.glass_falloff {
                ellipse.powf(1.15)
            } else {
                ellipse * ellipse
            };
            let alpha = (255.0 * opacity * falloff).round() as u8;
            mesh.vertices.push(egui::epaint::Vertex::untextured(
                pos2(x, y),
                Color32::from_rgba_unmultiplied(6, 8, 12, alpha),
            ));
        }
    }
    for row in 0..Y_STEPS as u32 {
        for col in 0..X_STEPS as u32 {
            let p = row * (X_STEPS as u32 + 1) + col;
            mesh.indices.extend_from_slice(&[
                p,
                p + 1,
                p + X_STEPS as u32 + 1,
                p + 1,
                p + X_STEPS as u32 + 2,
                p + X_STEPS as u32 + 1,
            ]);
        }
    }
    mesh
}

pub fn edge_navigation(
    ui: &mut Ui,
    root: Rect,
    available: [bool; 2],
    labels: [&str; 2],
    reserved_bottom: f32,
    style: EdgeNavigationStyle,
    mut paint_icon: impl FnMut(&Ui, EdgeDirection, Pos2, f32, Color32),
) -> Option<EdgeDirection> {
    if root.width() < 260.0 || root.height() < style.header_inset + style.bottom_inset + 40.0 {
        return None;
    }
    let mut action = None;
    let width = edge_side_width(root, style);
    let zones = edge_navigation_zones(root, style);
    for (index, direction) in [EdgeDirection::Previous, EdgeDirection::Next]
        .into_iter()
        .enumerate()
    {
        let source = zones[index];
        let bounds = Rect::from_min_max(
            source.min,
            pos2(
                source.right(),
                (root.bottom() - reserved_bottom).min(source.bottom()),
            ),
        );
        if !available[index] || !bounds.is_positive() {
            continue;
        }
        let response = ui
            .interact(
                bounds,
                ui.make_persistent_id(("tzaim-edge-nav", direction)),
                Sense::click(),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        response.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), labels[index]));
        let keyboard = response.has_focus()
            && ui.input(|i| i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Space));
        let active = response.hovered() || response.has_focus();
        let alpha = ui.ctx().animate_bool_with_time(
            ui.make_persistent_id(("tzaim-edge-nav-alpha", direction)),
            active,
            style.fade_seconds,
        );
        if alpha > 0.001 {
            let shade_rect = edge_shade_rect(root, direction, width, style);
            ui.painter()
                .with_clip_rect(root)
                .add(egui::Shape::mesh(edge_shade_mesh(
                    shade_rect, direction, alpha, style,
                )));
            let inset = (width * 0.5).min(24.0);
            let x = if direction == EdgeDirection::Previous {
                root.left() + style.edge_inset + inset
            } else {
                root.right() - style.edge_inset - inset
            };
            paint_icon(
                ui,
                direction,
                pos2(x, bounds.center().y),
                30.0,
                Color32::from_gray(240).gamma_multiply(alpha),
            );
        }
        if ui.is_enabled() && (response.clicked() || keyboard) {
            action = Some(direction);
        }
    }
    action
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root(w: f32, h: f32) -> Rect {
        Rect::from_min_size(Pos2::ZERO, egui::vec2(w, h))
    }

    #[test]
    fn side_regions_leave_a_positive_center_and_avoid_caption() {
        let style = EdgeNavigationStyle::default();
        for rect in [root(420.0, 300.0), root(960.0, 640.0), root(1800.0, 1000.0)] {
            let [left, right] = edge_navigation_zones(rect, style);
            assert!(left.right() < right.left());
            assert!(left.top() >= rect.top() + style.header_inset);
            assert!(right.bottom() <= rect.bottom() - style.bottom_inset);
            assert!(edge_navigation_center(rect, style).is_positive());
        }
    }

    #[test]
    fn compact_wide_window_retains_side_hit_targets() {
        let style = EdgeNavigationStyle {
            compact_wide_layout: true,
            ..Default::default()
        };
        for rect in [
            root(900.0, 300.0),
            root(1440.0, 600.0),
            root(1920.0, 1080.0),
        ] {
            assert!((44.0..=84.0).contains(&edge_side_width(rect, style)));
        }
    }

    #[test]
    fn elliptical_shade_has_invisible_inner_and_vertical_edges() {
        let style = EdgeNavigationStyle::default();
        let rect = root(900.0, 600.0);
        for direction in [EdgeDirection::Previous, EdgeDirection::Next] {
            let visual = edge_shade_rect(rect, direction, edge_side_width(rect, style), style);
            let mesh = edge_shade_mesh(visual, direction, 1.0, style);
            let outer_col = if direction == EdgeDirection::Previous {
                0
            } else {
                X_STEPS
            };
            let inner_col = X_STEPS - outer_col;
            let row_width = X_STEPS + 1;
            assert_eq!(mesh.vertices[outer_col].color.a(), 0);
            assert_eq!(mesh.vertices[Y_STEPS * row_width + outer_col].color.a(), 0);
            assert_eq!(
                mesh.vertices[(Y_STEPS / 2) * row_width + inner_col]
                    .color
                    .a(),
                0
            );
            assert!(
                mesh.vertices[(Y_STEPS / 2) * row_width + outer_col]
                    .color
                    .a()
                    > 0
            );
            assert_eq!(mesh.indices.len(), X_STEPS * Y_STEPS * 6);
            assert!(
                edge_shade_mesh(visual, direction, 0.0, style)
                    .vertices
                    .iter()
                    .all(|v| v.color.a() == 0)
            );
        }
    }
}
