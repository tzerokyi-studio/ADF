use egui::{Color32, Rect, Sense, vec2};
use tzaim_ui::{Theme, components::flat, materials::skeuomorphic as m};

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([780.0, 580.0])
            .with_min_inner_size([520.0, 420.0]),
        ..Default::default()
    };
    let mut value = 0.5_f32;
    eframe::run_ui_native("Tzaim / Tactile material study", options, move |ui, _| {
        ui.ctx().set_visuals(egui::Visuals::dark());
        ui.heading("Tactile materials");
        ui.label("Native material samples · static light / moving index");
        let width = ui.available_width().max(1.0);
        let (panel, _) = ui.allocate_exact_size(vec2(width, 280.0), Sense::hover());
        let ctx = ui.ctx();
        let p = ui.painter();
        m::paint_brushed_panel(ctx, p, panel, Color32::from_rgb(177, 175, 164));
        let inner = panel.shrink(18.0);
        let rail_w = (inner.width() * 0.30).min(180.0);
        let screen = Rect::from_min_max(
            inner.min,
            egui::pos2(inner.right() - rail_w, inner.bottom()),
        );
        let glass = m::paint_recess(p, screen);
        p.text(
            glass.center(),
            egui::Align2::CENTER_CENTER,
            "NO SIGNAL",
            egui::FontId::monospace(16.0),
            Color32::from_gray(160),
        );
        let rail = Rect::from_min_max(egui::pos2(screen.right(), inner.top()), inner.max);
        let dial_size = (rail.width() * 0.80).min(132.0);
        let dial = Rect::from_center_size(
            egui::pos2(rail.center().x, rail.top() + 75.0),
            vec2(dial_size, dial_size),
        );
        m::paint_dial(ctx, p, dial, value);
        p.text(
            egui::pos2(rail.center().x, rail.top() + 153.0),
            egui::Align2::CENTER_CENTER,
            "LEVEL",
            egui::FontId::monospace(12.0),
            Color32::from_gray(30),
        );
        for row in 0..9 {
            let y = rail.bottom() - 62.0 + row as f32 * 5.0;
            p.line_segment(
                [
                    egui::pos2(rail.left() + 14.0, y),
                    egui::pos2(rail.right() - 10.0, y),
                ],
                egui::Stroke::new(2.0, Color32::from_gray(43)),
            );
        }
        ui.add_space(12.0);
        flat::slider(
            ui,
            &mut value,
            0.0..=1.0,
            None,
            "Specimen index",
            Theme::dark(),
        );
        ui.label("The dial is a paint-only specimen; the slider owns input.");
    })
}
