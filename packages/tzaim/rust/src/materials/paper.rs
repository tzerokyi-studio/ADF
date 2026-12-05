use egui::{Color32, ColorImage, Context, Id, TextureHandle, TextureOptions, TextureWrapMode};

const SIDE: usize = 256;
pub const PERIOD: f32 = 112.0;

fn hash(x: u32, y: u32, seed: u32) -> u32 {
    let mut n = x.wrapping_mul(0x9e37_79b9) ^ y.wrapping_mul(0x85eb_ca6b) ^ seed;
    n ^= n >> 16;
    n = n.wrapping_mul(0x7feb_352d);
    n ^= n >> 15;
    n = n.wrapping_mul(0x846c_a68b);
    n ^ (n >> 16)
}

fn unit(x: u32, y: u32, seed: u32) -> f32 {
    (hash(x, y, seed) >> 8) as f32 / 16_777_216.0
}

fn noise(x: usize, y: usize, cells: usize, seed: u32) -> f32 {
    let fx = x as f32 * cells as f32 / SIDE as f32;
    let fy = y as f32 * cells as f32 / SIDE as f32;
    let (ix, iy) = (fx.floor() as usize, fy.floor() as usize);
    let smooth = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v) = (smooth(fx.fract()), smooth(fy.fract()));
    let sample = |dx, dy| unit(((ix + dx) % cells) as u32, ((iy + dy) % cells) as u32, seed);
    let lerp = |a, b, t| a + (b - a) * t;
    lerp(
        lerp(sample(0, 0), sample(1, 0), u),
        lerp(sample(0, 1), sample(1, 1), u),
        v,
    )
}

fn index(x: i32, y: i32) -> usize {
    y.rem_euclid(SIDE as i32) as usize * SIDE + x.rem_euclid(SIDE as i32) as usize
}

pub fn image() -> ColorImage {
    let mut height = vec![0.0_f32; SIDE * SIDE];
    for y in 0..SIDE {
        for x in 0..SIDE {
            height[y * SIDE + x] = 0.30 * noise(x, y, 32, 11)
                + 0.16 * noise(x, y, 64, 23)
                + 0.12 * unit(x as u32, y as u32, 37);
        }
    }
    for fiber in 0..1100_u32 {
        let cx = unit(fiber, 0, 71) * SIDE as f32;
        let cy = unit(fiber, 1, 71) * SIDE as f32;
        let angle = unit(fiber, 2, 71) * std::f32::consts::TAU;
        let (sin, cos) = angle.sin_cos();
        let length = 2.0 + unit(fiber, 3, 71).powi(2) * 10.0;
        let width = 0.45 + unit(fiber, 4, 71) * 0.65;
        let amplitude = (unit(fiber, 5, 71) - 0.40) * 0.44;
        let extent = (length + 2.0).ceil() as i32;
        for dy in -extent..=extent {
            for dx in -extent..=extent {
                let x = cx.floor() as i32 + dx;
                let y = cy.floor() as i32 + dy;
                let px = x as f32 + 0.5 - cx;
                let py = y as f32 + 0.5 - cy;
                let along = (px * cos + py * sin) / length;
                let across = (-px * sin + py * cos) / width;
                if along.abs() < 1.0 && across.abs() < 1.0 {
                    height[index(x, y)] +=
                        amplitude * (1.0 - along * along) * (1.0 - across * across);
                }
            }
        }
    }
    let mut pixels = Vec::with_capacity(SIDE * SIDE);
    for y in 0..SIDE {
        for x in 0..SIDE {
            let (ix, iy) = (x as i32, y as i32);
            let relief = (height[index(ix - 1, iy)] - height[index(ix + 1, iy)]) * 0.65
                + (height[index(ix, iy - 1)] - height[index(ix, iy + 1)]) * 0.35;
            let mottling = (noise(x, y, 8, 53) - 0.5) * 9.0 + (noise(x, y, 24, 61) - 0.5) * 6.0;
            let grain = (unit(x as u32, y as u32, 89) - 0.5) * 12.0;
            let shade = (244.0 + mottling + grain + relief * 36.0
                - (height[y * SIDE + x] - 0.3) * 10.0)
                .round()
                .clamp(210.0, 255.0) as u8;
            pixels.push(Color32::from_gray(shade));
        }
    }
    ColorImage::new([SIDE, SIDE], pixels)
}

pub fn texture(ctx: &Context) -> TextureHandle {
    let key = Id::unique("tzaim-paper-material-v1");
    if let Some(texture) = ctx.data(|data| data.get_temp::<TextureHandle>(key)) {
        return texture;
    }
    let texture = ctx.load_texture(
        "tzaim-paper-material-v1",
        image(),
        TextureOptions {
            wrap_mode: TextureWrapMode::Repeat,
            ..TextureOptions::LINEAR
        },
    );
    let cached = texture.clone();
    ctx.data_mut(|data| data.insert_temp(key, cached));
    texture
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paper_is_deterministic_neutral_and_bounded() {
        let a = image();
        let b = image();
        assert_eq!(a.size, [SIDE, SIDE]);
        assert_eq!(a.pixels, b.pixels);
        let (mut lo, mut hi) = (255, 0);
        for p in a.pixels {
            assert_eq!(p.r(), p.g());
            assert_eq!(p.g(), p.b());
            assert_eq!(p.a(), 255);
            lo = lo.min(p.r());
            hi = hi.max(p.r());
        }
        assert!(lo >= 210 && hi - lo >= 15);
    }

    #[test]
    fn paper_wraps_without_index_overflow() {
        assert_eq!(index(-1, -1), SIDE * SIDE - 1);
        assert_eq!(index(SIDE as i32, SIDE as i32), 0);
        assert_eq!(noise(0, 0, 8, 53), noise(SIDE, SIDE, 8, 53));
    }

    #[test]
    fn paper_texture_reuses_context_upload() {
        let ctx = Context::default();
        assert_eq!(texture(&ctx).id(), texture(&ctx).id());
    }
}
