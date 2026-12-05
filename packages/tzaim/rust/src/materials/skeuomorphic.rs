use egui::{
    Color32, ColorImage, Context, Id, Painter, Rect, Stroke, StrokeKind, TextureHandle,
    TextureOptions, TextureWrapMode, pos2, vec2,
};

const SIDE: usize = 384;
const TILE: usize = 128;
const METAL_PERIOD: f32 = 64.0;

fn grain(x: usize, y: usize) -> f32 {
    let mut z = (x as u32).wrapping_mul(0x045d_9f3b) ^ (y as u32).wrapping_mul(0x27d4_eb2d);
    z ^= z >> 16;
    z = z.wrapping_mul(0x7feb_352d);
    z ^= z >> 15;
    (z & 65535) as f32 / 65535.0 - 0.5
}

fn silver(light: f32, alpha: f32) -> Color32 {
    let channel = |offset: f32| (light + offset).clamp(0.0, 255.0).round() as u8;
    Color32::from_rgba_unmultiplied(
        channel(5.0),
        channel(3.0),
        channel(-2.0),
        (alpha.clamp(0.0, 1.0) * 255.0).round() as u8,
    )
}

pub fn brushed_tile() -> ColorImage {
    let mut pixels = Vec::with_capacity(TILE * TILE);
    for y in 0..TILE {
        for x in 0..TILE {
            let long = grain(0, y) * 29.0;
            let fine = grain(x, y) * 7.0;
            let ripple = (y as f32 * std::f32::consts::TAU / TILE as f32 * 3.0).sin() * 4.0;
            pixels.push(silver(218.0 + long + fine + ripple, 1.0));
        }
    }
    ColorImage::new([TILE, TILE], pixels)
}

pub fn dial_image() -> ColorImage {
    let mut pixels = Vec::with_capacity(SIDE * SIDE);
    let half = SIDE as f32 * 0.5;
    for y in 0..SIDE {
        for x in 0..SIDE {
            let px = (x as f32 + 0.5 - half) / half;
            let py = (y as f32 + 0.5 - half) / half;
            let r = px.hypot(py);
            let theta = py.atan2(px);
            let alpha = ((0.95 - r) * half).clamp(0.0, 1.0);
            let directional = (theta + 2.25).cos();
            let shine = (theta + 2.25).cos().powi(8);
            let concentric = (r * 188.0).sin() * 3.0 + (r * 410.0).sin() * 2.0;
            let rough = grain(x, y) * 4.0;
            let light = if r > 0.88 {
                23.0 - directional * 10.0
            } else if r > 0.73 {
                37.0 + directional * 16.0 + (theta * 76.0).cos() * 13.0
            } else if r > 0.68 {
                121.0 + directional * 45.0 + shine * 67.0
            } else if r > 0.655 {
                96.0 + directional * 16.0
            } else {
                140.0
                    + 45.0 * (theta * 2.0 + 0.9).cos()
                    + 36.0 * shine
                    + 12.0 * (1.0 - r)
                    + concentric
                    + rough
            };
            pixels.push(silver(light, alpha));
        }
    }
    ColorImage::new([SIDE, SIDE], pixels)
}

fn cached(
    ctx: &Context,
    name: &'static str,
    image: fn() -> ColorImage,
    repeat: bool,
) -> TextureHandle {
    let key = Id::unique(name);
    if let Some(texture) = ctx.data(|data| data.get_temp::<TextureHandle>(key)) {
        return texture;
    }
    let options = if repeat {
        TextureOptions {
            wrap_mode: TextureWrapMode::Repeat,
            ..TextureOptions::LINEAR
        }
    } else {
        TextureOptions::LINEAR
    };
    let texture = ctx.load_texture(name, image(), options);
    ctx.data_mut(|data| data.insert_temp(key, texture.clone()));
    texture
}

pub fn paint_brushed_panel(ctx: &Context, painter: &Painter, rect: Rect, tint: Color32) {
    if !rect.is_positive() {
        return;
    }
    let texture = cached(ctx, "tzaim-brushed-metal-v1", brushed_tile, true);
    let uv = Rect::from_min_max(
        pos2(0.0, 0.0),
        pos2(rect.width() / METAL_PERIOD, rect.height() / METAL_PERIOD),
    );
    painter.image(texture.id(), rect, uv, tint);
    painter.line_segment(
        [rect.left_top(), rect.right_top()],
        Stroke::new(1.0, Color32::from_white_alpha(140)),
    );
    painter.line_segment(
        [rect.left_bottom(), rect.right_bottom()],
        Stroke::new(1.0, Color32::from_black_alpha(115)),
    );
}

pub fn paint_dial(ctx: &Context, painter: &Painter, bounds: Rect, value: f32) {
    let size = bounds.width().min(bounds.height());
    if !size.is_finite() || size <= 0.0 || !value.is_finite() {
        return;
    }
    let rect = Rect::from_center_size(bounds.center(), vec2(size, size));
    let painter = painter.with_clip_rect(bounds.intersect(painter.clip_rect()));
    let center = rect.center();
    let radius = size * 0.5;
    let tex = cached(ctx, "tzaim-spun-dial-v1", dial_image, false);
    for i in 0..4 {
        let t = i as f32 / 3.0;
        painter.circle_filled(
            center + vec2(0.0, radius * 0.075),
            radius * (0.89 + 0.07 * t),
            Color32::from_black_alpha((38.0 - 24.0 * t) as u8),
        );
    }
    painter.image(
        tex.id(),
        rect,
        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
        Color32::WHITE,
    );
    let angle =
        -std::f32::consts::FRAC_PI_2 + (value.clamp(0.0, 1.0) - 0.5) * std::f32::consts::PI * 1.5;
    let axis = vec2(angle.cos(), angle.sin());
    let start = center + axis * radius * 0.43;
    let end = center + axis * radius * 0.60;
    painter.line_segment(
        [start, end],
        Stroke::new((radius * 0.055).max(1.0), Color32::from_gray(29)),
    );
}

pub fn paint_recess(painter: &Painter, rect: Rect) -> Rect {
    if !rect.is_positive() {
        return rect;
    }
    let depth = (rect.width().min(rect.height()) * 0.09).min(16.0);
    let painter = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
    for (i, shade) in [62, 39, 24, 15, 11, 19, 30, 46].into_iter().enumerate() {
        let inset = depth * i as f32 / 8.0;
        painter.rect_filled(
            rect.shrink(inset),
            (depth - inset).max(1.0),
            Color32::from_gray(shade),
        );
    }
    let inside = rect.shrink(depth);
    let radius = (depth * 0.6).max(1.0);
    painter.rect_filled(inside, radius, Color32::from_rgb(24, 30, 30));
    let rim = inside.shrink(0.5);
    painter.rect_stroke(
        rim,
        radius,
        Stroke::new(1.0, Color32::from_white_alpha(32)),
        StrokeKind::Inside,
    );
    inside.shrink(radius.min(inside.width().min(inside.height()) * 0.2))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn material_samples_are_deterministic_and_bounded() {
        let a = dial_image();
        assert_eq!(a.size, [SIDE, SIDE]);
        assert_eq!(a.pixels, dial_image().pixels);
        assert_eq!(a.pixels[0].a(), 0);
        assert_eq!(a.pixels[(SIDE / 2) * SIDE + SIDE / 2].a(), 255);
        let b = brushed_tile();
        assert_eq!(b.size, [TILE, TILE]);
        assert_eq!(b.pixels, brushed_tile().pixels);
        assert!(b.pixels.iter().all(|p| p.a() == 255));
    }

    #[test]
    fn cache_retains_texture_identity() {
        let ctx = Context::default();
        let a = cached(&ctx, "tzaim-dial-test", dial_image, false);
        let b = cached(&ctx, "tzaim-dial-test", dial_image, false);
        assert_eq!(a.id(), b.id());
    }

    #[test]
    fn recess_stays_in_its_bounds() {
        let ctx = Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            for size in [vec2(24.0, 24.0), vec2(320.0, 160.0)] {
                let rect = Rect::from_min_size(pos2(6.0, 8.0), size);
                let content = paint_recess(ui.painter(), rect);
                assert!(content.is_positive());
                assert!(rect.contains(content.min) && rect.contains(content.max));
            }
        });
        output.textures_delta.clear();
    }
}
