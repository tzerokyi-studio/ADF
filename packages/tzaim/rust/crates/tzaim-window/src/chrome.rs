#![forbid(unsafe_code)]
use egui;

pub const ROOT_RADIUS: f32 = 15.0;
pub const RESIZE_EDGE: f32 = 10.0;
const TITLE_DOUBLE_CLICK_SECONDS: f64 = 0.36;
const TITLE_DOUBLE_CLICK_DISTANCE_PT: f32 = 7.0;

pub type Zone = (egui::Rect, egui::ResizeDirection, egui::CursorIcon);

pub fn resize_zones(rect: egui::Rect, edge: f32) -> [Zone; 8] {
    let edge = edge
        .max(0.0)
        .min(rect.width().max(0.0) * 0.5)
        .min(rect.height().max(0.0) * 0.5);
    use egui::CursorIcon as Cur;
    use egui::ResizeDirection as Dir;
    let (l, t, r, b) = (rect.left(), rect.top(), rect.right(), rect.bottom());
    [
        (
            egui::Rect::from_min_max(egui::pos2(l, t), egui::pos2(l + edge, t + edge)),
            Dir::NorthWest,
            Cur::ResizeNwSe,
        ),
        (
            egui::Rect::from_min_max(egui::pos2(l + edge, t), egui::pos2(r - edge, t + edge)),
            Dir::North,
            Cur::ResizeVertical,
        ),
        (
            egui::Rect::from_min_max(egui::pos2(r - edge, t), egui::pos2(r, t + edge)),
            Dir::NorthEast,
            Cur::ResizeNeSw,
        ),
        (
            egui::Rect::from_min_max(egui::pos2(r - edge, t + edge), egui::pos2(r, b - edge)),
            Dir::East,
            Cur::ResizeHorizontal,
        ),
        (
            egui::Rect::from_min_max(egui::pos2(r - edge, b - edge), egui::pos2(r, b)),
            Dir::SouthEast,
            Cur::ResizeNwSe,
        ),
        (
            egui::Rect::from_min_max(egui::pos2(l + edge, b - edge), egui::pos2(r - edge, b)),
            Dir::South,
            Cur::ResizeVertical,
        ),
        (
            egui::Rect::from_min_max(egui::pos2(l, b - edge), egui::pos2(l + edge, b)),
            Dir::SouthWest,
            Cur::ResizeNeSw,
        ),
        (
            egui::Rect::from_min_max(egui::pos2(l, t + edge), egui::pos2(l + edge, b - edge)),
            Dir::West,
            Cur::ResizeHorizontal,
        ),
    ]
}

pub fn native_title_double_press(
    previous: Option<(f64, egui::Pos2)>,
    time: f64,
    at: egui::Pos2,
) -> bool {
    previous.is_some_and(|(last_time, last_pos)| {
        let interval = time - last_time;
        (0.0..=TITLE_DOUBLE_CLICK_SECONDS).contains(&interval)
            && last_pos.distance_sq(at)
                <= TITLE_DOUBLE_CLICK_DISTANCE_PT * TITLE_DOUBLE_CLICK_DISTANCE_PT
    })
}

pub fn hand_off_native_grab(ctx: &egui::Context) {
    ctx.input_mut(|i| i.pointer = egui::PointerState::default());
    ctx.stop_dragging();
}

pub fn restore_or_maximize(maximized: bool, fullscreen: bool) -> egui::ViewportCommand {
    if fullscreen {
        egui::ViewportCommand::Fullscreen(false)
    } else {
        egui::ViewportCommand::Maximized(!maximized)
    }
}

pub fn fills_screen(ctx: &egui::Context) -> bool {
    ctx.input(|i| {
        let v = i.viewport();
        v.maximized.unwrap_or(false) || v.fullscreen.unwrap_or(false)
    })
}

pub fn free_drag_regions(base: egui::Rect, occupied: &[egui::Rect], gap: f32) -> Vec<egui::Rect> {
    if !base.is_positive() {
        return Vec::new();
    }
    let mut blocked: Vec<_> = occupied
        .iter()
        .filter(|r| r.is_positive() && r.bottom() > base.top() && r.top() < base.bottom())
        .map(|r| {
            (
                (r.left() - gap.max(0.0)).max(base.left()),
                (r.right() + gap.max(0.0)).min(base.right()),
            )
        })
        .filter(|(l, r)| r > l)
        .collect();
    blocked.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut left = base.left();
    let mut result = Vec::new();
    for (a, b) in blocked {
        if a > left + 3.0 {
            result.push(egui::Rect::from_min_max(
                egui::pos2(left, base.top()),
                egui::pos2(a, base.bottom()),
            ));
        }
        left = left.max(b);
    }
    if base.right() > left + 3.0 {
        result.push(egui::Rect::from_min_max(
            egui::pos2(left, base.top()),
            base.max,
        ));
    }
    result
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TitleAction {
    None,
    DoublePress,
}

pub fn title_drag(ui: &egui::Ui, regions: &[egui::Rect], enabled: bool) -> TitleAction {
    if !enabled {
        return TitleAction::None;
    }
    for (index, drag) in regions.iter().enumerate() {
        if drag.is_positive() {
            ui.interact(
                *drag,
                ui.make_persistent_id(("window-drag", index)),
                egui::Sense::click_and_drag(),
            );
        }
    }
    let press = ui.input(|i| {
        if !i.pointer.button_pressed(egui::PointerButton::Primary) {
            return None;
        }
        i.pointer
            .interact_pos()
            .filter(|p| regions.iter().any(|r| r.is_positive() && r.contains(*p)))
            .map(|p| (i.time, p))
    });
    let Some((time, pos)) = press else {
        return TitleAction::None;
    };
    let ctx = ui.ctx();
    let id = ui.make_persistent_id("window-drag-last-press");
    let double = ctx.data_mut(|data| {
        let previous = data.get_temp::<(f64, egui::Pos2)>(id);
        let double = native_title_double_press(previous, time, pos);
        if double {
            data.remove::<(f64, egui::Pos2)>(id);
        } else {
            data.insert_temp(id, (time, pos));
        }
        double
    });
    if double {
        ctx.stop_dragging();
        TitleAction::DoublePress
    } else {
        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
        hand_off_native_grab(ctx);
        TitleAction::None
    }
}

pub fn resize_edges(ui: &egui::Ui, root: egui::Rect, edge: f32, enabled: bool) {
    if !enabled || !root.is_positive() {
        return;
    }
    for (index, (rect, direction, cursor)) in resize_zones(root, edge).into_iter().enumerate() {
        if !rect.is_positive() {
            continue;
        }
        let response = ui
            .interact(
                rect,
                ui.make_persistent_id(("window-resize", index)),
                egui::Sense::drag(),
            )
            .on_hover_cursor(cursor);
        if response.drag_started() {
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::BeginResize(direction));
            hand_off_native_grab(ui.ctx());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn resize_zones_fit_both_normal_and_tiny_windows() {
        for (w, h) in [(420.0, 300.0), (960.0, 640.0), (14.0, 15.0)] {
            let root = egui::Rect::from_min_size(egui::pos2(13.0, 7.0), egui::vec2(w, h));
            let all = resize_zones(root, RESIZE_EDGE);
            for (i, (a, _, _)) in all.iter().enumerate() {
                assert!(root.contains(a.min) && root.contains(a.max));
                if w > 20.0 {
                    assert!(a.is_positive());
                }
                for (b, _, _) in all.iter().skip(i + 1) {
                    assert!(!a.intersect(*b).is_positive());
                }
            }
        }
    }
    #[test]
    fn free_regions_respect_actual_occupied_geometry() {
        let base = egui::Rect::from_min_max(egui::pos2(18.0, 10.0), egui::pos2(360.0, 38.0));
        let blocked = [
            egui::Rect::from_min_max(egui::pos2(190.0, 0.0), egui::pos2(220.0, 40.0)),
            egui::Rect::from_min_max(egui::pos2(40.0, 12.0), egui::pos2(130.0, 37.0)),
            egui::Rect::from_min_max(egui::pos2(110.0, 12.0), egui::pos2(150.0, 37.0)),
        ];
        let free = free_drag_regions(base, &blocked, 3.0);
        assert_eq!(free.len(), 3);
        assert_eq!((free[0].left(), free[0].right()), (18.0, 37.0));
        assert_eq!((free[1].left(), free[1].right()), (153.0, 187.0));
        assert_eq!((free[2].left(), free[2].right()), (223.0, 360.0));
    }
    #[test]
    fn press_pair_and_restore_contract() {
        let p = egui::pos2(20.0, 14.0);
        assert!(native_title_double_press(Some((1.0, p)), 1.22, p));
        assert!(!native_title_double_press(Some((1.0, p)), 1.4, p));
        assert!(!native_title_double_press(
            Some((1.0, p)),
            1.2,
            p + egui::vec2(8.0, 0.0)
        ));
        assert!(matches!(
            restore_or_maximize(true, true),
            egui::ViewportCommand::Fullscreen(false)
        ));
    }
    #[test]
    fn compositor_handoff_clears_stale_pointer() {
        let ctx = egui::Context::default();
        let p = egui::pos2(30.0, 21.0);
        ctx.begin_pass(egui::RawInput {
            events: vec![
                egui::Event::PointerMoved(p),
                egui::Event::PointerButton {
                    pos: p,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::default(),
                },
            ],
            ..Default::default()
        });
        ctx.set_dragged_id(egui::Id::unique("native-grab"));
        hand_off_native_grab(&ctx);
        assert!(!ctx.input(|i| i.pointer.any_down()));
        assert!(ctx.dragged_id().is_none());
        ctx.end_pass().drop_without_applying_deltas();
    }
}
