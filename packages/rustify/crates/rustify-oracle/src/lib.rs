
pub mod binary_seal;
pub mod evidence_packet;
pub mod execution;
pub mod native_evidence;
pub mod native_run;
pub mod numeric;
pub mod numeric_batch;
pub mod numeric_diagnostics;
pub mod observed_ts;
pub mod original_capture;
pub mod semantic;
pub mod sha256;

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;

pub const DIFF_SCHEMA: &str = "rustify/oracle-diff@1";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Observation {
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
    #[serde(default)]
    pub written_files: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Case {
    pub id: String,
    pub observation: Observation,
}

#[derive(Debug)]
pub enum CaseError {
    Io(io::Error),
    InvalidJson { line: usize, message: String },
    DuplicateId(String),
    EmptyId { line: usize },
}

impl fmt::Display for CaseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "cannot read cases: {error}"),
            Self::InvalidJson { line, message } => {
                write!(f, "invalid observation at line {line}: {message}")
            }
            Self::DuplicateId(id) => write!(f, "duplicate observation id: {id}"),
            Self::EmptyId { line } => write!(f, "empty observation id at line {line}"),
        }
    }
}

impl Error for CaseError {}

impl From<io::Error> for CaseError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

pub fn read_cases(path: impl AsRef<Path>) -> Result<Vec<Case>, CaseError> {
    let reader = BufReader::new(File::open(path)?);
    let mut cases = Vec::new();
    let mut seen = BTreeSet::new();
    for (index, line) in reader.lines().enumerate() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let case: Case = serde_json::from_str(&line).map_err(|error| CaseError::InvalidJson {
            line: index + 1,
            message: error.to_string(),
        })?;
        if case.id.trim().is_empty() {
            return Err(CaseError::EmptyId { line: index + 1 });
        }
        if !seen.insert(case.id.clone()) {
            return Err(CaseError::DuplicateId(case.id));
        }
        cases.push(case);
    }
    Ok(cases)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DifferenceKind {
    Mismatch,
    MissingActual,
    UnexpectedActual,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Difference {
    pub id: String,
    pub kind: DifferenceKind,
    pub expected: Option<Observation>,
    pub actual: Option<Observation>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffReport {
    pub schema: String,
    pub expected_cases: usize,
    pub actual_cases: usize,
    pub matched: usize,
    pub differences: Vec<Difference>,
}

impl DiffReport {
    #[must_use]
    pub fn passed(&self) -> bool {
        self.expected_cases > 0 && self.differences.is_empty()
    }
}

#[must_use]
pub fn diff(expected: &[Case], actual: &[Case]) -> DiffReport {
    let expected_map: BTreeMap<_, _> = expected
        .iter()
        .map(|case| (case.id.as_str(), &case.observation))
        .collect();
    let actual_map: BTreeMap<_, _> = actual
        .iter()
        .map(|case| (case.id.as_str(), &case.observation))
        .collect();
    let mut differences = Vec::new();
    let mut matched = 0;

    for (id, expected_value) in &expected_map {
        match actual_map.get(id) {
            Some(actual_value) if *expected_value == *actual_value => matched += 1,
            Some(actual_value) => differences.push(Difference {
                id: (*id).to_owned(),
                kind: DifferenceKind::Mismatch,
                expected: Some((*expected_value).clone()),
                actual: Some((*actual_value).clone()),
            }),
            None => differences.push(Difference {
                id: (*id).to_owned(),
                kind: DifferenceKind::MissingActual,
                expected: Some((*expected_value).clone()),
                actual: None,
            }),
        }
    }
    for (id, actual_value) in &actual_map {
        if !expected_map.contains_key(id) {
            differences.push(Difference {
                id: (*id).to_owned(),
                kind: DifferenceKind::UnexpectedActual,
                expected: None,
                actual: Some((*actual_value).clone()),
            });
        }
    }

    DiffReport {
        schema: DIFF_SCHEMA.to_owned(),
        expected_cases: expected.len(),
        actual_cases: actual.len(),
        matched,
        differences,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn case(id: &str, stdout: &str) -> Case {
        Case {
            id: id.to_owned(),
            observation: Observation {
                exit_code: 0,
                stdout: stdout.to_owned(),
                stderr: String::new(),
                written_files: BTreeMap::new(),
            },
        }
    }

    #[test]
    fn compare_is_order_independent_but_exact() {
        let expected = vec![case("a", "one"), case("b", "two")];
        let actual = vec![case("b", "two"), case("a", "one")];
        let report = diff(&expected, &actual);
        assert!(report.passed());
        assert_eq!(report.matched, 2);
    }

    #[test]
    fn missing_and_unexpected_inputs_are_not_ignored() {
        let report = diff(&[case("a", "one")], &[case("b", "one")]);
        assert!(!report.passed());
        assert_eq!(report.differences.len(), 2);
    }

    #[test]
    fn empty_corpus_is_not_a_pass() {
        assert!(!diff(&[], &[]).passed());
    }
}
