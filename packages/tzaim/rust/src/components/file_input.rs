use super::feedback_theme::ThemeMode;
use egui::{Color32, Response, Ui, Vec2};
use std::borrow::Cow;
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum FileInputMode {
    #[default]
    Input,
    Dropzone,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FileMeta {
    pub name: String,
    pub size: u64,
    pub mime: Option<String>,
}

impl FileMeta {
    #[must_use]
    pub fn new(name: impl Into<String>, size: u64) -> Self {
        Self {
            name: name.into(),
            size,
            mime: None,
        }
    }

    #[must_use]
    pub fn mime(mut self, mime: impl Into<String>) -> Self {
        self.mime = Some(mime.into());
        self
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FileValidationError {
    InvalidType { name: String },
    TooLarge { name: String, max_size: u64 },
    TooMany { max_files: usize },
}

#[derive(Debug)]
pub struct FileInputResponse {
    pub group: Response,
    pub trigger: Response,
    pub choose_requested: bool,
    pub clear_requested: bool,
    pub busy: bool,
}

#[must_use]
pub fn validate_files(
    files: &[FileMeta],
    accept: Option<&str>,
    max_size: Option<u64>,
    max_files: Option<usize>,
    multiple: bool,
) -> (Vec<FileMeta>, Vec<FileValidationError>) {
    let accepted = accept.map(|value| {
        value
            .split(',')
            .map(|part| part.trim().to_ascii_lowercase())
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
    });
    let mut valid = Vec::new();
    let mut errors = Vec::new();
    for file in files {
        let type_ok = accepted.as_ref().is_none_or(|rules| {
            rules.iter().any(|rule| {
                if let Some(extension) = rule.strip_prefix('.') {
                    file.name
                        .to_ascii_lowercase()
                        .ends_with(&format!(".{extension}"))
                } else if let Some(prefix) = rule.strip_suffix("/*") {
                    file.mime.as_deref().is_some_and(|mime| {
                        mime.to_ascii_lowercase().starts_with(&format!("{prefix}/"))
                    })
                } else {
                    file.mime
                        .as_deref()
                        .is_some_and(|mime| mime.eq_ignore_ascii_case(rule))
                }
            })
        });
        if !type_ok {
            errors.push(FileValidationError::InvalidType {
                name: file.name.clone(),
            });
            continue;
        }
        if max_size.is_some_and(|limit| file.size > limit) {
            errors.push(FileValidationError::TooLarge {
                name: file.name.clone(),
                max_size: max_size.unwrap_or_default(),
            });
            continue;
        }
        valid.push(file.clone());
    }
    if !multiple {
        valid.truncate(1);
    } else if let Some(limit) = max_files
        && valid.len() > limit
    {
        errors.push(FileValidationError::TooMany { max_files: limit });
        valid.truncate(limit);
    }
    (valid, errors)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldStatusType {
    Error,
    Warning,
    Success,
}

#[derive(Clone, Debug)]
pub struct FileInput<'a> {
    id: Cow<'a, str>,
    label: Cow<'a, str>,
    placeholder: Cow<'a, str>,
    description: Option<Cow<'a, str>>,
    width: Option<f32>,
    disabled: bool,
    loading: bool,
    mode: FileInputMode,
    theme: Option<ThemeMode>,
    status: Option<(FieldStatusType, Cow<'a, str>)>,
    hidden_label: bool,
    multiple: bool,
}
impl<'a> FileInput<'a> {
    pub fn new(id: impl Into<Cow<'a, str>>, label: impl Into<Cow<'a, str>>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            placeholder: Cow::Borrowed("Choose file"),
            description: None,
            width: None,
            disabled: false,
            loading: false,
            mode: FileInputMode::Input,
            theme: None,
            status: None,
            hidden_label: false,
            multiple: false,
        }
    }
    pub fn placeholder(mut self, s: impl Into<Cow<'a, str>>) -> Self {
        self.placeholder = s.into();
        self
    }
    pub fn description(mut self, s: impl Into<Cow<'a, str>>) -> Self {
        self.description = Some(s.into());
        self
    }
    pub fn width(mut self, width: f32) -> Self {
        if width.is_finite() && width > 0.0 {
            self.width = Some(width);
        }
        self
    }
    pub fn disabled(mut self, yes: bool) -> Self {
        self.disabled = yes;
        self
    }
    pub fn loading(mut self, yes: bool) -> Self {
        self.loading = yes;
        self
    }
    pub fn mode(mut self, mode: FileInputMode) -> Self {
        self.mode = mode;
        self
    }
    pub fn multiple(mut self, yes: bool) -> Self {
        self.multiple = yes;
        self
    }
    pub fn hide_label(mut self, yes: bool) -> Self {
        self.hidden_label = yes;
        self
    }
    pub fn theme(mut self, theme: ThemeMode) -> Self {
        self.theme = Some(theme);
        self
    }
    pub fn status(mut self, kind: FieldStatusType, s: impl Into<Cow<'a, str>>) -> Self {
        self.status = Some((kind, s.into()));
        self
    }

    pub fn show(self, ui: &mut Ui, files: &[FileMeta]) -> FileInputResponse {
        let colors = self
            .theme
            .unwrap_or_else(|| ThemeMode::from_ui(ui))
            .colors();
        let width = self
            .width
            .unwrap_or(360.0)
            .min(ui.available_width())
            .max(1.0);
        let active = ui.is_enabled() && !self.disabled && !self.loading;
        let value = if files.is_empty() {
            if self.multiple && self.placeholder.as_ref() == "Choose file" {
                "Choose files".to_owned()
            } else {
                self.placeholder.as_ref().to_owned()
            }
        } else {
            files
                .iter()
                .map(|file| file.name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        };
        let content = ui.push_id(self.id.as_ref(), |ui| {
            ui.set_max_width(width);
            if !self.hidden_label {
                ui.label(egui::RichText::new(self.label.as_ref()).color(colors.primary));
            }
            if let Some(description) = self.description.as_deref() {
                ui.label(
                    egui::RichText::new(description)
                        .small()
                        .color(colors.secondary),
                );
            }
            let height = match self.mode {
                FileInputMode::Input => 40.0,
                FileInputMode::Dropzone => 112.0,
            };
            let (rect, trigger) =
                ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::click());
            trigger.widget_info(|| {
                egui::WidgetInfo::labeled(egui::Role::Button, active, self.label.as_ref())
            });
            let fill = if ui.visuals().dark_mode {
                Color32::from_rgb(28, 29, 32)
            } else {
                Color32::WHITE
            };
            ui.painter().rect(
                rect,
                8.0,
                fill,
                egui::Stroke::new(1.0, colors.emphasized_border),
                egui::StrokeKind::Inside,
            );
            if trigger.has_focus() {
                ui.painter().rect_stroke(
                    rect.expand(2.0),
                    9.0,
                    egui::Stroke::new(2.0, colors.accent),
                    egui::StrokeKind::Outside,
                );
            }
            let clip = rect.shrink2(Vec2::new(10.0, 5.0));
            ui.painter().with_clip_rect(clip).text(
                clip.left_center(),
                egui::Align2::LEFT_CENTER,
                &value,
                egui::FontId::proportional(13.0),
                if files.is_empty() {
                    colors.secondary
                } else {
                    colors.primary
                },
            );
            let mut clear_requested = false;
            if active && !files.is_empty() {
                let clear_rect = egui::Rect::from_min_size(
                    rect.right_top() + Vec2::new(-32.0, 6.0),
                    Vec2::new(26.0, 26.0),
                );
                let close = ui.interact(
                    clear_rect,
                    ui.make_persistent_id("file-clear"),
                    egui::Sense::click(),
                );
                close.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::Button, true, "Clear file")
                });
                let c = clear_rect.center();
                let stroke = egui::Stroke::new(1.5, colors.primary);
                ui.painter()
                    .line_segment([c + Vec2::new(-4.0, -4.0), c + Vec2::new(4.0, 4.0)], stroke);
                ui.painter()
                    .line_segment([c + Vec2::new(-4.0, 4.0), c + Vec2::new(4.0, -4.0)], stroke);
                clear_requested = close.clicked();
            }
            if let Some((kind, msg)) = self.status {
                let color = match kind {
                    FieldStatusType::Error => Color32::from_rgb(238, 135, 145),
                    FieldStatusType::Warning => Color32::from_rgb(226, 189, 116),
                    FieldStatusType::Success => Color32::from_rgb(148, 207, 153),
                };
                ui.colored_label(color, msg.as_ref());
            }
            (trigger, clear_requested)
        });
        let (trigger, clear_requested) = content.inner;
        FileInputResponse {
            group: content.response,
            trigger: trigger.clone(),
            choose_requested: active && trigger.clicked() && !clear_requested,
            clear_requested,
            busy: self.loading,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_selection_validates_extensions_and_sizes() {
        let files = [
            FileMeta::new("project.adf.json", 120),
            FileMeta::new("photo.png", 100),
        ];
        let (valid, errors) = validate_files(&files, Some(".json"), Some(500), Some(1), false);
        assert_eq!(valid.len(), 1);
        assert_eq!(valid[0].name, "project.adf.json");
        assert_eq!(errors.len(), 1);
    }
}
