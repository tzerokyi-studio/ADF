use super::{data_display, flat, status};
use crate::{
    Theme,
    tokens::{space, text},
};
use egui::{
    Align2, Color32, FontId, Image, Rect, Response, RichText, Sense, Ui, Vec2, load::SizedTexture,
    pos2, vec2,
};
pub fn cover_uv(texture: SizedTexture, aspect: f32) -> Rect {
    let size = texture.size;
    if !size.x.is_finite()
        || !size.y.is_finite()
        || size.x <= 0.0
        || size.y <= 0.0
        || !aspect.is_finite()
        || aspect <= 0.0
    {
        return Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    }
    let actual = size.x / size.y;
    if actual > aspect {
        let m = (1.0 - aspect / actual) * 0.5;
        Rect::from_min_max(pos2(m, 0.0), pos2(1.0 - m, 1.0))
    } else {
        let m = (1.0 - actual / aspect) * 0.5;
        Rect::from_min_max(pos2(0.0, m), pos2(1.0, 1.0 - m))
    }
}
pub fn initials(name: &str) -> String {
    let mut words = name.split_whitespace();
    let first = words.next().unwrap_or("");
    if let Some(last) = words.next_back() {
        first
            .chars()
            .take(1)
            .chain(last.chars().take(1))
            .flat_map(char::to_uppercase)
            .collect()
    } else {
        first.chars().take(2).flat_map(char::to_uppercase).collect()
    }
}
pub struct Avatar<'a> {
    pub name: &'a str,
    pub texture: Option<SizedTexture>,
    pub size: f32,
    pub tone: Option<status::Tone>,
    pub clickable: bool,
}
impl Avatar<'_> {
    pub fn show(self, ui: &mut Ui) -> Response {
        let theme = Theme::from_ui(ui);
        let size = self.size.clamp(16.0, 128.0);
        let (r, response) = ui.allocate_exact_size(
            vec2(size, size),
            if self.clickable {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        paint_avatar(ui, r, self.name, self.texture, self.tone);
        response.widget_info(|| {
            egui::WidgetInfo::labeled(
                if self.clickable {
                    egui::Role::Button
                } else {
                    egui::Role::Image
                },
                ui.is_enabled(),
                self.name,
            )
        });
        if self.clickable && response.has_focus() {
            ui.painter()
                .circle_stroke(r.center(), size * 0.5, egui::Stroke::new(1.0, theme.focus));
        }
        response
    }
}
fn paint_avatar(
    ui: &Ui,
    rect: Rect,
    name: &str,
    texture: Option<SizedTexture>,
    tone: Option<status::Tone>,
) {
    let theme = Theme::from_ui(ui);
    let size = rect.width();
    ui.painter()
        .circle_filled(rect.center(), size * 0.5, theme.selection);
    if let Some(texture) = texture {
        Image::from_texture(texture)
            .uv(cover_uv(texture, 1.0))
            .corner_radius(size * 0.5)
            .paint_at(ui, rect);
    } else {
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            initials(name),
            FontId::proportional((size * 0.34).clamp(text::CAPTION, text::DISPLAY)),
            theme.ink,
        );
    }
    if let Some(tone) = tone {
        let r = (size * 0.14).max(3.0);
        let p = rect.right_bottom() - vec2(r, r);
        ui.painter().circle_filled(p, r + 1.0, theme.workspace);
        ui.painter()
            .circle_filled(p, r, tone.ink(theme, ui.visuals().dark_mode));
    }
}
pub fn avatar_group(
    ui: &mut Ui,
    names: &[&str],
    max_visible: usize,
    size: f32,
    more_label: &str,
) -> bool {
    let theme = Theme::from_ui(ui);
    let size = size.clamp(16.0, 128.0);
    let count = names.len().min(max_visible);
    ui.horizontal_wrapped(|ui| {
        if count > 0 {
            let step = size * 0.75;
            let width = size + step * (count - 1) as f32;
            let (r, _) = ui.allocate_exact_size(vec2(width, size), Sense::hover());
            for (i, name) in names[..count].iter().enumerate() {
                let rect =
                    Rect::from_min_size(r.min + vec2(i as f32 * step, 0.0), vec2(size, size));
                paint_avatar(ui, rect, name, None, None);
            }
        }
        if names.len() > count {
            flat::action(ui, format!("{more_label} +{}", names.len() - count), theme).clicked()
        } else {
            false
        }
    })
    .inner
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThumbnailState {
    #[default]
    Empty,
    Ready,
    Loading,
    Failed,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ThumbnailIntent {
    pub open: bool,
    pub remove: bool,
}
pub fn thumbnail(
    ui: &mut Ui,
    label: &str,
    texture: Option<SizedTexture>,
    state: ThumbnailState,
    size: f32,
    remove: Option<&str>,
    reduced: bool,
) -> ThumbnailIntent {
    let theme = Theme::from_ui(ui);
    let side = size.clamp(32.0, 256.0);
    let mut intent = ThumbnailIntent::default();
    if state == ThumbnailState::Loading {
        data_display::skeleton(ui, vec2(side, side), true, reduced);
    } else {
        let (r, response) = ui.allocate_exact_size(
            vec2(side, side),
            if state == ThumbnailState::Ready {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        ui.painter().rect_filled(r, space::SM, theme.rail);
        if state == ThumbnailState::Ready
            && let Some(texture) = texture
        {
            Image::from_texture(texture)
                .uv(cover_uv(texture, 1.0))
                .corner_radius(space::SM)
                .paint_at(ui, r);
        } else {
            ui.painter().text(
                r.center(),
                Align2::CENTER_CENTER,
                label,
                FontId::proportional(text::CAPTION),
                if state == ThumbnailState::Failed {
                    status::Tone::Error.ink(theme, ui.visuals().dark_mode)
                } else {
                    theme.muted
                },
            );
        }
        response.widget_info(|| {
            egui::WidgetInfo::labeled(
                if state == ThumbnailState::Ready {
                    egui::Role::Button
                } else {
                    egui::Role::Image
                },
                ui.is_enabled(),
                label,
            )
        });
        intent.open = response.clicked() && state == ThumbnailState::Ready;
    }
    if let Some(remove) = remove {
        intent.remove = flat::action(ui, remove, theme).clicked();
    }
    intent
}
#[derive(Clone, Copy, Debug)]
pub struct LightboxState {
    pub open: bool,
    pub index: usize,
    pub zoom: f32,
    pub pan: Vec2,
}
impl Default for LightboxState {
    fn default() -> Self {
        Self {
            open: false,
            index: 0,
            zoom: 1.0,
            pan: Vec2::ZERO,
        }
    }
}
pub struct MediaItem<'a> {
    pub texture: SizedTexture,
    pub caption: &'a str,
}
pub struct LightboxLabels<'a> {
    pub title: &'a str,
    pub previous: &'a str,
    pub next: &'a str,
    pub close: &'a str,
    pub reset: &'a str,
}
pub fn lightbox(
    ui: &mut Ui,
    id: &str,
    items: &[MediaItem<'_>],
    state: &mut LightboxState,
    labels: &LightboxLabels<'_>,
) {
    if !state.open {
        return;
    }
    if items.is_empty() {
        state.open = false;
        return;
    }
    state.index = state.index.min(items.len() - 1);
    let ctx = ui.ctx().clone();
    let theme = Theme::from_ui(ui);
    let mut open = state.open;
    let viewport = ctx.content_rect();
    let frame = egui::Frame::popup(ui.style())
        .fill(theme.workspace)
        .inner_margin(egui::Margin::same(space::MD as i8));
    let modal = egui::Modal::new(egui::Id::unique(id))
        .frame(frame)
        .show(&ctx, |ui| {
            ui.set_max_width((viewport.width() - space::XXL).max(1.0));
            ui.label(RichText::new(labels.title).strong());
            let stage_size = vec2(
                (viewport.width() - space::XXL).clamp(1.0, 900.0),
                (viewport.height() - space::XXL * 4.0).clamp(1.0, 600.0),
            );
            let (stage, response) = ui.allocate_exact_size(stage_size, Sense::click_and_drag());
            let texture = items[state.index].texture;
            let source = texture.size.max(Vec2::splat(1.0));
            let fit = (stage.width() / source.x).min(stage.height() / source.y);
            if response.double_clicked() {
                state.zoom = if state.zoom > 1.0 { 1.0 } else { 2.0 };
                state.pan = Vec2::ZERO;
            }
            if response.hovered() {
                let zoom = ui.input(|i| i.zoom_delta());
                state.zoom = (state.zoom * zoom).clamp(1.0, 4.0);
            }
            let size = source * fit * state.zoom;
            let limit = ((size - stage.size()) * 0.5).max(Vec2::ZERO);
            if response.dragged() {
                state.pan += response.drag_delta();
            }
            state.pan = state.pan.clamp(-limit, limit);
            let r = Rect::from_center_size(stage.center() + state.pan, size);
            ui.painter().with_clip_rect(stage).image(
                texture.id,
                r,
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                Color32::WHITE,
            );
            ui.label(items[state.index].caption);
            let before = state.index;
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_enabled_ui(state.index > 0, |ui| {
                        flat::action(ui, labels.previous, theme)
                    })
                    .inner
                    .clicked()
                {
                    state.index -= 1;
                }
                if ui
                    .add_enabled_ui(state.index + 1 < items.len(), |ui| {
                        flat::action(ui, labels.next, theme)
                    })
                    .inner
                    .clicked()
                {
                    state.index += 1;
                }
                if flat::action(ui, labels.reset, theme).clicked() {
                    state.zoom = 1.0;
                    state.pan = Vec2::ZERO;
                }
                if flat::action(ui, labels.close, theme).clicked() {
                    open = false;
                }
            });
            if before != state.index {
                state.zoom = 1.0;
                state.pan = Vec2::ZERO;
            }
        });
    if modal.is_top_modal
        && !modal.any_popup_open
        && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
    {
        open = false;
    }
    if modal.backdrop_response.clicked() {
        open = false;
    }
    state.open = open;
}

pub fn sample_texture() -> egui::ColorImage {
    let mut pixels = Vec::with_capacity(96 * 64);
    for y in 0..64 {
        for x in 0..96 {
            pixels.push(Color32::from_gray(((x + y) * 255 / 158) as u8));
        }
    }
    egui::ColorImage::new([96, 64], pixels)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crop_preserves_center_and_initials() {
        let tex = SizedTexture {
            id: egui::TextureId::Managed(0),
            size: vec2(200.0, 100.0),
        };
        let uv = cover_uv(tex, 1.0);
        assert_eq!(uv.min.x, 0.25);
        assert_eq!(uv.max.x, 0.75);
        assert_eq!(initials("Ada Lovelace"), "AL");
    }
}
