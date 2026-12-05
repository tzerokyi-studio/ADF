use egui::{Color32, ImageData, TextureFilter, TextureId, TextureOptions, TextureWrapMode};
use egui::epaint::{ClippedPrimitive, Primitive, Vertex};
use std::{collections::HashMap, fmt};

pub const MAX_SIDE: usize = 8192;
const MAX_PIXELS: usize = 16_777_216;
const MAX_TEXTURE_PIXELS: usize = 33_554_432;
const SUB: f64 = 256.0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PaintError {
    InvalidSurface,
    InvalidTexture,
    MissingTexture(TextureId),
    InvalidMesh,
    UnsupportedCallback,
}
impl fmt::Display for PaintError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CPU painter: {self:?}")
    }
}
impl std::error::Error for PaintError {}

#[derive(Debug, Default, Clone, Copy)]
pub struct PaintStats {
    pub triangles: usize,
    pub shaded_pixels: usize,
}

struct Texture {
    size: [usize; 2],
    pixels: Vec<Color32>,
    options: TextureOptions,
}

#[derive(Default)]
pub struct CpuPainter {
    textures: HashMap<TextureId, Texture>,
}

fn checked_size([w,h]: [usize;2]) -> Option<usize> {
    if w == 0 || h == 0 || w > MAX_SIDE || h > MAX_SIDE { return None; }
    w.checked_mul(h).filter(|&n| n <= MAX_PIXELS)
}

impl CpuPainter {
    pub fn paint(&mut self, target: &mut [u32], size: [usize;2], clear: Color32,
                 jobs: &[ClippedPrimitive], delta: &egui::TexturesDelta, ppp: f32)
        -> Result<PaintStats, PaintError> {
        if checked_size(size) != Some(target.len()) || !ppp.is_finite() || ppp <= 0.0 {
            return Err(PaintError::InvalidSurface);
        }
        for (id, update) in &delta.set {
            let ImageData::Color(image) = &update.image;
            if checked_size(image.size) != Some(image.pixels.len()) {
                return Err(PaintError::InvalidTexture);
            }
            if let Some([x,y]) = update.pos {
                let tex = self.textures.get_mut(id).ok_or(PaintError::MissingTexture(*id))?;
                let [w,h] = image.size;
                if x.checked_add(w).is_none_or(|n| n > tex.size[0])
                    || y.checked_add(h).is_none_or(|n| n > tex.size[1]) {
                    return Err(PaintError::InvalidTexture);
                }
                for row in 0..h {
                    let start = (y+row)*tex.size[0]+x;
                    tex.pixels[start..start+w].copy_from_slice(&image.pixels[row*w..(row+1)*w]);
                }
                tex.options = update.options;
            } else {
                let retained = self.textures.iter().filter(|(key,_)| *key != id)
                    .map(|(_,tex)| tex.pixels.len()).sum::<usize>();
                if retained.saturating_add(image.pixels.len()) > MAX_TEXTURE_PIXELS {
                    return Err(PaintError::InvalidTexture);
                }
                self.textures.insert(*id, Texture { size: image.size, pixels: image.pixels.clone(), options: update.options });
            }
        }
        let result = self.draw(target, size, clear, jobs, ppp);
        for id in &delta.free { self.textures.remove(id); }
        result
    }

    fn draw(&self, target: &mut [u32], size: [usize;2], clear: Color32,
            jobs: &[ClippedPrimitive], ppp: f32) -> Result<PaintStats, PaintError> {
        target.fill(pack(clear.to_array()));
        let mut stats = PaintStats::default();
        for job in jobs {
            let Primitive::Mesh(mesh) = &job.primitive else {
                return Err(PaintError::UnsupportedCallback);
            };
            let (triangles, remainder) = mesh.indices.as_chunks::<3>();
            if !remainder.is_empty() { return Err(PaintError::InvalidMesh); }
            let tex = self.textures.get(&mesh.texture_id)
                .ok_or(PaintError::MissingTexture(mesh.texture_id))?;
            let rect = job.clip_rect;
            let bound = |value: f32, extent: usize| (value * ppp).round().clamp(0.0,extent as f32) as usize;
            let clip = [bound(rect.min.x,size[0]),bound(rect.min.y,size[1]),
                        bound(rect.max.x,size[0]),bound(rect.max.y,size[1])];
            for &[a,b,c] in triangles {
                let vertex = |index: u32| mesh.vertices.get(index as usize).copied().ok_or(PaintError::InvalidMesh);
                let vertices = [vertex(a)?,vertex(b)?,vertex(c)?];
                stats.triangles += 1;
                raster_triangle(target, size[0], clip, vertices, tex, ppp, &mut stats)?;
            }
        }
        Ok(stats)
    }
}

fn pack(c: [u8;4]) -> u32 {
    (u32::from(c[0])<<16) | (u32::from(c[1])<<8) | u32::from(c[2])
}
fn blend(dst: u32, src: [u8;4]) -> u32 {
    let inv = 255-u32::from(src[3]);
    let channel = |shift: u32, value: u8| {
        (u32::from(value)+(((dst>>shift)&255)*inv+127)/255).min(255)<<shift
    };
    channel(16,src[0])|channel(8,src[1])|channel(0,src[2])
}

impl Texture {
    fn texel(&self, x: i64,y: i64) -> [u8;4] {
        let address = |v: i64,n: usize| {
            let n=n as i64;
            (match self.options.wrap_mode {
                TextureWrapMode::ClampToEdge => v.clamp(0,n-1),
                TextureWrapMode::Repeat => v.rem_euclid(n),
                TextureWrapMode::MirroredRepeat => {
                    let m=v.rem_euclid(n*2);
                    if m<n {m} else {n*2-1-m}
                }
            }) as usize
        };
        self.pixels[address(y,self.size[1])*self.size[0]+address(x,self.size[0])].to_array()
    }

    fn sample(&self, uv: [f32;2], filter: TextureFilter) -> [f32;4] {
        let x=uv[0]*self.size[0] as f32;
        let y=uv[1]*self.size[1] as f32;
        if filter == TextureFilter::Nearest {
            return self.texel(x.floor() as i64,y.floor() as i64).map(f32::from);
        }
        let (x,y)=(x-0.5,y-0.5);
        let (ix,iy)=(x.floor() as i64,y.floor() as i64);
        let (fx,fy)=(x-x.floor(),y-y.floor());
        let a=self.texel(ix,iy);
        let b=self.texel(ix.saturating_add(1),iy);
        let c=self.texel(ix,iy.saturating_add(1));
        let d=self.texel(ix.saturating_add(1),iy.saturating_add(1));
        std::array::from_fn(|i| {
            let top=f32::from(a[i])*(1.0-fx)+f32::from(b[i])*fx;
            let bot=f32::from(c[i])*(1.0-fx)+f32::from(d[i])*fx;
            top*(1.0-fy)+bot*fy
        })
    }
}

type Point = [i64;2];
fn edge(a: Point,b: Point,p: Point) -> i64 {
    (b[0]-a[0])*(p[1]-a[1])-(b[1]-a[1])*(p[0]-a[0])
}
fn inclusive(a: Point,b: Point) -> bool {
    b[1]<a[1] || (b[1]==a[1] && b[0]>a[0])
}

fn raster_triangle(target: &mut [u32], stride: usize, clip: [usize;4],
                   mut vertices: [Vertex;3], tex: &Texture, ppp: f32,
                   stats: &mut PaintStats) -> Result<(),PaintError> {
    let mut points = [[0;2];3];
    for (point,v) in points.iter_mut().zip(&vertices) {
        let coords=[v.pos.x,v.pos.y];
        if coords.into_iter().chain([v.uv.x,v.uv.y]).any(|x| !x.is_finite()) {
            return Err(PaintError::InvalidMesh);
        }
        for (out,x) in point.iter_mut().zip(coords) {
            let n=f64::from(x)*f64::from(ppp)*SUB;
            if n.abs()>100_000_000.0 { return Err(PaintError::InvalidMesh); }
            *out=n.round() as i64;
        }
    }
    let mut area=edge(points[0],points[1],points[2]);
    if area==0 {return Ok(());}
    if area<0 {points.swap(1,2);vertices.swap(1,2);area=-area;}
    let bounds=|axis: usize, lo:usize, hi:usize| {
        let min=points.iter().map(|p|p[axis]).min().unwrap_or_default();
        let max=points.iter().map(|p|p[axis]).max().unwrap_or_default();
        (((min as f64/SUB).floor().max(lo as f64)) as usize,
         ((max as f64/SUB).ceil().min(hi as f64).max(0.0)) as usize)
    };
    let (x0,x1)=bounds(0,clip[0],clip[2]);
    let (y0,y1)=bounds(1,clip[1],clip[3]);
    if x0>=x1 || y0>=y1 {return Ok(());}
    let edges=[(points[1],points[2]),(points[2],points[0]),(points[0],points[1])];
    let top=edges.map(|(a,b)|inclusive(a,b));
    let dx=edges.map(|(a,b)|-(b[1]-a[1])*256);
    let dy=edges.map(|(a,b)|(b[0]-a[0])*256);
    let origin=[x0 as i64*256+128,y0 as i64*256+128];
    let mut row=edges.map(|(a,b)|edge(a,b,origin));
    let inv=1.0/area as f32;
    let colors=vertices.map(|v|v.color.to_array().map(f32::from));
    let uvs=vertices.map(|v|[v.uv.x,v.uv.y]);
    let grad=|axis:usize,d:[i64;3]| (0..3).map(|i|d[i] as f32*inv*uvs[i][axis]).sum::<f32>()*tex.size[axis] as f32;
    let scale_x=grad(0,dx).hypot(grad(1,dx));
    let scale_y=grad(0,dy).hypot(grad(1,dy));
    let filter=if scale_x.max(scale_y)>1.0 {tex.options.minification} else {tex.options.magnification};
    let constant=if colors[0]==colors[1] && colors[0]==colors[2] && uvs[0]==uvs[1] && uvs[0]==uvs[2] {
        let sample=tex.sample(uvs[0],filter);
        Some(std::array::from_fn(|i| (sample[i]*colors[0][i]/255.0).round() as u8))
    } else {None};
    for y in y0..y1 {
        let mut e=row;
        for x in x0..x1 {
            if (0..3).all(|i|e[i]>0 || (e[i]==0 && top[i])) {
                let color=constant.unwrap_or_else(|| {
                    let w=e.map(|v|v as f32*inv);
                    let uv=std::array::from_fn(|i| (0..3).map(|j|w[j]*uvs[j][i]).sum());
                    let sample=tex.sample(uv,filter);
                    std::array::from_fn(|i| {
                        let color=(0..3).map(|j|w[j]*colors[j][i]).sum::<f32>();
                        (sample[i]*color/255.0).round().clamp(0.0,255.0) as u8
                    })
                });
                let pixel=&mut target[y*stride+x];
                *pixel=if color[3]==255 {pack(color)} else {blend(*pixel,color)};
                stats.shaded_pixels+=1;
            }
            for i in 0..3 {e[i]+=dx[i];}
        }
        for i in 0..3 {row[i]+=dy[i];}
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{ColorImage, Rect, pos2};
    #[test]
    fn opaque_and_premultiplied_blending() {
        assert_eq!(blend(0x000000ff,[128,0,0,128]),0x0080007f);
        assert_eq!(blend(0x00aaff55,[0,0,0,0]),0x00aaff55);
    }
    #[test]
    fn triangle_pair_covers_once_and_clips() {
        let mut p=CpuPainter::default();
        let id=TextureId::Managed(1);
        let mut delta=egui::TexturesDelta::default();
        delta.set.push((id, egui::epaint::ImageDelta::full(ColorImage::new([1,1],vec![Color32::WHITE]),TextureOptions::NEAREST)));
        let mut mesh=egui::Mesh::with_texture(id);
        mesh.add_rect_with_uv(Rect::from_min_max(pos2(0.,0.),pos2(4.,4.)),
            Rect::from_min_max(pos2(0.,0.),pos2(1.,1.)),Color32::from_rgba_premultiplied(128,0,0,128));
        let jobs=[ClippedPrimitive{clip_rect:Rect::from_min_max(pos2(1.,1.),pos2(3.,3.)),primitive:Primitive::Mesh(mesh)}];
        let mut out=[0;16];
        let stats=p.paint(&mut out,[4,4],Color32::BLACK,&jobs,&delta,1.).unwrap();
        assert_eq!(stats.shaded_pixels,4);
        assert_eq!(out,[0,0,0,0,0,0x800000,0x800000,0,0,0x800000,0x800000,0,0,0,0,0]);
    }
    #[test]
    fn real_egui_frame_includes_font_atlas_and_widgets() {
        let ctx=egui::Context::default();
        let input=egui::RawInput { screen_rect:Some(Rect::from_min_max(pos2(0.,0.),pos2(320.,200.))), ..Default::default() };
        let frame=ctx.run_ui(input,|ui| {ui.heading("Tzaim CPU"); let _=ui.button("Click");});
        let jobs=ctx.tessellate(frame.shapes,frame.pixels_per_point);
        let mut pixels=vec![0;320*200];
        let stats=CpuPainter::default().paint(&mut pixels,[320,200],Color32::BLACK,&jobs,&frame.textures_delta,frame.pixels_per_point).unwrap();
        assert!(stats.shaded_pixels>0);
        assert!(pixels.iter().any(|&p|p!=0));
    }
}
