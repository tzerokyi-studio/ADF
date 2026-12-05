use egui::{Color32, Context, Id, Rect, Sense, Stroke, Ui, Vec2, pos2, vec2};

#[derive(Clone, Copy, Debug)]
pub struct OverlayGeometry {
    pub canvas: Rect,
    pub header_inset: f32,
    pub horizontal_margin: f32,
    pub vertical_margin: f32,
    pub max_size: Vec2,
}

impl OverlayGeometry {
    pub fn new(canvas: Rect) -> Self {
        Self {
            canvas,
            header_inset: 0.0,
            horizontal_margin: 22.0,
            vertical_margin: 34.0,
            max_size: vec2(660.0, 660.0),
        }
    }

    pub fn client_rect(self) -> Rect {
        let top = (self.canvas.top() + self.header_inset.max(0.0)).min(self.canvas.bottom());
        Rect::from_min_max(pos2(self.canvas.left(), top), self.canvas.max)
    }

    pub fn panel_rect(self) -> Rect {
        let client = self.client_rect();
        let width = (client.width() - 2.0 * self.horizontal_margin.max(0.0))
            .min(self.max_size.x)
            .max(1.0)
            .min(client.width().max(1.0));
        let height = (client.height() - 2.0 * self.vertical_margin.max(0.0))
            .min(self.max_size.y)
            .max(1.0)
            .min(client.height().max(1.0));
        Rect::from_center_size(client.center(), vec2(width, height))
    }
}

pub struct OverlayResponse<R> {
    pub dismissed: bool,
    pub inner: R,
    pub panel_rect: Rect,
}

pub fn dismissible_overlay<R>(
    ctx: &Context,
    id: Id,
    geometry: OverlayGeometry,
    content: impl FnOnce(&mut Ui) -> R,
) -> OverlayResponse<R> {
    let client = geometry.client_rect();
    let panel = geometry.panel_rect();
    let area = egui::Area::new(id)
        .order(egui::Order::Foreground)
        .fixed_pos(client.min)
        .show(ctx, |ui| {
            ui.set_min_size(client.size());
            ui.painter()
                .rect_filled(client, 0.0, Color32::from_black_alpha(166));
            let background = ui.interact(
                client,
                ui.make_persistent_id("overlay-scrim"),
                Sense::click(),
            );
            let dismissed_outside = background.clicked()
                && background
                    .interact_pointer_pos()
                    .is_some_and(|pos| !panel.contains(pos));
            let inner = ui
                .scope_builder(egui::UiBuilder::new().max_rect(panel), |ui| {
                    egui::Frame::new()
                        .fill(Color32::from_rgb(26, 29, 35))
                        .stroke(Stroke::new(1.0, Color32::from_white_alpha(34)))
                        .corner_radius(12)
                        .inner_margin(egui::Margin::same(16))
                        .show(ui, content)
                        .inner
                })
                .inner;
            let escaped = ui.input(|input| input.key_pressed(egui::Key::Escape));
            (dismissed_outside || escaped, inner)
        });
    OverlayResponse {
        dismissed: area.inner.0,
        inner: area.inner.1,
        panel_rect: panel,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(w: f32, h: f32) -> Rect {
        Rect::from_min_size(egui::Pos2::ZERO, vec2(w, h))
    }

    #[test]
    fn titlebar_never_enters_scrim_hit_area() {
        let cfg = OverlayGeometry {
            canvas: rect(420.0, 300.0),
            header_inset: 48.0,
            ..OverlayGeometry::new(rect(420.0, 300.0))
        };
        assert_eq!(cfg.client_rect().top(), 48.0);
        assert!(cfg.panel_rect().top() >= 48.0);
        assert!(cfg.client_rect().contains(cfg.panel_rect().min));
        assert!(cfg.client_rect().contains(cfg.panel_rect().max));
    }

    #[test]
    fn original_metadata_placement_is_preserved_without_a_caption_inset() {
        let cfg = OverlayGeometry::new(rect(420.0, 300.0));
        let panel = cfg.panel_rect();
        assert_eq!(panel.size(), vec2(376.0, 232.0));
        assert!(panel.width() >= 300.0 && panel.height() >= 200.0);
    }

    #[test]
    fn huge_content_does_not_push_panel_outside_client() {
        let canvas = rect(320.0, 180.0);
        let cfg = OverlayGeometry {
            canvas,
            header_inset: 38.0,
            max_size: vec2(900.0, 900.0),
            ..OverlayGeometry::new(canvas)
        };
        let panel = cfg.panel_rect();
        assert!(cfg.client_rect().contains(panel.min));
        assert!(cfg.client_rect().contains(panel.max));
        assert!(panel.is_positive());
    }

    #[test]
    fn headless_overlay_closure_runs_once() {
        let context = Context::default();
        let mut calls = 0;
        let mut output = context.run_ui(egui::RawInput::default(), |ui| {
            let geometry = OverlayGeometry::new(rect(420.0, 300.0));
            let response =
                dismissible_overlay(ui.ctx(), Id::unique("gallery-modal"), geometry, |ui| {
                    calls += 1;
                    ui.label("Overlay content");
                });
            assert!(!response.dismissed);
        });
        assert_eq!(calls, 1);
        assert!(!output.shapes.is_empty());
        output.textures_delta.clear();
    }
}
