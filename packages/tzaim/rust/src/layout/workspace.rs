
use super::{
    Preset, SplitSlot,
    dock::{Axis, DockNode, DockTree, DropTarget, NodeId, PanelId},
};
use crate::{
    Theme,
    components::{Tab, TabList, TabListPattern},
    gestures::DragGhost,
};
use egui::{Align, CursorIcon, Id, Layout, Pos2, Rect, Sense, Ui, UiBuilder, Vec2, pos2};
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct Region {
    pub node: NodeId,
    pub bounds: Rect,
    pub panels: Vec<PanelId>,
    pub active: PanelId,
}

#[derive(Clone, Copy, Debug)]
pub struct Divider {
    pub node: NodeId,
    pub after: usize,
    pub before_slot: NodeId,
    pub next_slot: NodeId,
    pub axis: Axis,
    pub bounds: Rect,
}

#[derive(Clone, Debug)]
pub struct WorkspacePlan {
    pub bounds: Rect,
    pub regions: Vec<Region>,
    pub dividers: Vec<Divider>,
    partitions: HashMap<NodeId, Vec<SplitSlot>>,
}

fn along(v: Vec2, axis: Axis) -> f32 {
    match axis {
        Axis::Horizontal => v.x,
        Axis::Vertical => v.y,
    }
}

fn minimums(
    node: &DockNode,
    divider: f32,
    group: &mut impl FnMut(NodeId, &[PanelId]) -> Vec2,
    out: &mut HashMap<NodeId, Vec2>,
) -> Option<Vec2> {
    let size = match node {
        DockNode::Tabs { id, panels, .. } => group(*id, panels),
        DockNode::Split { axis, slots, .. } => {
            let mut size = Vec2::ZERO;
            for slot in slots {
                let child = minimums(&slot.node, divider, group, out)?;
                match axis {
                    Axis::Horizontal => {
                        size.x += child.x;
                        size.y = size.y.max(child.y);
                    }
                    Axis::Vertical => {
                        size.x = size.x.max(child.x);
                        size.y += child.y;
                    }
                }
            }
            let extra = divider * (slots.len() - 1) as f32;
            match axis {
                Axis::Horizontal => size.x += extra,
                Axis::Vertical => size.y += extra,
            }
            size
        }
    };
    if !size.is_finite() || size.x <= 0.0 || size.y <= 0.0 {
        return None;
    }
    out.insert(node.id(), size);
    Some(size)
}

fn allocate(total: f64, minimum: &[f64], weight: &[f64]) -> Option<Vec<f64>> {
    if total < minimum.iter().sum::<f64>() {
        return None;
    }
    let mut remaining = total;
    let mut free = vec![true; weight.len()];
    let mut sizes = vec![0.0; weight.len()];
    loop {
        let sum: f64 = weight
            .iter()
            .zip(&free)
            .filter_map(|(w, free)| free.then_some(*w))
            .sum();
        if sum == 0.0 {
            break;
        }
        let blocked =
            (0..weight.len()).find(|&i| free[i] && remaining * (weight[i] / sum) < minimum[i]);
        if let Some(i) = blocked {
            sizes[i] = minimum[i];
            remaining -= sizes[i];
            free[i] = false;
        } else {
            for i in 0..weight.len() {
                if free[i] {
                    sizes[i] = remaining * (weight[i] / sum);
                }
            }
            break;
        }
    }
    Some(sizes)
}

fn axis_rect(bounds: Rect, axis: Axis, start: f32, end: f32) -> Rect {
    match axis {
        Axis::Horizontal => {
            Rect::from_min_max(pos2(start, bounds.top()), pos2(end, bounds.bottom()))
        }
        Axis::Vertical => Rect::from_min_max(pos2(bounds.left(), start), pos2(bounds.right(), end)),
    }
}

fn project(
    node: &DockNode,
    bounds: Rect,
    divider: f32,
    minimum: &HashMap<NodeId, Vec2>,
    plan: &mut WorkspacePlan,
) -> Option<()> {
    let min = minimum[&node.id()];
    if bounds.width() + 0.001 < min.x || bounds.height() + 0.001 < min.y {
        return None;
    }
    match node {
        DockNode::Tabs { id, panels, active } => plan.regions.push(Region {
            node: *id,
            bounds,
            panels: panels.clone(),
            active: *active,
        }),
        DockNode::Split { id, axis, slots } => {
            let mins: Vec<_> = slots
                .iter()
                .map(|slot| f64::from(along(minimum[&slot.node.id()], *axis)))
                .collect();
            let weights: Vec<_> = slots.iter().map(|slot| slot.weight).collect();
            let extent = f64::from(along(bounds.size(), *axis));
            let available = extent - f64::from(divider) * (slots.len() - 1) as f64;
            let sizes = allocate(available, &mins, &weights)?;
            let (start, end) = match axis {
                Axis::Horizontal => (bounds.left(), bounds.right()),
                Axis::Vertical => (bounds.top(), bounds.bottom()),
            };
            let mut cursor = f64::from(start);
            let mut edge = start;
            let mut measured = Vec::with_capacity(slots.len());
            for (i, slot) in slots.iter().enumerate() {
                cursor += sizes[i];
                let last = i + 1 == slots.len();
                let next = if last { end } else { cursor as f32 };
                let child = axis_rect(bounds, *axis, edge, next);
                if !child.is_positive() || !bounds.contains_rect(child) {
                    return None;
                }
                project(&slot.node, child, divider, minimum, plan)?;
                let actual = f64::from(along(child.size(), *axis));
                measured.push(SplitSlot {
                    extent: actual,
                    min: mins[i].min(actual),
                    max: available.max(actual),
                    hidden: false,
                    fixed: false,
                });
                if !last {
                    cursor += f64::from(divider);
                    edge = cursor as f32;
                    let handle = axis_rect(bounds, *axis, next, edge);
                    if !handle.is_positive() || !bounds.contains_rect(handle) {
                        return None;
                    }
                    plan.dividers.push(Divider {
                        node: *id,
                        after: i,
                        before_slot: slot.node.id(),
                        next_slot: slots[i + 1].node.id(),
                        axis: *axis,
                        bounds: handle,
                    });
                }
            }
            plan.partitions.insert(*id, measured);
        }
    }
    Some(())
}

pub fn plan_workspace(
    tree: &DockTree,
    bounds: Rect,
    divider: f32,
    mut group_minimum: impl FnMut(NodeId, &[PanelId]) -> Vec2,
) -> Option<WorkspacePlan> {
    if !bounds.is_finite() || !bounds.is_positive() || !divider.is_finite() || divider <= 0.0 {
        return None;
    }
    let mut plan = WorkspacePlan {
        bounds,
        regions: Vec::new(),
        dividers: Vec::new(),
        partitions: HashMap::new(),
    };
    if let Some(root) = tree.root() {
        let mut minimum = HashMap::new();
        minimums(root, divider, &mut group_minimum, &mut minimum)?;
        project(root, bounds, divider, &minimum, &mut plan)?;
    }
    Some(plan)
}

#[derive(Clone, Copy, Debug)]
pub enum WorkspaceDrop {
    Tabs {
        panel: PanelId,
        node: NodeId,
        index: usize,
    },
    Split {
        panel: PanelId,
        node: NodeId,
        axis: Axis,
        before: bool,
    },
}

impl WorkspaceDrop {
    pub fn apply(self, tree: &mut DockTree, fresh: Option<(NodeId, NodeId)>) -> bool {
        match self {
            Self::Tabs { panel, node, index } => {
                tree.move_panel(panel, DropTarget::Tabs { node, index })
            }
            Self::Split {
                panel,
                node,
                axis,
                before,
            } => fresh.is_some_and(|(split_id, group_id)| {
                tree.move_panel(
                    panel,
                    DropTarget::Split {
                        node,
                        split_id,
                        group_id,
                        axis,
                        before,
                        first_fraction: 0.5,
                    },
                )
            }),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct WorkspaceOptions {
    pub id: Id,
    pub size: Vec2,
    pub divider: f32,
    pub minimum_group: Vec2,
}

pub struct WorkspaceFrame {
    pub plan: WorkspacePlan,
    pub changed: bool,
    pub drop: Option<WorkspaceDrop>,
    #[cfg(test)]
    tab_targets: Vec<TabTargets>,
}

#[derive(Clone, Copy, Debug)]
struct ActiveDrag {
    panel: PanelId,
    ghost: DragGhost,
}

struct TabTargets {
    node: NodeId,
    group: Rect,
    tabs: Vec<(PanelId, Rect)>,
}

fn drop_at(
    plan: &WorkspacePlan,
    targets: &[TabTargets],
    panel: PanelId,
    pointer: Pos2,
) -> Option<(WorkspaceDrop, Rect)> {
    let region = plan.regions.iter().find(|r| r.bounds.contains(pointer))?;
    let tabs = targets.iter().find(|t| t.node == region.node)?;
    if tabs.group.contains(pointer) {
        let mut index = tabs
            .tabs
            .iter()
            .take_while(|(_, rect)| pointer.x >= rect.center().x)
            .count();
        if let Some(previous) = region.panels.iter().position(|p| *p == panel)
            && previous < index
        {
            index -= 1;
        }
        return Some((
            WorkspaceDrop::Tabs {
                panel,
                node: region.node,
                index,
            },
            tabs.group,
        ));
    }
    let r = region.bounds;
    let x = (pointer.x - r.left()) / r.width();
    let y = (pointer.y - r.top()) / r.height();
    let candidates = [
        (x, Axis::Horizontal, true),
        (1.0 - x, Axis::Horizontal, false),
        (y, Axis::Vertical, true),
        (1.0 - y, Axis::Vertical, false),
    ];
    let (distance, axis, before) = candidates.into_iter().min_by(|a, b| a.0.total_cmp(&b.0))?;
    if distance < 0.25 && !(region.panels.len() == 1 && region.panels[0] == panel) {
        let hint = match axis {
            Axis::Horizontal => {
                let middle = r.center().x;
                axis_rect(
                    r,
                    axis,
                    if before { r.left() } else { middle },
                    if before { middle } else { r.right() },
                )
            }
            Axis::Vertical => {
                let middle = r.center().y;
                axis_rect(
                    r,
                    axis,
                    if before { r.top() } else { middle },
                    if before { middle } else { r.bottom() },
                )
            }
        };
        Some((
            WorkspaceDrop::Split {
                panel,
                node: region.node,
                axis,
                before,
            },
            hint,
        ))
    } else {
        let index = region.panels.iter().filter(|p| **p != panel).count();
        Some((
            WorkspaceDrop::Tabs {
                panel,
                node: region.node,
                index,
            },
            region.bounds,
        ))
    }
}

pub fn show_workspace(
    ui: &mut Ui,
    tree: &mut DockTree,
    options: WorkspaceOptions,
    mut title: impl FnMut(PanelId) -> String,
    mut panel: impl FnMut(&mut Ui, PanelId),
) -> Option<WorkspaceFrame> {
    let drag_id = options.id.with("tab-drag");
    if !options.size.is_finite() || options.size.x <= 0.0 || options.size.y <= 0.0 {
        ui.ctx().data_mut(|data| data.remove::<ActiveDrag>(drag_id));
        return None;
    }
    let (bounds, _) = ui.allocate_exact_size(options.size, Sense::hover());
    let Some(plan) = plan_workspace(tree, bounds, options.divider, |_, _| options.minimum_group)
    else {
        ui.ctx().data_mut(|data| data.remove::<ActiveDrag>(drag_id));
        return None;
    };
    let theme = Theme::from_ui(ui);
    let mut drag = ui.ctx().data(|data| data.get_temp::<ActiveDrag>(drag_id));
    let mut targets = Vec::new();
    let mut changed = false;
    for region in &plan.regions {
        let mut group = ui.new_child(
            UiBuilder::new()
                .scope_id(options.id.with(("group", region.node.0)))
                .max_rect(region.bounds)
                .layout(Layout::top_down(Align::Min)),
        );
        group.set_clip_rect(ui.clip_rect().intersect(region.bounds));
        group.set_width(region.bounds.width());
        Preset::Structure.apply(group.spacing_mut());
        group
            .painter()
            .rect_filled(region.bounds, 0.0, theme.workspace);
        let mut active = region.active.0.to_string();
        let response = TabList::new("workspace-tabs", "Workspace tabs")
            .pattern(TabListPattern::Tabs)
            .draggable(true)
            .tabs(
                region
                    .panels
                    .iter()
                    .map(|p| Tab::new(p.0.to_string(), title(*p))),
            )
            .show(&mut group, &mut active);
        let chosen = active
            .parse::<u64>()
            .ok()
            .map(PanelId)
            .unwrap_or(region.active);
        changed |= tree.activate(region.node, chosen);
        let mut tabs = Vec::new();
        for (p, response) in region.panels.iter().zip(&response.tabs) {
            tabs.push((*p, response.rect));
            if response.drag_started_by(egui::PointerButton::Primary)
                && let Some(pointer) = ui.input(|i| i.pointer.interact_pos())
            {
                drag = Some(ActiveDrag {
                    panel: *p,
                    ghost: DragGhost::new(response.rect, pointer, ui.input(|i| i.time)),
                });
            }
        }
        targets.push(TabTargets {
            node: region.node,
            group: response.group.rect,
            tabs,
        });
        let top = response
            .group
            .rect
            .bottom()
            .clamp(region.bounds.top(), region.bounds.bottom());
        let area = Rect::from_min_max(pos2(region.bounds.left(), top), region.bounds.max);
        if area.is_positive() {
            let mut content = ui.new_child(
                UiBuilder::new()
                    .scope_id(options.id.with(("panel", chosen.0)))
                    .max_rect(area)
                    .layout(Layout::top_down(Align::Min)),
            );
            content.set_clip_rect(ui.clip_rect().intersect(area));
            content.set_width(area.width());
            content.set_height(area.height());
            Preset::Controls.apply(content.spacing_mut());
            panel(&mut content, chosen);
        }
    }
    for divider in &plan.dividers {
        let response = ui
            .interact(
                divider.bounds,
                options.id.with((
                    "divider",
                    divider.node.0,
                    divider.before_slot.0,
                    divider.next_slot.0,
                )),
                Sense::drag(),
            )
            .on_hover_cursor(match divider.axis {
                Axis::Horizontal => CursorIcon::ResizeHorizontal,
                Axis::Vertical => CursorIcon::ResizeVertical,
            });
        ui.painter().rect_filled(
            divider.bounds,
            0.0,
            if response.hovered() || response.dragged() {
                theme.focus
            } else {
                theme.rail_rim
            },
        );
        let delta = along(response.drag_delta(), divider.axis);
        if delta != 0.0 {
            changed |= tree.resize(
                divider.node,
                &plan.partitions[&divider.node],
                divider.after,
                f64::from(delta),
            );
        }
    }
    let mut drop = None;
    if let Some(current) = drag {
        let pointer = ui.input(|i| i.pointer.interact_pos());
        let released = ui.input(|i| i.pointer.button_released(egui::PointerButton::Primary));
        let cancelled = ui.input(|i| i.key_pressed(egui::Key::Escape));
        if cancelled
            || !plan
                .regions
                .iter()
                .any(|r| r.panels.contains(&current.panel))
        {
            drag = None;
        } else if released {
            drop = pointer.and_then(|p| drop_at(&plan, &targets, current.panel, p).map(|v| v.0));
            drag = None;
        } else if let Some(pointer) = pointer {
            if let Some((_, hint)) = drop_at(&plan, &targets, current.panel, pointer) {
                ui.painter()
                    .rect_filled(hint, 0.0, theme.focus.gamma_multiply(0.2));
            }
            current.ghost.paint(
                ui,
                pointer,
                &title(current.panel),
                theme.workspace,
                theme.ink,
                8,
            );
        } else {
            drag = None;
        }
    }
    ui.ctx().data_mut(|data| {
        if let Some(drag) = drag {
            data.insert_temp(drag_id, drag);
        } else {
            data.remove::<ActiveDrag>(drag_id);
        }
    });
    if changed || drag.is_some() {
        ui.ctx().request_repaint();
    }
    Some(WorkspaceFrame {
        plan,
        changed,
        drop,
        #[cfg(test)]
        tab_targets: targets,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::dock::Slot;
    use egui::vec2;

    fn group(id: u64) -> DockNode {
        DockNode::Tabs {
            id: NodeId(id),
            panels: vec![PanelId(id)],
            active: PanelId(id),
        }
    }

    fn tree() -> DockTree {
        DockTree::from_root(Some(DockNode::Split {
            id: NodeId(10),
            axis: Axis::Horizontal,
            slots: vec![
                Slot {
                    weight: 1.0,
                    node: group(1),
                },
                Slot {
                    weight: 1.0,
                    node: group(2),
                },
                Slot {
                    weight: 1.0,
                    node: group(3),
                },
            ],
        }))
        .unwrap()
    }

    #[test]
    fn native_partition_is_flush_and_rejects_impossible_minimums() {
        let tree = tree();
        let root = Rect::from_min_size(pos2(11.0, 17.0), vec2(304.0, 100.0));
        let plan = plan_workspace(&tree, root, 2.0, |_, _| vec2(20.0, 50.0)).unwrap();
        let mut all: Vec<_> = plan.regions.iter().map(|r| r.bounds).collect();
        all.extend(plan.dividers.iter().map(|d| d.bounds));
        assert_eq!(all.len(), 5);
        for (i, rect) in all.iter().enumerate() {
            assert!(root.contains_rect(*rect));
            assert!(all[..i].iter().all(|r| !r.intersect(*rect).is_positive()));
        }
        assert_eq!(all.iter().map(|r| r.area()).sum::<f32>(), root.area());
        assert!(plan_workspace(&tree, root, 2.0, |_, _| vec2(110.0, 50.0)).is_none());
    }

    #[test]
    fn native_workspace_draws_each_active_panel_once_and_keeps_identity_on_move() {
        let ctx = egui::Context::default();
        let mut tree = tree();
        let mut first = HashMap::new();
        let mut second = HashMap::new();
        for (step, seen) in [(0, &mut first), (1, &mut second)] {
            if step == 1 {
                assert!(
                    WorkspaceDrop::Tabs {
                        panel: PanelId(3),
                        node: NodeId(1),
                        index: 1
                    }
                    .apply(&mut tree, None)
                );
            }
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                seen.clear();
                let frame = show_workspace(
                    ui,
                    &mut tree,
                    WorkspaceOptions {
                        id: Id::unique("workspace-fixture"),
                        size: vec2(600.0, 240.0),
                        divider: 4.0,
                        minimum_group: vec2(60.0, 80.0),
                    },
                    |p| format!("Panel {}", p.0),
                    |ui, p| {
                        assert!(seen.insert(p, ui.scope_id()).is_none());
                        ui.label(format!("Content {}", p.0));
                    },
                )
                .unwrap();
                assert_eq!(frame.plan.regions.len(), seen.len());
            });
            assert!(!output.shapes.is_empty());
            output.textures_delta.clear();
        }
        assert_eq!(first.len(), 3);
        assert_eq!(second.len(), 2);
        assert_eq!(first[&PanelId(3)], second[&PanelId(3)]);
        assert_eq!(first[&PanelId(2)], second[&PanelId(2)]);
    }

    #[test]
    fn drop_preview_resolves_tab_order_and_edge_split() {
        let tree = tree();
        let plan = plan_workspace(
            &tree,
            Rect::from_min_size(Pos2::ZERO, vec2(304.0, 100.0)),
            2.0,
            |_, _| vec2(20.0, 40.0),
        )
        .unwrap();
        let r = &plan.regions[0];
        let targets = [TabTargets {
            node: r.node,
            group: Rect::from_min_size(r.bounds.min, vec2(100.0, 32.0)),
            tabs: vec![(
                PanelId(1),
                Rect::from_min_size(r.bounds.min, vec2(50.0, 32.0)),
            )],
        }];
        let (drop, _) = drop_at(&plan, &targets, PanelId(2), pos2(70.0, 12.0)).unwrap();
        assert!(matches!(
            drop,
            WorkspaceDrop::Tabs {
                node: NodeId(1),
                index: 1,
                ..
            }
        ));
        let (drop, _) = drop_at(&plan, &targets, PanelId(2), pos2(3.0, 65.0)).unwrap();
        assert!(matches!(
            drop,
            WorkspaceDrop::Split {
                node: NodeId(1),
                axis: Axis::Horizontal,
                before: true,
                ..
            }
        ));
    }

    fn run_pointer_frame(
        ctx: &egui::Context,
        tree: &mut DockTree,
        events: Vec<egui::Event>,
    ) -> WorkspaceFrame {
        let mut frame = None;
        let input = egui::RawInput {
            events,
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            frame = show_workspace(
                ui,
                tree,
                WorkspaceOptions {
                    id: Id::unique("pointer-workspace-fixture"),
                    size: vec2(600.0, 240.0),
                    divider: 4.0,
                    minimum_group: vec2(60.0, 80.0),
                },
                |p| format!("Panel {}", p.0),
                |ui, p| {
                    ui.label(format!("Content {}", p.0));
                },
            );
        });
        output.textures_delta.clear();
        frame.unwrap()
    }

    fn primary(pos: Pos2, pressed: bool) -> egui::Event {
        egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        }
    }

    #[test]
    fn native_pointer_resize_and_tab_drop_are_bound_to_existing_hit_regions() {
        let ctx = egui::Context::default();
        let mut tree = tree();
        let initial = run_pointer_frame(&ctx, &mut tree, vec![]);
        let width = initial.plan.regions[0].bounds.width();
        let handle = initial.plan.dividers[0].bounds.center();
        run_pointer_frame(&ctx, &mut tree, vec![egui::Event::PointerMoved(handle)]);
        run_pointer_frame(&ctx, &mut tree, vec![primary(handle, true)]);
        let shifted = handle + vec2(20.0, 0.0);
        let resizing = run_pointer_frame(&ctx, &mut tree, vec![egui::Event::PointerMoved(shifted)]);
        assert!(resizing.changed);
        let resized = run_pointer_frame(&ctx, &mut tree, vec![primary(shifted, false)]);
        assert!((resized.plan.regions[0].bounds.width() - width - 20.0).abs() < 0.01);

        let source = resized.tab_targets[0].tabs[0].1.center();
        let destination = resized.tab_targets[1].tabs[0].1.center();
        run_pointer_frame(&ctx, &mut tree, vec![egui::Event::PointerMoved(source)]);
        run_pointer_frame(&ctx, &mut tree, vec![primary(source, true)]);
        run_pointer_frame(
            &ctx,
            &mut tree,
            vec![egui::Event::PointerMoved(destination)],
        );
        let released = run_pointer_frame(&ctx, &mut tree, vec![primary(destination, false)]);
        let intent = released
            .drop
            .expect("native tab release must produce a drop intent");
        assert!(matches!(
            intent,
            WorkspaceDrop::Tabs {
                panel: PanelId(1),
                node: NodeId(2),
                ..
            }
        ));
        assert!(intent.apply(&mut tree, None));
        let moved = run_pointer_frame(&ctx, &mut tree, vec![]);
        assert_eq!(moved.plan.regions.len(), 2);
        assert!(moved.plan.regions[0].panels.contains(&PanelId(1)));
        assert_eq!(moved.plan.regions[0].active, PanelId(1));
    }
}
