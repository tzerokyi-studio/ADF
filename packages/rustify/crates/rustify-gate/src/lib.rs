
use rustify_oracle::DiffReport;
use serde::{Deserialize, Serialize};

pub const GATE_SCHEMA: &str = "rustify/behavior-gate@1";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GateReport {
    pub schema: String,
    pub ready: bool,
    pub matched_cases: usize,
    pub expected_cases: usize,
    pub unresolved_units: usize,
    pub fallback_paths: usize,
    pub blockers: Vec<String>,
}

#[must_use]
pub fn assess(diff: &DiffReport, unresolved_units: usize, fallback_paths: usize) -> GateReport {
    let mut blockers = Vec::new();
    if diff.expected_cases == 0 {
        blockers.push("no recorded cases; behavior not verified".to_owned());
    }
    if !diff.differences.is_empty() {
        blockers.push(format!(
            "{} missing, extra, or mismatching observations",
            diff.differences.len()
        ));
    }
    if unresolved_units != 0 {
        blockers.push(format!("{unresolved_units} unported units remain"));
    }
    if fallback_paths != 0 {
        blockers.push(format!("{fallback_paths} foreign-runtime fallbacks remain"));
    }
    GateReport {
        schema: GATE_SCHEMA.to_owned(),
        ready: blockers.is_empty(),
        matched_cases: diff.matched,
        expected_cases: diff.expected_cases,
        unresolved_units,
        fallback_paths,
        blockers,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustify_oracle::diff;

    #[test]
    fn empty_corpus_blocks_delivery() {
        let result = assess(&diff(&[], &[]), 0, 0);
        assert!(!result.ready);
    }

    #[test]
    fn foreign_fallback_blocks_delivery() {
        let result = assess(&diff(&[], &[]), 1, 1);
        assert_eq!(result.blockers.len(), 3);
    }
}
