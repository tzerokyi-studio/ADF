
use crate::numeric::{
    NumericCase, NumericOutcome, NumericSnapshot, SnapshotRole, validate_snapshot,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const NUMERIC_DIAGNOSTICS_SCHEMA: &str = "rustify/numeric-diagnostics@1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiscrepancyKind {
    MissingNative,
    UnexpectedNative,
    Reordered,
    BindingMismatch,
    OutcomeMismatch,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NumericDiscrepancy {
    pub id: String,
    pub original_index: Option<usize>,
    pub native_index: Option<usize>,
    pub kind: DiscrepancyKind,
    pub original: Option<NumericCase>,
    pub native: Option<NumericCase>,
    pub original_number_class: Option<String>,
    pub native_number_class: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NumericDiagnostics {
    pub schema: String,
    pub source_ref: String,
    pub corpus_id: String,
    pub original_cases: usize,
    pub native_cases: usize,
    pub identical_ordered_cases: bool,
    pub differences: Vec<NumericDiscrepancy>,
    pub original_execution_attested: bool,
    pub native_execution_attested: bool,
    pub release_ready: bool,
}

fn numeric_class(outcome: &NumericOutcome) -> Option<String> {
    let NumericOutcome::Number { bits } = outcome else {
        return None;
    };
    let raw = u64::from_str_radix(&bits[2..], 16).expect("validated canonical IEEE-754 bits");
    let negative = raw >> 63 != 0;
    let exponent = (raw >> 52) & 0x7ff;
    let fraction = raw & ((1_u64 << 52) - 1);
    let label = match (exponent, fraction, negative) {
        (0, 0, false) => "positive_zero",
        (0, 0, true) => "negative_zero",
        (0x7ff, 0, false) => "positive_infinity",
        (0x7ff, 0, true) => "negative_infinity",
        (0x7ff, _, _) => "nan",
        (_, _, true) => "negative_finite",
        (_, _, false) => "positive_finite",
    };
    Some(label.to_owned())
}

fn discrepancy(
    kind: DiscrepancyKind,
    original: Option<(usize, &NumericCase)>,
    native: Option<(usize, &NumericCase)>,
) -> NumericDiscrepancy {
    let id = original
        .map(|(_, case)| case.id.clone())
        .or_else(|| native.map(|(_, case)| case.id.clone()))
        .expect("at least one side");
    NumericDiscrepancy {
        id,
        kind,
        original_index: original.map(|(index, _)| index),
        native_index: native.map(|(index, _)| index),
        original_number_class: original.and_then(|(_, case)| numeric_class(&case.outcome)),
        native_number_class: native.and_then(|(_, case)| numeric_class(&case.outcome)),
        original: original.map(|(_, case)| case.clone()),
        native: native.map(|(_, case)| case.clone()),
    }
}

pub fn diagnose_numeric_cases(
    original: &NumericSnapshot,
    native: &NumericSnapshot,
) -> Result<NumericDiagnostics, String> {
    validate_snapshot(original)?;
    validate_snapshot(native)?;
    if original.role != SnapshotRole::Original
        || native.role != SnapshotRole::Native
        || original.source_ref != native.source_ref
        || original.corpus_id != native.corpus_id
    {
        return Err("numeric diagnostic source/corpus/roles disagree".into());
    }
    let native_by_id: BTreeMap<&str, (usize, &NumericCase)> = native
        .cases
        .iter()
        .enumerate()
        .map(|(index, case)| (case.id.as_str(), (index, case)))
        .collect();
    let original_by_id: BTreeMap<&str, (usize, &NumericCase)> = original
        .cases
        .iter()
        .enumerate()
        .map(|(index, case)| (case.id.as_str(), (index, case)))
        .collect();
    let mut differences = Vec::new();
    for (index, expected) in original.cases.iter().enumerate() {
        match native_by_id.get(expected.id.as_str()).copied() {
            None => differences.push(discrepancy(
                DiscrepancyKind::MissingNative,
                Some((index, expected)),
                None,
            )),
            Some((actual_index, actual)) => {
                let kind = if (expected.symbol.as_str(), expected.input_id.as_str())
                    != (actual.symbol.as_str(), actual.input_id.as_str())
                {
                    Some(DiscrepancyKind::BindingMismatch)
                } else if expected.outcome != actual.outcome {
                    Some(DiscrepancyKind::OutcomeMismatch)
                } else if index != actual_index {
                    Some(DiscrepancyKind::Reordered)
                } else {
                    None
                };
                if let Some(kind) = kind {
                    differences.push(discrepancy(
                        kind,
                        Some((index, expected)),
                        Some((actual_index, actual)),
                    ));
                }
            }
        }
    }
    for (index, actual) in native.cases.iter().enumerate() {
        if !original_by_id.contains_key(actual.id.as_str()) {
            differences.push(discrepancy(
                DiscrepancyKind::UnexpectedNative,
                None,
                Some((index, actual)),
            ));
        }
    }
    Ok(NumericDiagnostics {
        schema: NUMERIC_DIAGNOSTICS_SCHEMA.into(),
        source_ref: original.source_ref.clone(),
        corpus_id: original.corpus_id.clone(),
        original_cases: original.cases.len(),
        native_cases: native.cases.len(),
        identical_ordered_cases: differences.is_empty(),
        differences,
        original_execution_attested: false,
        native_execution_attested: false,
        release_ready: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::numeric::{CaptureMethod, NUMERIC_SNAPSHOT_SCHEMA};

    fn snapshot(role: SnapshotRole, bits: &str) -> NumericSnapshot {
        NumericSnapshot {
            schema: NUMERIC_SNAPSHOT_SCHEMA.into(),
            role,
            capture_method: if role == SnapshotRole::Original {
                CaptureMethod::ExternalUnverified
            } else {
                CaptureMethod::NativeExecution
            },
            source_ref: "main.ts".into(),
            corpus_id: "fixed".into(),
            cases: vec![NumericCase {
                id: "a".into(),
                symbol: "f".into(),
                input_id: "no-args".into(),
                outcome: NumericOutcome::Number { bits: bits.into() },
            }],
        }
    }

    #[test]
    fn signed_zero_is_not_collapsed() {
        let original = snapshot(SnapshotRole::Original, "0x8000000000000000");
        let native = snapshot(SnapshotRole::Native, "0x0000000000000000");
        let report = diagnose_numeric_cases(&original, &native).unwrap();
        assert!(!report.identical_ordered_cases);
        assert_eq!(report.differences[0].kind, DiscrepancyKind::OutcomeMismatch);
        assert_eq!(
            report.differences[0].original_number_class.as_deref(),
            Some("negative_zero")
        );
        assert_eq!(
            report.differences[0].native_number_class.as_deref(),
            Some("positive_zero")
        );
        assert!(!report.release_ready);
    }

    #[test]
    fn moved_case_is_reported_even_when_values_equal() {
        let original = snapshot(SnapshotRole::Original, "0x3ff0000000000000");
        let mut native = snapshot(SnapshotRole::Native, "0x3ff0000000000000");
        native.cases.push(NumericCase {
            id: "b".into(),
            symbol: "g".into(),
            input_id: "no-args".into(),
            outcome: NumericOutcome::Throw {
                name: "Error".into(),
                message: "x".into(),
            },
        });
        let report = diagnose_numeric_cases(&original, &native).unwrap();
        assert_eq!(report.differences.len(), 1);
        assert_eq!(
            report.differences[0].kind,
            DiscrepancyKind::UnexpectedNative
        );
    }

    #[test]
    fn nan_payload_and_throw_are_not_normalized() {
        let mut original = snapshot(SnapshotRole::Original, "0x7ff8000000000000");
        let native = snapshot(SnapshotRole::Native, "0x7ff8000000000001");
        let report = diagnose_numeric_cases(&original, &native).unwrap();
        assert_eq!(
            report.differences[0].original_number_class.as_deref(),
            Some("nan")
        );
        original.cases[0].outcome = NumericOutcome::Throw {
            name: "TypeError".into(),
            message: "boom".into(),
        };
        let report = diagnose_numeric_cases(&original, &native).unwrap();
        assert_eq!(report.differences[0].original_number_class, None);
    }
}
