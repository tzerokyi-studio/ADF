use eframe::egui;
use tzaim_window::{chrome, glow::CornerMask};
fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([640.0, 400.0])
            .with_min_inner_size([320.0, 200.0])
            .with_decorations(false)
            .with_transparent(true),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    eframe::run_native(
        "Tzaim window",
        options,
        Box::new(|cc| {
            #[allow(unused_mut)]
            let mut demo = Demo {
                mask: CornerMask::install(cc),
                files: tzaim_window::file_drop::FileDrop::default(),
                last_drop: Vec::new(),
            };
            #[cfg(all(target_os = "linux", feature = "wayland-drop"))]
            unsafe {
                if let Err(error) = demo.files.attach_wayland(cc) {
                    eprintln!("{error}");
                }
            }
            Ok(Box::new(demo))
        }),
    )
}
struct Demo {
    mask: Option<std::sync::Arc<CornerMask>>,
    files: tzaim_window::file_drop::FileDrop,
    last_drop: Vec<std::path::PathBuf>,
}
impl eframe::App for Demo {
    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        self.files.detach();
    }
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0; 4]
    }
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let root = ui.max_rect();
        let drop = self.files.take(ui.ctx());
        if !drop.paths.is_empty() {
            self.last_drop = drop.paths;
        }
        ui.painter()
            .rect_filled(root, 0.0, egui::Color32::from_rgb(24, 29, 35));
        let header = egui::Rect::from_min_max(
            root.min + egui::vec2(10.0, 10.0),
            egui::pos2(root.right() - 100.0, root.top() + 40.0),
        );
        if chrome::title_drag(ui, &[header], true) == chrome::TitleAction::DoublePress {
            let (max, full) = ui.input(|i| {
                (
                    i.viewport().maximized.unwrap_or(false),
                    i.viewport().fullscreen.unwrap_or(false),
                )
            });
            ui.ctx()
                .send_viewport_cmd(chrome::restore_or_maximize(max, full));
        }
        ui.painter().text(
            header.left_center(),
            egui::Align2::LEFT_CENTER,
            "Tzaim native window",
            egui::FontId::proportional(15.0),
            egui::Color32::WHITE,
        );
        let close = egui::Rect::from_min_size(
            egui::pos2(root.right() - 80.0, root.top() + 10.0),
            egui::vec2(60.0, 28.0),
        );
        if ui.put(close, egui::Button::new("Close")).clicked() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
        ui.painter().text(
            root.center(),
            egui::Align2::CENTER_CENTER,
            format!("Drop files ({})", self.last_drop.len()),
            egui::FontId::proportional(16.0),
            if drop.hovering {
                egui::Color32::WHITE
            } else {
                egui::Color32::GRAY
            },
        );
        chrome::resize_edges(
            ui,
            root,
            chrome::RESIZE_EDGE,
            !chrome::fills_screen(ui.ctx()),
        );
        if let Some(mask) = &self.mask {
            mask.clip_root(ui, root);
        }
    }
}
