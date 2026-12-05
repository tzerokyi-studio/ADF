use eframe::{
    egui::{self, Order},
    egui_glow::CallbackFn,
    glow::{self, HasContext},
};
use std::sync::Arc;

pub use crate::ROOT_RADIUS;
const BODY: &str = include_str!("../../shaders/window_frame.glsl");

pub struct CornerMask {
    gl: Arc<glow::Context>,
    program: glow::Program,
    vao: glow::VertexArray,
    center: glow::UniformLocation,
    radius: glow::UniformLocation,
    frame: glow::UniformLocation,
    scale: glow::UniformLocation,
    mode: glow::UniformLocation,
    radius_pt: f32,
}

impl CornerMask {
    pub fn install(cc: &eframe::CreationContext<'_>) -> Option<Arc<Self>> {
        Self::install_with_radius(cc, ROOT_RADIUS)
    }

    pub fn install_with_radius(
        cc: &eframe::CreationContext<'_>,
        radius_pt: f32,
    ) -> Option<Arc<Self>> {
        if !radius_pt.is_finite() || radius_pt <= 0.0 {
            return None;
        }
        let gl = cc.gl.as_ref()?.clone();
        let version = unsafe { gl.get_parameter_string(glow::VERSION) };
        let header = if version.contains("OpenGL ES") {
            "#version 300 es\nprecision highp float;\n"
        } else {
            "#version 330 core\n"
        };
        let vertex = format!(
            "{header}void main() {{\n\
               vec2 xy = gl_VertexID == 0 ? vec2(-1.0,-1.0) :\n\
                         gl_VertexID == 1 ? vec2(3.0,-1.0) : vec2(-1.0,3.0);\n\
               gl_Position = vec4(xy,0.0,1.0);\n}}"
        );
        let fragment = format!("{header}{BODY}");
        let (program, vao, center, radius, frame, scale, mode) = unsafe {
            let vert = compile(&gl, glow::VERTEX_SHADER, &vertex)?;
            let frag = match compile(&gl, glow::FRAGMENT_SHADER, &fragment) {
                Some(s) => s,
                None => {
                    gl.delete_shader(vert);
                    return None;
                }
            };
            let program = match gl.create_program() {
                Ok(p) => p,
                Err(_) => {
                    gl.delete_shader(vert);
                    gl.delete_shader(frag);
                    return None;
                }
            };
            gl.attach_shader(program, vert);
            gl.attach_shader(program, frag);
            gl.link_program(program);
            gl.detach_shader(program, vert);
            gl.detach_shader(program, frag);
            gl.delete_shader(vert);
            gl.delete_shader(frag);
            if !gl.get_program_link_status(program) {
                eprintln!("tzaim-window: window frame GLSL linking failed");
                gl.delete_program(program);
                return None;
            }
            let uniforms = (
                gl.get_uniform_location(program, "u_center"),
                gl.get_uniform_location(program, "u_radius"),
                gl.get_uniform_location(program, "u_frame"),
                gl.get_uniform_location(program, "u_scale"),
                gl.get_uniform_location(program, "u_mode"),
            );
            let vao = gl.create_vertex_array().ok();
            match (uniforms, vao) {
                ((Some(c), Some(r), Some(f), Some(s), Some(m)), Some(v)) => {
                    (program, v, c, r, f, s, m)
                }
                (_, vao) => {
                    if let Some(vao) = vao {
                        gl.delete_vertex_array(vao);
                    }
                    gl.delete_program(program);
                    return None;
                }
            }
        };
        Some(Arc::new(Self {
            gl,
            program,
            vao,
            center,
            radius,
            frame,
            scale,
            mode,
            radius_pt,
        }))
    }

    pub fn clip_root(self: &Arc<Self>, ui: &egui::Ui, root: egui::Rect) {
        let ctx = ui.ctx();
        let square = ctx.input(|i| {
            let v = i.viewport();
            v.maximized.unwrap_or(false) || v.fullscreen.unwrap_or(false)
        });
        if square || root.width() <= self.radius_pt * 2.0 || root.height() <= self.radius_pt * 2.0 {
            return;
        }
        let mask = Arc::clone(self);
        egui::Area::new(ui.make_persistent_id("tzaim.final-frame-alpha-mask"))
            .order(Order::Tooltip)
            .interactable(false)
            .movable(false)
            .fixed_pos(root.min)
            .show(ctx, |ui| {
                ui.set_min_size(root.size());
                let callback = CallbackFn::new(move |info, painter| {
                    mask.apply(info, painter);
                });
                ui.painter().add(egui::Shape::Callback(egui::PaintCallback {
                    rect: root,
                    callback: Arc::new(callback),
                }));
            });
    }

    fn apply(&self, info: egui::PaintCallbackInfo, painter: &eframe::egui_glow::Painter) {
        let [width, height] = info.screen_size_px;
        let w = width as i32;
        let h = height as i32;
        if w <= 0 || h <= 0 {
            return;
        }
        let radius = physical_radius(self.radius_pt, info.pixels_per_point, w, h);
        let r = radius.ceil() as i32;
        if r <= 0 {
            return;
        }
        let gl = painter.gl();
        unsafe {
            gl.use_program(Some(self.program));
            gl.bind_vertex_array(Some(self.vao));
            gl.enable(glow::BLEND);
            gl.blend_equation_separate(glow::FUNC_ADD, glow::FUNC_ADD);
            gl.color_mask(true, true, true, true);
            gl.enable(glow::SCISSOR_TEST);
            gl.viewport(0, 0, w, h);
            gl.uniform_1_f32(Some(&self.radius), radius);
            gl.uniform_2_f32(Some(&self.frame), w as f32, h as f32);
            gl.uniform_1_f32(Some(&self.scale), info.pixels_per_point);

            gl.uniform_1_i32(Some(&self.mode), 1);
            gl.blend_func_separate(
                glow::ONE,
                glow::ONE_MINUS_SRC_ALPHA,
                glow::ONE,
                glow::ONE_MINUS_SRC_ALPHA,
            );
            for (x, y, sw, sh) in rim_rects(w, h, r, info.pixels_per_point) {
                gl.scissor(x, y, sw, sh);
                gl.draw_arrays(glow::TRIANGLES, 0, 3);
            }

            gl.uniform_1_i32(Some(&self.mode), 0);
            gl.blend_func_separate(glow::ZERO, glow::SRC_ALPHA, glow::ZERO, glow::SRC_ALPHA);
            for (x, y, _, _) in corner_rects(w, h, r) {
                gl.scissor(x, y, r, r);
                let cx = if x == 0 { radius } else { w as f32 - radius };
                let cy = if y == 0 { radius } else { h as f32 - radius };
                gl.uniform_2_f32(Some(&self.center), cx, cy);
                gl.draw_arrays(glow::TRIANGLES, 0, 3);
            }

            gl.bind_vertex_array(None);
            gl.use_program(None);
        }
    }
}

impl Drop for CornerMask {
    fn drop(&mut self) {
        unsafe {
            self.gl.delete_program(self.program);
            self.gl.delete_vertex_array(self.vao);
        }
    }
}

unsafe fn compile(gl: &glow::Context, kind: u32, source: &str) -> Option<glow::Shader> {
    unsafe {
        let shader = gl.create_shader(kind).ok()?;
        gl.shader_source(shader, source);
        gl.compile_shader(shader);
        if gl.get_shader_compile_status(shader) {
            Some(shader)
        } else {
            eprintln!(
                "tzaim-window: window frame shader compilation failed: {}",
                gl.get_shader_info_log(shader)
            );
            gl.delete_shader(shader);
            None
        }
    }
}

fn physical_radius(radius_pt: f32, pixels_per_point: f32, w: i32, h: i32) -> f32 {
    (radius_pt * pixels_per_point)
        .min(w.min(h) as f32 * 0.5)
        .max(0.0)
}

fn corner_rects(w: i32, h: i32, r: i32) -> [(i32, i32, i32, i32); 4] {
    [
        (0, 0, r, r),
        (w - r, 0, r, r),
        (0, h - r, r, r),
        (w - r, h - r, r, r),
    ]
}

fn rim_rects(w: i32, h: i32, r: i32, scale: f32) -> [(i32, i32, i32, i32); 8] {
    let edge = ((2.5 * scale).ceil() as i32).clamp(1, r);
    [
        (0, 0, r, r),
        (w - r, 0, r, r),
        (0, h - r, r, r),
        (w - r, h - r, r, r),
        (r, 0, w - 2 * r, edge),
        (r, h - edge, w - 2 * r, edge),
        (0, r, edge, h - 2 * r),
        (w - edge, r, edge, h - 2 * r),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn framebuffer_corner_and_rim_rects_are_bounded() {
        for (w, h, r) in [(420, 300, 15), (960, 640, 30), (2560, 1440, 40)] {
            for (x, y, sw, sh) in corner_rects(w, h, r) {
                assert!(x >= 0 && y >= 0 && x + r <= w && y + r <= h);
                assert_eq!((sw, sh), (r, r));
            }
            for (x, y, bw, bh) in rim_rects(w, h, r, r as f32 / 15.0) {
                assert!(x >= 0 && y >= 0 && bw > 0 && bh > 0);
                assert!(x + bw <= w && y + bh <= h);
            }
        }
    }

    #[test]
    fn fractional_dpi_radius_remains_subpixel_precise() {
        assert_eq!(physical_radius(ROOT_RADIUS, 1.0, 640, 400), 15.0);
        assert_eq!(physical_radius(ROOT_RADIUS, 1.25, 640, 400), 18.75);
        assert_eq!(physical_radius(ROOT_RADIUS, 1.5, 640, 400), 22.5);
        assert_eq!(physical_radius(ROOT_RADIUS, 2.0, 640, 400), 30.0);
        assert_eq!(physical_radius(ROOT_RADIUS, 2.0, 26, 20), 10.0);
    }

    #[test]
    fn rim_width_tracks_logical_points_at_fractional_dpi() {
        let cases = [(1.0, 3), (1.25, 4), (1.5, 4), (2.0, 5)];
        for (scale, expected_px) in cases {
            let r = (15.0_f32 * scale).ceil() as i32;
            let rects = rim_rects(960, 640, r, scale);
            assert_eq!(rects[4].3, expected_px);
            assert_eq!(rects[6].2, expected_px);
            assert!(rects[4].3 < (12.0 * scale) as i32);
        }
    }

    #[test]
    fn shader_is_one_canonical_implementation_and_samples_actual_pixel_area() {
        assert!(BODY.contains("sd_rounded_frame"));
        assert!(BODY.contains("covered * (1.0 / 64.0)"));
        assert!(BODY.contains("u_mode == 0"));
        assert!(BODY.contains("premultiplied"));
        assert!(BODY.contains("float dark_a"));
        assert!(BODY.contains("float light_a"));
        assert!(BODY.contains("depth_pt"));
        assert!(BODY.contains("u_scale"));
        assert!(!BODY.contains("float lens"));
    }
}
