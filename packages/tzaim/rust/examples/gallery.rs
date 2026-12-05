use egui::{Color32, Id, Painter, Pos2, Stroke};
use tzaim_ui::{Segment, SegmentedControl};

fn ring(painter: &Painter, center: Pos2, size: f32, ink: Color32) {
    painter.circle_stroke(center, size * 0.3, Stroke::new(1.5, ink));
}

fn grid(painter: &Painter, center: Pos2, size: f32, ink: Color32) {
    for x in [-0.2, 0.2] {
        for y in [-0.2, 0.2] {
            painter.circle_filled(center + egui::vec2(x, y) * size, size * 0.10, ink);
        }
    }
}

fn gallery() -> impl FnMut(&mut egui::Ui, &mut eframe::Frame) {
    let mut selected = 0;
    let mut second = 1;
    let mut reduced = false;
    let mut dark = true;
    let mut scenic_night = false;
    let mut value = 0.45;
    let mut enabled = true;
    let mut text = String::from("Native text / 한글");
    let mut expanded = true;
    move |ui, _| {
        ui.ctx().set_visuals(if dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        });
        ui.heading("Tzaim / 짜임");
        ui.label("Glass selection · 110 ms · native Rust");
        ui.label("Paper material / 종이 질감");
        let (paper_rect, _) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), 92.0), egui::Sense::hover());
        let paper = tzaim_ui::materials::paper::texture(ui.ctx());
        let period = tzaim_ui::materials::paper::PERIOD;
        ui.painter().image(
            paper.id(),
            paper_rect,
            egui::Rect::from_min_max(
                egui::Pos2::ZERO,
                egui::pos2(paper_rect.width() / period, paper_rect.height() / period),
            ),
            Color32::from_rgb(248, 242, 229),
        );
        tzaim_ui::components::chrome_controls::theme_toggle(ui, &mut dark, "Appearance");
        ui.checkbox(&mut reduced, "Reduced motion");
        ui.label("Experimental scenic switch (preview state only)");
        ui.scope(|ui| {
            if reduced {
                ui.style_mut().animation_time = 0.0;
            }
            tzaim_ui::components::day_night::day_night_specimen(
                ui,
                &mut scenic_night,
                "Scenic night preview",
            );
        });
        ui.add_space(20.0);
        let items = [
            Segment::new("all", "All").icon(grid),
            Segment::new("images", "Images and artwork").icon(ring),
            Segment::new("video", "Video").icon(grid),
            Segment::new("music", "Music").icon(ring).disabled(true),
        ];
        let mut control = SegmentedControl::new(Id::unique("filter"), "Filter", &items);
        control.reduced_motion = reduced;
        if control.show(ui, &mut selected).overflow {
            ui.label("Not enough space for filter choices");
        }
        ui.label(format!("Selected: {}", items[selected].label));
        ui.add_space(24.0);
        let items = [
            Segment::new("all", "전체").icon(grid),
            Segment::new("recent", "최근에 열어본 파일").icon(ring),
            Segment::new("fav", "즐겨찾기").icon(grid),
        ];
        let mut control = SegmentedControl::new(Id::unique("second"), "File history", &items);
        control.reduced_motion = reduced;
        if control.show(ui, &mut second).overflow {
            ui.label("Not enough space for history choices");
        }
        ui.label(format!("Selected: {}", items[second].label));
        ui.label("Tab to a choice; arrows move selection, Space/Enter activate.");
        ui.separator();
        ui.label("Original dark optical controls");
        ui.scope(|ui| {
            use tzaim_ui::components::controls as c;
            c::settings_style(ui);
            c::glass_text_field(ui, &mut text, "sample", "Name", 300.0, 1, 68.0);
            ui.horizontal(|ui| {
                if c::glass_button(ui, "Reset", true) {
                    value = 0.45;
                }
                c::glass_button(ui, "Disabled", false);
                c::icon_action(ui, "icon", "Ring", |ui, center, size, ink, _| {
                    ring(ui.painter(), center, size, ink)
                });
            });
            c::setting_slider(ui, &mut value, 0.0..=1.0, "Intensity", "");
            c::setting_switch(ui, &mut enabled, "Enabled");
            if c::setting_selector(ui, 220.0, "Selection", |ui, center, size, ink, _| {
                ring(ui.painter(), center, size, ink)
            }) {
                expanded = !expanded;
            }
            if expanded {
                c::setting_choice(ui, "Selected option", true);
                c::setting_choice(ui, "Other option", false);
            }
            let (rect, _) = ui
                .allocate_exact_size(egui::vec2(ui.available_width(), 46.0), egui::Sense::hover());
            tzaim_ui::materials::paint_listening_glass(ui.painter(), rect, 12.0);
            tzaim_ui::materials::paint_glass_search(ui.painter(), rect.shrink(9.0), 0.3, 1.0);
        });
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([680.0, 740.0]),
        ..Default::default()
    };
    eframe::run_ui_native("Tzaim / playground", options, gallery())
}

#[cfg(target_arch = "wasm32")]
struct WebGallery<F>(F);

#[cfg(target_arch = "wasm32")]
impl<F: FnMut(&mut egui::Ui, &mut eframe::Frame)> eframe::App for WebGallery<F> {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        egui::ScrollArea::vertical().show(ui, |ui| (self.0)(ui, frame));
    }
}

#[cfg(target_arch = "wasm32")]
fn main() {
    use eframe::wasm_bindgen::JsCast as _;
    use eframe::web_sys;

    wasm_bindgen_futures::spawn_local(async {
        let document = web_sys::window().unwrap().document().unwrap();
        let canvas = document
            .get_element_by_id("tzaim_canvas")
            .unwrap()
            .dyn_into::<web_sys::HtmlCanvasElement>()
            .unwrap();
        let result = eframe::WebRunner::new()
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(|_| Ok(Box::new(WebGallery(gallery())))),
            )
            .await;
        if let Some(status) = document.get_element_by_id("status") {
            match result {
                Ok(()) => {
                    status.set_text_content(Some("Ready"));
                    let _ = status.set_attribute("hidden", "");
                }
                Err(error) => {
                    status.set_text_content(Some(&format!("WebGL startup failed: {error:?}")));
                }
            }
        }
    });
}
