use crate::tokens::space;
use egui::{Spacing, vec2};

pub const CONTROL_ROW_HEIGHT: f32 = 32.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preset {
    Structure,
    Controls,
    Metrics,
}

impl Preset {
    pub const fn item_gap(self) -> f32 {
        match self {
            Self::Structure => 0.0,
            Self::Controls => space::SM,
            Self::Metrics => space::XS,
        }
    }

    pub const fn inset(self) -> f32 {
        match self {
            Self::Structure => 0.0,
            Self::Controls => space::LG,
            Self::Metrics => space::MD,
        }
    }

    pub const fn section_gap(self) -> f32 {
        match self {
            Self::Structure => 0.0,
            Self::Controls => space::LG,
            Self::Metrics => space::SM,
        }
    }

    pub fn apply(self, spacing: &mut Spacing) {
        spacing.item_spacing = vec2(self.item_gap(), self.item_gap());
        if self != Self::Structure {
            spacing.button_padding = vec2(space::MD, space::XS);
            spacing.interact_size.y = CONTROL_ROW_HEIGHT;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn structural_zero_does_not_become_content_density() {
        let mut root = egui::Style::default().spacing;
        Preset::Structure.apply(&mut root);
        assert_eq!(root.item_spacing, egui::Vec2::ZERO);
        let mut overlay = root.clone();
        Preset::Controls.apply(&mut overlay);
        assert_eq!(overlay.item_spacing, vec2(space::SM, space::SM));
        assert_eq!(overlay.interact_size.y, CONTROL_ROW_HEIGHT);
        assert_eq!(Preset::Controls.inset(), space::LG);
        assert_eq!(Preset::Controls.section_gap(), space::LG);
        let mut metrics = overlay.clone();
        Preset::Metrics.apply(&mut metrics);
        assert_eq!(metrics.item_spacing, vec2(space::XS, space::XS));
        assert_eq!(root.item_spacing, egui::Vec2::ZERO);
        assert_eq!(overlay.item_spacing, vec2(space::SM, space::SM));
    }
}

pub mod dock;
pub mod workspace;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SplitSlot {
    pub extent: f64,
    pub min: f64,
    pub max: f64,
    pub hidden: bool,
    pub fixed: bool,
}

pub fn resize_partition(slots: &[SplitSlot], after: usize, delta: f64) -> Option<Vec<f64>> {
    if !delta.is_finite()
        || slots.get(after)?.hidden
        || slots.iter().any(|s| {
            !s.extent.is_finite()
                || !s.min.is_finite()
                || !s.max.is_finite()
                || s.min < 0.0
                || s.max < s.min
                || if s.hidden {
                    s.extent != 0.0
                } else {
                    s.extent < s.min || s.extent > s.max
                }
        })
        || !slots.iter().map(|s| s.extent).sum::<f64>().is_finite()
    {
        return None;
    }
    let next = (after + 1..slots.len()).find(|&i| !slots[i].hidden)?;
    let mut extents: Vec<_> = slots.iter().map(|s| s.extent).collect();
    if delta == 0.0 {
        return Some(extents);
    }
    let (receiver, adjacent) = if delta > 0.0 {
        (after, next)
    } else {
        (next, after)
    };
    let mut remaining = delta.abs().min(slots[receiver].max - extents[receiver]);
    let mut donate = |i: usize| {
        if remaining <= 0.0 || slots[i].hidden || (slots[i].fixed && i != adjacent) {
            return;
        }
        let amount = remaining
            .min(extents[i] - slots[i].min)
            .min(slots[receiver].max - extents[receiver]);
        extents[i] -= amount;
        extents[receiver] += amount;
        remaining -= amount;
    };
    if delta > 0.0 {
        for i in next..slots.len() {
            donate(i);
        }
    } else {
        for i in (0..=after).rev() {
            donate(i);
        }
    }
    Some(extents)
}

#[cfg(test)]
mod partition_tests {
    use super::*;

    fn slot(extent: f64, min: f64, max: f64) -> SplitSlot {
        SplitSlot {
            extent,
            min,
            max,
            hidden: false,
            fixed: false,
        }
    }

    #[test]
    fn cascades_in_both_directions_and_caps_receiver() {
        let slots = [
            slot(100.0, 60.0, 180.0),
            slot(80.0, 70.0, 200.0),
            slot(90.0, 40.0, 200.0),
        ];
        assert_eq!(
            resize_partition(&slots, 0, 100.0),
            Some(vec![160.0, 70.0, 40.0])
        );
        assert_eq!(
            resize_partition(&slots, 1, -50.0),
            Some(vec![60.0, 70.0, 140.0])
        );
        let mut capped = slots;
        capped[0].max = 115.0;
        assert_eq!(
            resize_partition(&capped, 0, 100.0),
            Some(vec![115.0, 70.0, 85.0])
        );
    }

    #[test]
    fn hidden_and_nonadjacent_fixed_slots_do_not_donate() {
        let mut slots = [slot(100.0, 50.0, 400.0); 5];
        slots[1].hidden = true;
        slots[1].extent = 0.0;
        slots[2].fixed = true;
        slots[3].fixed = true;
        assert_eq!(
            resize_partition(&slots, 0, 120.0),
            Some(vec![200.0, 0.0, 50.0, 100.0, 50.0])
        );
        assert_eq!(resize_partition(&slots, 1, 10.0), None);
        assert_eq!(resize_partition(&slots, 4, 10.0), None);
        assert_eq!(resize_partition(&slots, 0, f64::NAN), None);
        slots[3].min = 101.0;
        assert_eq!(resize_partition(&slots, 0, 10.0), None);
    }

    #[test]
    fn exhaustive_small_partitions_preserve_extent_and_bounds() {
        for a in 1..=4 {
            for b in 1..=4 {
                for c in 1..=4 {
                    let slots = [
                        slot(a as f64, 1.0, 5.0),
                        slot(b as f64, 1.0, 5.0),
                        slot(c as f64, 1.0, 5.0),
                    ];
                    for after in 0..2 {
                        for delta in -8..=8 {
                            let out = resize_partition(&slots, after, delta as f64).unwrap();
                            assert_eq!(out.iter().sum::<f64>(), (a + b + c) as f64);
                            assert!(out.iter().all(|v| (1.0..=5.0).contains(v)));
                        }
                    }
                }
            }
        }
    }
}
