use eframe::{
    egui,
    egui_glow::CallbackFn,
    glow::{self, HasContext},
};
use std::sync::{Arc, Mutex};

const BODY: &str = include_str!("../../shaders/glass_header.glsl");
const HEIGHT_PT: f32 = 54.0;
const SOURCE_OVERFLOW_PT: f32 = 28.0;
const DOWNSAMPLE: i32 = 3;

struct Buffers {
    capture: glow::NativeTexture,
    reduced: glow::NativeTexture,
    fbo: glow::NativeFramebuffer,
    w: i32,
    source_h: i32,
    small_w: i32,
    small_h: i32,
}

pub struct Glass {
    gl: Arc<glow::Context>,
    program: glow::Program,
    vao: glow::VertexArray,
    texture: glow::UniformLocation,
    mode: glow::UniformLocation,
    source_size: glow::UniformLocation,
    screen_size: glow::UniformLocation,
    capture_height: glow::UniformLocation,
    header_height: glow::UniformLocation,
    strength: glow::UniformLocation,
    buffers: Mutex<Option<Buffers>>,
}

impl Glass {
    pub fn install(cc: &eframe::CreationContext<'_>) -> Option<Arc<Self>> {
        let gl = cc.gl.as_ref()?.clone();
        let version = unsafe { gl.get_parameter_string(glow::VERSION) };
        let header = if version.contains("OpenGL ES") {
            "#version 300 es\nprecision highp float;\n"
        } else {
            "#version 330 core\n"
        };
        let vertex = format!(
            "{header}out vec2 v_uv;\n\
             void main() {{\n\
             vec2 xy = gl_VertexID == 0 ? vec2(-1.0,-1.0) :\n\
                       gl_VertexID == 1 ? vec2(3.0,-1.0) : vec2(-1.0,3.0);\n\
             v_uv = xy * 0.5 + 0.5;\n\
             gl_Position = vec4(xy, 0.0, 1.0);\n\
             }}"
        );
        let fragment = format!("{header}{BODY}");
        let (
            program,
            vao,
            texture,
            mode,
            source_size,
            screen_size,
            capture_height,
            header_height,
            strength,
        ) = unsafe {
            let vert = compile(&gl, glow::VERTEX_SHADER, &vertex)?;
            let frag = match compile(&gl, glow::FRAGMENT_SHADER, &fragment) {
                Some(value) => value,
                None => {
                    gl.delete_shader(vert);
                    return None;
                }
            };
            let program = match gl.create_program() {
                Ok(value) => value,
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
                eprintln!(
                    "tzaim-window: glass shader link: {}",
                    gl.get_program_info_log(program)
                );
                gl.delete_program(program);
                return None;
            }
            let uniforms = (
                gl.get_uniform_location(program, "u_texture"),
                gl.get_uniform_location(program, "u_mode"),
                gl.get_uniform_location(program, "u_source_size"),
                gl.get_uniform_location(program, "u_screen_size"),
                gl.get_uniform_location(program, "u_capture_height"),
                gl.get_uniform_location(program, "u_header_height"),
                gl.get_uniform_location(program, "u_strength"),
            );
            match (gl.create_vertex_array(), uniforms) {
                (
                    Ok(vao),
                    (
                        Some(texture),
                        Some(mode),
                        Some(source_size),
                        Some(screen_size),
                        Some(capture_height),
                        Some(header_height),
                        Some(strength),
                    ),
                ) => (
                    program,
                    vao,
                    texture,
                    mode,
                    source_size,
                    screen_size,
                    capture_height,
                    header_height,
                    strength,
                ),
                (vao, _) => {
                    if let Ok(vao) = vao {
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
            texture,
            mode,
            source_size,
            screen_size,
            capture_height,
            header_height,
            strength,
            buffers: Mutex::new(None),
        }))
    }

    pub fn paint(self: &Arc<Self>, ui: &egui::Ui, root: egui::Rect, opacity: f32) {
        let glass = Arc::clone(self);
        let callback = CallbackFn::new(move |info, painter| {
            if let Err(error) = glass.apply(info, painter, opacity) {
                eprintln!("tzaim-window: glass pilot skipped frame: {error}");
            }
        });
        ui.painter().add(egui::PaintCallback {
            rect: root,
            callback: Arc::new(callback),
        });
    }

    fn apply(
        &self,
        info: egui::PaintCallbackInfo,
        painter: &eframe::egui_glow::Painter,
        opacity: f32,
    ) -> Result<(), String> {
        let [width, height] = info.screen_size_px;
        let (w, h) = (width as i32, height as i32);
        let scale = info.pixels_per_point;
        let header_h = ((HEIGHT_PT * scale).round() as i32).min(h);
        let source_h = (((HEIGHT_PT + SOURCE_OVERFLOW_PT) * scale).round() as i32).min(h);
        if w < 2 || h < 2 || source_h < 2 || header_h < 1 || opacity <= 0.001 {
            return Ok(());
        }
        let gl = painter.gl();
        let mut guard = self.buffers.lock().map_err(|_| "glass GPU resource lock")?;
        let old_draw = unsafe { gl.get_parameter_i32(glow::DRAW_FRAMEBUFFER_BINDING) };
        let old_read = unsafe { gl.get_parameter_i32(glow::READ_FRAMEBUFFER_BINDING) };
        if guard
            .as_ref()
            .is_none_or(|b| b.w != w || b.source_h != source_h)
        {
            if let Some(old) = guard.take() {
                unsafe { release_buffers(gl, old) };
            }
            let created = unsafe { create_buffers(gl, w, source_h) };
            unsafe {
                gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, native_fbo(old_draw));
                gl.bind_framebuffer(glow::READ_FRAMEBUFFER, native_fbo(old_read));
            }
            *guard = Some(created?);
        }
        let b = guard.as_ref().expect("glass buffers initialized");
        unsafe {
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(b.capture));
            gl.bind_framebuffer(glow::READ_FRAMEBUFFER, native_fbo(old_draw));
            gl.copy_tex_sub_image_2d(glow::TEXTURE_2D, 0, 0, 0, 0, h - source_h, w, source_h);

            gl.disable(glow::SCISSOR_TEST);
            gl.disable(glow::BLEND);
            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(b.fbo));
            gl.viewport(0, 0, b.small_w, b.small_h);
            gl.use_program(Some(self.program));
            gl.bind_vertex_array(Some(self.vao));
            gl.uniform_1_i32(Some(&self.texture), 0);
            gl.uniform_1_i32(Some(&self.mode), 0);
            gl.uniform_2_f32(Some(&self.source_size), w as f32, source_h as f32);
            gl.draw_arrays(glow::TRIANGLES, 0, 3);

            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, native_fbo(old_draw));
            gl.bind_framebuffer(glow::READ_FRAMEBUFFER, native_fbo(old_read));
            gl.viewport(0, 0, w, h);
            gl.enable(glow::BLEND);
            gl.blend_equation_separate(glow::FUNC_ADD, glow::FUNC_ADD);
            gl.blend_func_separate(
                glow::ONE,
                glow::ONE_MINUS_SRC_ALPHA,
                glow::ONE,
                glow::ONE_MINUS_SRC_ALPHA,
            );
            gl.enable(glow::SCISSOR_TEST);
            gl.scissor(0, h - header_h, w, header_h);
            gl.bind_texture(glow::TEXTURE_2D, Some(b.reduced));
            gl.uniform_1_i32(Some(&self.mode), 1);
            gl.uniform_2_f32(Some(&self.source_size), b.small_w as f32, b.small_h as f32);
            gl.uniform_2_f32(Some(&self.screen_size), w as f32, h as f32);
            gl.uniform_1_f32(Some(&self.capture_height), source_h as f32);
            gl.uniform_1_f32(Some(&self.header_height), header_h as f32);
            gl.uniform_1_f32(Some(&self.strength), opacity);
            gl.draw_arrays(glow::TRIANGLES, 0, 3);

            gl.bind_texture(glow::TEXTURE_2D, None);
            gl.bind_vertex_array(None);
            gl.use_program(None);
            gl.disable(glow::SCISSOR_TEST);
        }
        Ok(())
    }
}

fn native_fbo(id: i32) -> Option<glow::NativeFramebuffer> {
    std::num::NonZeroU32::new(id as u32).map(glow::NativeFramebuffer)
}

unsafe fn create_texture(
    gl: &glow::Context,
    w: i32,
    h: i32,
) -> Result<glow::NativeTexture, String> {
    unsafe {
        let value = gl.create_texture().map_err(|error| error.to_string())?;
        gl.bind_texture(glow::TEXTURE_2D, Some(value));
        gl.tex_image_2d(
            glow::TEXTURE_2D,
            0,
            glow::RGBA8 as i32,
            w,
            h,
            0,
            glow::RGBA,
            glow::UNSIGNED_BYTE,
            glow::PixelUnpackData::Slice(None),
        );
        for (parameter, option) in [
            (glow::TEXTURE_MIN_FILTER, glow::LINEAR as i32),
            (glow::TEXTURE_MAG_FILTER, glow::LINEAR as i32),
            (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE as i32),
            (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE as i32),
        ] {
            gl.tex_parameter_i32(glow::TEXTURE_2D, parameter, option);
        }
        Ok(value)
    }
}

unsafe fn create_buffers(gl: &glow::Context, w: i32, source_h: i32) -> Result<Buffers, String> {
    unsafe {
        let small_w = (w + DOWNSAMPLE - 1) / DOWNSAMPLE;
        let small_h = (source_h + DOWNSAMPLE - 1) / DOWNSAMPLE;
        let capture = create_texture(gl, w, source_h)?;
        let reduced = match create_texture(gl, small_w, small_h) {
            Ok(value) => value,
            Err(error) => {
                gl.delete_texture(capture);
                return Err(error);
            }
        };
        let fbo = match gl.create_framebuffer() {
            Ok(value) => value,
            Err(error) => {
                gl.delete_texture(capture);
                gl.delete_texture(reduced);
                return Err(error);
            }
        };
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
        gl.framebuffer_texture_2d(
            glow::FRAMEBUFFER,
            glow::COLOR_ATTACHMENT0,
            glow::TEXTURE_2D,
            Some(reduced),
            0,
        );
        let status = gl.check_framebuffer_status(glow::FRAMEBUFFER);
        if status != glow::FRAMEBUFFER_COMPLETE {
            gl.delete_framebuffer(fbo);
            gl.delete_texture(capture);
            gl.delete_texture(reduced);
            return Err(format!("glass framebuffer incomplete: 0x{status:x}"));
        }
        Ok(Buffers {
            capture,
            reduced,
            fbo,
            w,
            source_h,
            small_w,
            small_h,
        })
    }
}

unsafe fn release_buffers(gl: &glow::Context, b: Buffers) {
    unsafe {
        gl.delete_framebuffer(b.fbo);
        gl.delete_texture(b.capture);
        gl.delete_texture(b.reduced);
    }
}

unsafe fn compile(gl: &glow::Context, kind: u32, body: &str) -> Option<glow::Shader> {
    unsafe {
        let shader = gl.create_shader(kind).ok()?;
        gl.shader_source(shader, body);
        gl.compile_shader(shader);
        if gl.get_shader_compile_status(shader) {
            Some(shader)
        } else {
            eprintln!(
                "tzaim-window: glass shader compilation: {}",
                gl.get_shader_info_log(shader)
            );
            gl.delete_shader(shader);
            None
        }
    }
}

impl Drop for Glass {
    fn drop(&mut self) {
        unsafe {
            if let Ok(mut guard) = self.buffers.lock()
                && let Some(buffers) = guard.take()
            {
                release_buffers(&self.gl, buffers);
            }
            self.gl.delete_vertex_array(self.vao);
            self.gl.delete_program(self.program);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn material_has_bounded_readback_free_header() {
        assert!(BODY.contains("u_capture_height"));
        assert!(BODY.contains("Premultiplied RGBA"));
        assert!(!BODY.contains("gl_FragDepth"));
    }
}
