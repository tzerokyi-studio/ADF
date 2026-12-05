
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NodeId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PanelId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    Horizontal,
    Vertical,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Slot {
    pub weight: f64,
    pub node: DockNode,
}

#[derive(Clone, Debug, PartialEq)]
pub enum DockNode {
    Tabs {
        id: NodeId,
        panels: Vec<PanelId>,
        active: PanelId,
    },
    Split {
        id: NodeId,
        axis: Axis,
        slots: Vec<Slot>,
    },
}

impl DockNode {
    pub fn id(&self) -> NodeId {
        match self {
            Self::Tabs { id, .. } | Self::Split { id, .. } => *id,
        }
    }

    fn find_mut(&mut self, target: NodeId) -> Option<&mut Self> {
        if self.id() == target {
            return Some(self);
        }
        match self {
            Self::Tabs { .. } => None,
            Self::Split { slots, .. } => {
                slots.iter_mut().find_map(|slot| slot.node.find_mut(target))
            }
        }
    }

    fn validate(
        &self,
        nodes: &mut HashSet<NodeId>,
        panels: &mut HashSet<PanelId>,
        depth: usize,
    ) -> bool {
        if depth > 128 || !nodes.insert(self.id()) {
            return false;
        }
        match self {
            Self::Tabs {
                panels: tabs,
                active,
                ..
            } => tabs.contains(active) && tabs.iter().all(|p| panels.insert(*p)),
            Self::Split { slots, .. } => {
                slots.len() >= 2
                    && slots.iter().map(|s| s.weight).sum::<f64>().is_finite()
                    && slots.iter().all(|s| {
                        s.weight.is_finite()
                            && s.weight > 0.0
                            && s.node.validate(nodes, panels, depth + 1)
                    })
            }
        }
    }

    fn detach(&mut self, panel: PanelId) -> bool {
        match self {
            Self::Tabs { panels, active, .. } => {
                let Some(index) = panels.iter().position(|p| *p == panel) else {
                    return false;
                };
                panels.remove(index);
                if *active == panel && !panels.is_empty() {
                    *active = panels[index.min(panels.len() - 1)];
                }
                true
            }
            Self::Split { slots, .. } => slots.iter_mut().any(|s| s.node.detach(panel)),
        }
    }

    fn compact(self) -> Option<Self> {
        match self {
            Self::Tabs { ref panels, .. } if panels.is_empty() => None,
            Self::Tabs { .. } => Some(self),
            Self::Split { id, axis, slots } => {
                let mut out = Vec::new();
                for slot in slots {
                    let Some(node) = slot.node.compact() else {
                        continue;
                    };
                    match node {
                        Self::Split {
                            axis: inner, slots, ..
                        } if inner == axis => {
                            let total: f64 = slots.iter().map(|s| s.weight).sum();
                            out.extend(slots.into_iter().map(|s| Slot {
                                weight: slot.weight * (s.weight / total),
                                node: s.node,
                            }));
                        }
                        node => out.push(Slot {
                            weight: slot.weight,
                            node,
                        }),
                    }
                }
                match out.len() {
                    0 => None,
                    1 => Some(out.pop().unwrap().node),
                    _ => Some(Self::Split {
                        id,
                        axis,
                        slots: out,
                    }),
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DropTarget {
    Tabs { node: NodeId, index: usize },
    Split {
        node: NodeId,
        split_id: NodeId,
        group_id: NodeId,
        axis: Axis,
        before: bool,
        first_fraction: f64,
    },
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DockTree {
    root: Option<DockNode>,
}

impl DockTree {
    pub fn from_root(root: Option<DockNode>) -> Option<Self> {
        let mut tree = Self { root };
        if !tree.valid() {
            return None;
        }
        tree.root = tree.root.take().and_then(DockNode::compact);
        tree.valid().then_some(tree)
    }

    pub fn root(&self) -> Option<&DockNode> {
        self.root.as_ref()
    }

    fn valid(&self) -> bool {
        self.root
            .as_ref()
            .is_none_or(|root| root.validate(&mut HashSet::new(), &mut HashSet::new(), 0))
    }

    fn ids(&self) -> (HashSet<NodeId>, HashSet<PanelId>) {
        let mut nodes = HashSet::new();
        let mut panels = HashSet::new();
        if let Some(root) = &self.root {
            let valid = root.validate(&mut nodes, &mut panels, 0);
            debug_assert!(valid);
        }
        (nodes, panels)
    }

    fn apply_insert(
        &mut self,
        panel: PanelId,
        target: DropTarget,
        reserved: &HashSet<NodeId>,
    ) -> bool {
        let Some(root) = self.root.as_mut() else {
            return false;
        };
        match target {
            DropTarget::Tabs { node, index } => {
                let Some(DockNode::Tabs { panels, active, .. }) = root.find_mut(node) else {
                    return false;
                };
                if index > panels.len() {
                    return false;
                }
                panels.insert(index, panel);
                *active = panel;
            }
            DropTarget::Split {
                node,
                split_id,
                group_id,
                axis,
                before,
                first_fraction,
            } => {
                if split_id == group_id
                    || reserved.contains(&split_id)
                    || reserved.contains(&group_id)
                    || !(0.0 < first_fraction && first_fraction < 1.0)
                {
                    return false;
                }
                let Some(destination) = root.find_mut(node) else {
                    return false;
                };
                if matches!(destination, DockNode::Tabs { panels, .. } if panels.is_empty()) {
                    return false;
                }
                let group = DockNode::Tabs {
                    id: group_id,
                    panels: vec![panel],
                    active: panel,
                };
                let old = destination.clone();
                let (first, second) = if before { (group, old) } else { (old, group) };
                *destination = DockNode::Split {
                    id: split_id,
                    axis,
                    slots: vec![
                        Slot {
                            weight: first_fraction,
                            node: first,
                        },
                        Slot {
                            weight: 1.0 - first_fraction,
                            node: second,
                        },
                    ],
                };
            }
        }
        true
    }

    fn commit(&mut self, mut next: Self, expected: &HashSet<PanelId>) -> bool {
        next.root = next.root.take().and_then(DockNode::compact);
        if !next.valid() || next == *self || next.ids().1 != *expected {
            return false;
        }
        *self = next;
        true
    }

    pub fn open(&mut self, node: NodeId, panel: PanelId) -> bool {
        if self.root.is_some() {
            return false;
        }
        self.root = Some(DockNode::Tabs {
            id: node,
            panels: vec![panel],
            active: panel,
        });
        true
    }

    pub fn insert_panel(&mut self, panel: PanelId, target: DropTarget) -> bool {
        let (nodes, mut panels) = self.ids();
        if !panels.insert(panel) {
            return false;
        }
        let mut next = self.clone();
        next.apply_insert(panel, target, &nodes) && self.commit(next, &panels)
    }

    pub fn move_panel(&mut self, panel: PanelId, target: DropTarget) -> bool {
        let (nodes, panels) = self.ids();
        if !panels.contains(&panel) {
            return false;
        }
        let mut next = self.clone();
        if !next.root.as_mut().is_some_and(|root| root.detach(panel)) {
            return false;
        }
        next.apply_insert(panel, target, &nodes) && self.commit(next, &panels)
    }

    pub fn remove_panel(&mut self, panel: PanelId) -> bool {
        let (_, mut panels) = self.ids();
        if !panels.remove(&panel) {
            return false;
        }
        let mut next = self.clone();
        if !next.root.as_mut().is_some_and(|root| root.detach(panel)) {
            return false;
        }
        self.commit(next, &panels)
    }

    pub fn activate(&mut self, node: NodeId, panel: PanelId) -> bool {
        let Some(DockNode::Tabs { panels, active, .. }) =
            self.root.as_mut().and_then(|root| root.find_mut(node))
        else {
            return false;
        };
        if !panels.contains(&panel) || *active == panel {
            return false;
        }
        *active = panel;
        true
    }

    pub fn resize(
        &mut self,
        node: NodeId,
        measured: &[super::SplitSlot],
        after: usize,
        delta: f64,
    ) -> bool {
        let Some(DockNode::Split { slots, .. }) =
            self.root.as_mut().and_then(|root| root.find_mut(node))
        else {
            return false;
        };
        if measured.len() != slots.len() || measured.iter().any(|s| s.hidden) {
            return false;
        }
        let Some(sizes) = super::resize_partition(measured, after, delta) else {
            return false;
        };
        if sizes.iter().any(|s| *s <= 0.0)
            || sizes.iter().copied().eq(measured.iter().map(|s| s.extent))
            || !sizes.iter().sum::<f64>().is_finite()
        {
            return false;
        }
        for (slot, size) in slots.iter_mut().zip(sizes) {
            slot.weight = size;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tabs(id: u64, panels: &[u64], active: u64) -> DockNode {
        DockNode::Tabs {
            id: NodeId(id),
            panels: panels.iter().copied().map(PanelId).collect(),
            active: PanelId(active),
        }
    }

    fn slot(weight: f64, node: DockNode) -> Slot {
        Slot { weight, node }
    }

    fn fixture() -> DockTree {
        DockTree::from_root(Some(DockNode::Split {
            id: NodeId(10),
            axis: Axis::Horizontal,
            slots: vec![slot(0.5, tabs(1, &[1, 2], 2)), slot(0.5, tabs(2, &[3], 3))],
        }))
        .unwrap()
    }

    #[test]
    fn moving_last_panel_collapses_source_and_keeps_destination_id() {
        let mut tree = fixture();
        assert!(tree.move_panel(
            PanelId(3),
            DropTarget::Tabs {
                node: NodeId(1),
                index: 1
            }
        ));
        assert_eq!(tree.root(), Some(&tabs(1, &[1, 3, 2], 3)));
        assert!(tree.activate(NodeId(1), PanelId(2)));
        assert_eq!(tree.root(), Some(&tabs(1, &[1, 3, 2], 2)));
    }

    #[test]
    fn invalid_targets_and_duplicate_ids_are_atomic_noops() {
        let mut tree = fixture();
        let baseline = tree.clone();
        assert!(!tree.move_panel(
            PanelId(2),
            DropTarget::Tabs {
                node: NodeId(99),
                index: 0
            }
        ));
        assert!(!tree.move_panel(
            PanelId(2),
            DropTarget::Tabs {
                node: NodeId(2),
                index: 99
            }
        ));
        assert!(!tree.move_panel(
            PanelId(2),
            DropTarget::Split {
                node: NodeId(2),
                split_id: NodeId(10),
                group_id: NodeId(4),
                axis: Axis::Vertical,
                before: true,
                first_fraction: 0.5,
            }
        ));
        assert_eq!(tree, baseline);
        assert!(DockTree::from_root(Some(tabs(1, &[1, 1], 1))).is_none());
        assert!(DockTree::from_root(Some(tabs(1, &[1], 2))).is_none());
    }

    #[test]
    fn cross_axis_split_preserves_existing_group_identity() {
        let mut tree = fixture();
        assert!(tree.move_panel(
            PanelId(2),
            DropTarget::Split {
                node: NodeId(2),
                split_id: NodeId(11),
                group_id: NodeId(3),
                axis: Axis::Vertical,
                before: true,
                first_fraction: 0.25,
            }
        ));
        let expected = DockNode::Split {
            id: NodeId(10),
            axis: Axis::Horizontal,
            slots: vec![
                slot(0.5, tabs(1, &[1], 1)),
                slot(
                    0.5,
                    DockNode::Split {
                        id: NodeId(11),
                        axis: Axis::Vertical,
                        slots: vec![slot(0.25, tabs(3, &[2], 2)), slot(0.75, tabs(2, &[3], 3))],
                    },
                ),
            ],
        };
        assert_eq!(tree.root(), Some(&expected));
        assert_eq!(DockTree::from_root(tree.root().cloned()), Some(tree));
    }

    #[test]
    fn same_axis_normalizes_and_reuses_cascade() {
        let mut tree = fixture();
        assert!(tree.move_panel(
            PanelId(2),
            DropTarget::Split {
                node: NodeId(2),
                split_id: NodeId(11),
                group_id: NodeId(3),
                axis: Axis::Horizontal,
                before: true,
                first_fraction: 0.5,
            }
        ));
        let expected = DockNode::Split {
            id: NodeId(10),
            axis: Axis::Horizontal,
            slots: vec![
                slot(0.5, tabs(1, &[1], 1)),
                slot(0.25, tabs(3, &[2], 2)),
                slot(0.25, tabs(2, &[3], 3)),
            ],
        };
        assert_eq!(tree.root(), Some(&expected));
        assert_eq!(
            DockTree::from_root(tree.root().cloned()),
            Some(tree.clone())
        );
        let measured = [100.0, 50.0, 50.0].map(|extent| super::super::SplitSlot {
            extent,
            min: 20.0,
            max: 200.0,
            fixed: false,
            hidden: false,
        });
        assert!(tree.resize(NodeId(10), &measured, 0, 45.0));
        let Some(DockNode::Split { slots, .. }) = tree.root() else {
            panic!("expected split");
        };
        assert_eq!(
            slots.iter().map(|s| s.weight).collect::<Vec<_>>(),
            vec![145.0, 20.0, 35.0]
        );
    }

    #[test]
    fn explicit_open_insert_remove_round_trips() {
        let mut tree = DockTree::default();
        assert!(tree.open(NodeId(1), PanelId(1)));
        assert!(tree.insert_panel(
            PanelId(2),
            DropTarget::Tabs {
                node: NodeId(1),
                index: 1
            }
        ));
        assert!(!tree.insert_panel(
            PanelId(2),
            DropTarget::Tabs {
                node: NodeId(1),
                index: 0
            }
        ));
        assert!(tree.remove_panel(PanelId(2)));
        assert_eq!(tree.root(), Some(&tabs(1, &[1], 1)));
        assert!(tree.remove_panel(PanelId(1)));
        assert!(tree.root().is_none());
    }
}
