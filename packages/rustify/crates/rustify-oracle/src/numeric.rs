use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

pub const NUMERIC_PARITY_SCHEMA: &str = "rustify/numeric-parity@1";
pub const NUMERIC_SNAPSHOT_SCHEMA: &str = "rustify/numeric-snapshot@1";
const MAX_SNAPSHOT_BYTES: u64 = 4 * 1024 * 1024;
const MAX_CASES: usize = 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SnapshotRole {
    Original,
    Native,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CaptureMethod {
    AuthoredFixture,
    ExternalUnverified,
    NativeExecution,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum NumericOutcome {
    Number { bits: String },
    Throw { name: String, message: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NumericCase {
    pub id: String,
    pub symbol: String,
    pub input_id: String,
    pub outcome: NumericOutcome,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NumericSnapshot {
    pub schema: String,
    pub role: SnapshotRole,
    pub capture_method: CaptureMethod,
    pub source_ref: String,
    pub corpus_id: String,
    pub cases: Vec<NumericCase>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NumericDifferenceKind {
    Mismatch,
    MissingNative,
    UnexpectedNative,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NumericDifference {
    pub id: String,
    pub kind: NumericDifferenceKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NumericParityReport {
    pub schema: String,
    pub source_ref: String,
    pub corpus_id: String,
    pub original_cases: usize,
    pub native_cases: usize,
    pub matched: usize,
    pub differences: Vec<NumericDifference>,
    pub comparison_passed: bool,
    pub original_execution_verified: bool,
    pub native_execution_verified: bool,
    pub release_ready: bool,
}

fn nonblank_bounded(value: &str, max: usize) -> bool {
    !value.trim().is_empty() && value.len() <= max && !value.chars().any(char::is_control)
}

fn validate_case(case: &NumericCase) -> Result<(), String> {
    if !nonblank_bounded(&case.id, 128)
        || !nonblank_bounded(&case.symbol, 256)
        || !nonblank_bounded(&case.input_id, 128)
    {
        return Err("numeric case id/symbol/input_id is missing or invalid".into());
    }
    match &case.outcome {
        NumericOutcome::Number { bits } => {
            if bits.len() != 18
                || !bits.starts_with("0x")
                || !bits[2..]
                    .bytes()
                    .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
            {
                return Err(format!(
                    "case {} requires exact lowercase 0x + 16 hex f64 bits",
                    case.id
                ));
            }
        }
        NumericOutcome::Throw { name, message } => {
            if !nonblank_bounded(name, 128) || message.len() > 2048 {
                return Err(format!("case {} has invalid exception evidence", case.id));
            }
        }
    }
    Ok(())
}

pub fn validate_snapshot(snapshot: &NumericSnapshot) -> Result<(), String> {
    if snapshot.schema != NUMERIC_SNAPSHOT_SCHEMA
        || !nonblank_bounded(&snapshot.source_ref, 256)
        || !nonblank_bounded(&snapshot.corpus_id, 128)
        || snapshot.cases.is_empty()
        || snapshot.cases.len() > MAX_CASES
    {
        return Err("numeric snapshot schema, identity, or case count invalid".into());
    }
    if (snapshot.role == SnapshotRole::Original
        && snapshot.capture_method == CaptureMethod::NativeExecution)
        || (snapshot.role == SnapshotRole::Native
            && snapshot.capture_method != CaptureMethod::NativeExecution)
    {
        return Err("numeric snapshot role and declared capture method conflict".into());
    }
    let mut seen = BTreeSet::new();
    for case in &snapshot.cases {
        validate_case(case)?;
        if !seen.insert(case.id.as_str()) {
            return Err(format!("duplicate numeric case id: {}", case.id));
        }
    }
    Ok(())
}

pub fn read_snapshot(path: impl AsRef<Path>) -> Result<NumericSnapshot, String> {
    let metadata = fs::metadata(&path).map_err(|error| error.to_string())?;
    if !metadata.is_file() || metadata.len() > MAX_SNAPSHOT_BYTES {
        return Err("numeric snapshot must be a regular file <= 4 MiB".into());
    }
    let bytes = fs::read(path).map_err(|error| error.to_string())?;
    if bytes.len() as u64 > MAX_SNAPSHOT_BYTES {
        return Err("numeric snapshot exceeds 4 MiB".into());
    }
    let snapshot: NumericSnapshot = serde_json::from_slice(&bytes)
        .map_err(|error| format!("invalid numeric snapshot: {error}"))?;
    validate_snapshot(&snapshot)?;
    Ok(snapshot)
}

pub fn compare(
    original: &NumericSnapshot,
    native: &NumericSnapshot,
) -> Result<NumericParityReport, String> {
    validate_snapshot(original)?;
    validate_snapshot(native)?;
    if original.role != SnapshotRole::Original
        || native.role != SnapshotRole::Native
        || original.source_ref != native.source_ref
        || original.corpus_id != native.corpus_id
    {
        return Err("numeric provenance claim, roles, or corpus identities disagree".into());
    }

    let original_map = original
        .cases
        .iter()
        .map(|case| (case.id.as_str(), case))
        .collect::<BTreeMap<_, _>>();
    let native_map = native
        .cases
        .iter()
        .map(|case| (case.id.as_str(), case))
        .collect::<BTreeMap<_, _>>();
    let mut matched = 0;
    let mut differences = Vec::new();
    for (id, expected) in &original_map {
        match native_map.get(id) {
            Some(actual) if *expected == *actual => matched += 1,
            Some(_) => differences.push(NumericDifference {
                id: (*id).to_owned(),
                kind: NumericDifferenceKind::Mismatch,
            }),
            None => differences.push(NumericDifference {
                id: (*id).to_owned(),
                kind: NumericDifferenceKind::MissingNative,
            }),
        }
    }
    for id in native_map.keys() {
        if !original_map.contains_key(id) {
            differences.push(NumericDifference {
                id: (*id).to_owned(),
                kind: NumericDifferenceKind::UnexpectedNative,
            });
        }
    }
    Ok(NumericParityReport {
        schema: NUMERIC_PARITY_SCHEMA.to_owned(),
        source_ref: original.source_ref.clone(),
        corpus_id: original.corpus_id.clone(),
        original_cases: original.cases.len(),
        native_cases: native.cases.len(),
        matched,
        comparison_passed: differences.is_empty() && matched != 0,
        differences,
        original_execution_verified: false,
        native_execution_verified: false,
        release_ready: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot(role: SnapshotRole, capture_method: CaptureMethod, bits: &str) -> NumericSnapshot {
        NumericSnapshot {
            schema: NUMERIC_SNAPSHOT_SCHEMA.into(),
            role,
            capture_method,
            source_ref: "example.ts (unverified source claim)".into(),
            corpus_id: "exact-numeric-bits".into(),
            cases: vec![NumericCase {
                id: "negative-zero".into(),
                symbol: "readZero".into(),
                input_id: "no-args".into(),
                outcome: NumericOutcome::Number { bits: bits.into() },
            }],
        }
    }

    #[test]
    fn exact_signed_zero_bits_are_not_normalized() {
        let original = snapshot(
            SnapshotRole::Original,
            CaptureMethod::AuthoredFixture,
            "0x8000000000000000",
        );
        let native = snapshot(
            SnapshotRole::Native,
            CaptureMethod::NativeExecution,
            "0x8000000000000000",
        );
        let matched = compare(&original, &native).unwrap();
        assert!(matched.comparison_passed);
        assert_eq!(matched.matched, 1);
        assert!(!matched.original_execution_verified);
        assert!(!matched.native_execution_verified);
        assert!(!matched.release_ready);

        let changed = snapshot(
            SnapshotRole::Native,
            CaptureMethod::NativeExecution,
            "0x0000000000000000",
        );
        let mismatched = compare(&original, &changed).unwrap();
        assert!(!mismatched.comparison_passed);
        assert_eq!(
            mismatched.differences[0].kind,
            NumericDifferenceKind::Mismatch
        );
    }

    #[test]
    fn distinct_nan_payload_bits_and_input_binding_are_compared() {
        let mut original = snapshot(
            SnapshotRole::Original,
            CaptureMethod::AuthoredFixture,
            "0x7ff8000000000000",
        );
        let mut native = snapshot(
            SnapshotRole::Native,
            CaptureMethod::NativeExecution,
            "0x7ff8000000000001",
        );
        assert!(!compare(&original, &native).unwrap().comparison_passed);
        native.cases[0].outcome = original.cases[0].outcome.clone();
        native.cases[0].input_id = "other-input".into();
        assert!(!compare(&original, &native).unwrap().comparison_passed);
        original.cases.push(original.cases[0].clone());
        assert!(compare(&original, &native).is_err());
    }

    #[test]
    fn missing_extra_mismatched_role_or_source_are_fail_closed() {
        let original = snapshot(
            SnapshotRole::Original,
            CaptureMethod::AuthoredFixture,
            "0x8000000000000000",
        );
        let mut native = snapshot(
            SnapshotRole::Native,
            CaptureMethod::NativeExecution,
            "0x8000000000000000",
        );
        native.cases[0].id = "unrecognized".into();
        let result = compare(&original, &native).unwrap();
        assert_eq!(result.differences.len(), 2);
        assert!(!result.comparison_passed);
        native.source_ref = "other-source".into();
        assert!(compare(&original, &native).is_err());
        native.source_ref = original.source_ref.clone();
        native.role = SnapshotRole::Original;
        assert!(compare(&original, &native).is_err());
    }

    #[test]
    fn noncanonical_bits_and_wrong_capture_kind_fail_closed() {
        let original = snapshot(
            SnapshotRole::Original,
            CaptureMethod::AuthoredFixture,
            "0x8000000000000000",
        );
        let mut native = snapshot(
            SnapshotRole::Native,
            CaptureMethod::NativeExecution,
            "0x800000000000000",
        );
        assert!(compare(&original, &native).is_err());
        native.cases[0].outcome = original.cases[0].outcome.clone();
        native.capture_method = CaptureMethod::AuthoredFixture;
        assert!(compare(&original, &native).is_err());
    }
}
