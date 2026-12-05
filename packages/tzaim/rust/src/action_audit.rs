use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ActionKey<'a> {
    pub command: &'a str,
    pub target: &'a str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Duplicate<'a> {
    pub key: ActionKey<'a>,
    pub first: &'a str,
    pub second: &'a str,
}

#[derive(Default)]
pub struct ActionAudit<'a> {
    seen: BTreeMap<ActionKey<'a>, &'a str>,
    duplicates: Vec<Duplicate<'a>>,
}

impl<'a> ActionAudit<'a> {
    pub fn record(&mut self, command: &'a str, target: &'a str, site: &'a str) {
        let key = ActionKey { command, target };
        if let Some(&first) = self.seen.get(&key) {
            self.duplicates.push(Duplicate {
                key,
                first,
                second: site,
            });
        } else {
            self.seen.insert(key, site);
        }
    }

    pub fn duplicates(&self) -> &[Duplicate<'a>] {
        &self.duplicates
    }

    pub fn is_clean(&self) -> bool {
        self.duplicates.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_different_presentations_of_same_command_fail() {
        let mut audit = ActionAudit::default();
        audit.record("training.toggle", "project", "round transport");
        audit.record("training.toggle", "project", "panel text button");
        assert!(!audit.is_clean());
        assert_eq!(audit.duplicates()[0].first, "round transport");
        assert_eq!(audit.duplicates()[0].second, "panel text button");
    }

    #[test]
    fn different_targets_and_operations_are_not_duplicates() {
        let mut audit = ActionAudit::default();
        audit.record("motor.delete", "left", "row left");
        audit.record("motor.delete", "right", "row right");
        audit.record("motor.inspect", "left", "scene");
        assert!(audit.is_clean());
    }

    #[test]
    fn alternative_modes_are_separate_frames_but_visible_overlays_are_not() {
        for site in ["build toolbar", "learn toolbar"] {
            let mut frame = ActionAudit::default();
            frame.record("camera.reset", "viewport", site);
            assert!(frame.is_clean());
            frame.record("camera.reset", "viewport", "open drawer");
            assert!(!frame.is_clean());
        }
    }
}
