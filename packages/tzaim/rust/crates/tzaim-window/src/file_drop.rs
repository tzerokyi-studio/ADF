use std::collections::HashSet;
use std::path::PathBuf;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct DropFrame {
    pub paths: Vec<PathBuf>,
    pub hovering: bool,
}

impl DropFrame {
    fn merge(&mut self, other: Self) {
        self.hovering |= other.hovering;
        let mut seen: HashSet<_> = self.paths.iter().cloned().collect();
        self.paths.extend(
            other
                .paths
                .into_iter()
                .filter(|path| seen.insert(path.clone())),
        );
    }
}

pub fn take_egui(ctx: &egui::Context) -> DropFrame {
    ctx.input_mut(|input| {
        let mut seen = HashSet::new();
        let paths = std::mem::take(&mut input.raw.dropped_files)
            .into_iter()
            .map(|file| file.path().to_path_buf())
            .filter(|path| !path.as_os_str().is_empty() && seen.insert(path.clone()))
            .collect();
        DropFrame {
            paths,
            hovering: !input.raw.hovered_files.is_empty(),
        }
    })
}

#[cfg(all(target_os = "linux", feature = "wayland-drop"))]
#[path = "file_drop_wayland.rs"]
mod wayland;

#[derive(Default)]
pub struct FileDrop {
    #[cfg(all(target_os = "linux", feature = "wayland-drop"))]
    wayland: Option<wayland::Receiver>,
}

impl FileDrop {
    #[cfg(all(target_os = "linux", feature = "wayland-drop"))]
    pub unsafe fn attach_wayland(
        &mut self,
        window: &(impl raw_window_handle::HasDisplayHandle + raw_window_handle::HasWindowHandle),
    ) -> Result<bool, String> {
        self.detach();
        self.wayland = unsafe { wayland::Receiver::attach(window)? };
        Ok(self.wayland.is_some())
    }

    pub fn detach(&mut self) {
        #[cfg(all(target_os = "linux", feature = "wayland-drop"))]
        {
            self.wayland = None;
        }
    }

    pub fn take(&mut self, ctx: &egui::Context) -> DropFrame {
        let mut frame = take_egui(ctx);
        #[cfg(all(target_os = "linux", feature = "wayland-drop"))]
        if let Some(receiver) = &mut self.wayland {
            match receiver.poll() {
                Ok(native) => {
                    frame.merge(native);
                    ctx.request_repaint_after(std::time::Duration::from_millis(75));
                }
                Err(error) => {
                    eprintln!("tzaim: native Wayland file drop: {error}");
                    self.detach();
                }
            }
        }
        #[cfg(not(all(target_os = "linux", feature = "wayland-drop")))]
        frame.merge(DropFrame::default());
        frame
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn merge_preserves_order_and_deduplicates() {
        let mut frame = DropFrame {
            paths: vec!["a".into(), "b".into()],
            hovering: false,
        };
        frame.merge(DropFrame {
            paths: vec!["b".into(), "c".into()],
            hovering: true,
        });
        assert_eq!(
            frame.paths,
            vec![PathBuf::from("a"), PathBuf::from("b"), PathBuf::from("c")]
        );
        assert!(frame.hovering);
    }
}
