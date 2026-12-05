use tzaim_ui::{Segment, SegmentedControl};
fn main() -> Result<(), String> {
    let mut selected=0;
    let mut text=String::from("Tzaim / 짜임");
    let mut value=0.5;
    let mut animate=false;
    tzaim_render::desktop::run_cpu("Tzaim Render — CPU pilot",move |ui| {
        egui::CentralPanel::default().show_inside(ui,|ui| {
            ui.heading("Tzaim Render / 짜임");
            ui.label("CPU • native bitmap • no OpenGL");
            let segments=[Segment::new("all","전체"),Segment::new("image","Images"),Segment::new("video","Video")];
            SegmentedControl::new(egui::Id::unique("cpu-filter"),"Filter",&segments).show(ui,&mut selected);
            ui.text_edit_singleline(&mut text);
            ui.add(egui::Slider::new(&mut value,0.0..=1.0));
            ui.checkbox(&mut animate,"Animation");
            if animate {
                let t=ui.input(|i|i.time) as f32;
                value=(t.sin()+1.0)*0.5;
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(16));
            }
            ui.add(egui::ProgressBar::new(value));
        });
    })
}
