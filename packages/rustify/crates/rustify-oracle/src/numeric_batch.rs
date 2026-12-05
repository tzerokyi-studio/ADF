
use crate::evidence_packet::verify_numeric_evidence_packet;
use crate::observed_ts::{ObservedTsNumericInputs, compare_observed_ts_numeric_evidence};
use crate::original_capture::read_regular_file;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Component, Path, PathBuf};

pub const NUMERIC_BATCH_SCHEMA: &str = "rustify/numeric-batch@1";
pub const NUMERIC_BATCH_RESULT_SCHEMA: &str = "rustify/numeric-batch-result@1";
const MAX_MANIFEST: u64 = 256 * 1024;
const MAX_CASES: usize = 64;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NumericBatchCase {
    pub id: String,
    pub original_manifest: String,
    pub source_root: String,
    pub corpus: String,
    pub original_snapshot: String,
    pub native_project: String,
    pub native_binary: String,
    pub native_snapshot: String,
    pub native_receipt: String,
    pub native_seal: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evidence_packet: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NumericBatchManifest {
    pub schema: String,
    pub cases: Vec<NumericBatchCase>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NumericBatchCaseResult {
    pub id: String,
    pub source_ref: Option<String>,
    pub corpus_id: Option<String>,
    pub compared_cases: usize,
    pub mismatched_cases: usize,
    pub equality: bool,
    pub evidence_consistent: bool,
    pub packet_checked: bool,
    pub error: Option<String>,
    pub execution_attested: bool,
    pub release_ready: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NumericBatchReport {
    pub schema: String,
    pub cases: usize,
    pub passed: usize,
    pub failed: usize,
    pub results: Vec<NumericBatchCaseResult>,
    pub original_execution_attested: bool,
    pub native_execution_attested: bool,
    pub release_ready: bool,
}

impl NumericBatchReport {
    pub fn passed(&self) -> bool {
        self.cases != 0 && self.failed == 0
    }
}

fn valid_id(id: &str) -> bool {
    !id.trim().is_empty() && id.len() <= 128 && !id.chars().any(char::is_control)
}

fn relative_path(base: &Path, path: &str) -> Result<PathBuf, String> {
    if path.is_empty()
        || path.len() > 512
        || path.contains('\\')
        || path.contains(':')
        || path.chars().any(char::is_control)
    {
        return Err("batch path must be bounded, relative and portable".into());
    }
    let candidate = Path::new(path);
    if !candidate
        .components()
        .all(|part| matches!(part, Component::Normal(_)))
    {
        return Err("batch path may not contain parent, root or dot components".into());
    }
    let mut full = base.to_path_buf();
    for part in candidate.components() {
        full.push(part.as_os_str());
        let meta = fs::symlink_metadata(&full)
            .map_err(|err| format!("batch evidence path {}: {err}", full.display()))?;
        if meta.file_type().is_symlink() {
            return Err("batch evidence path contains symlink".into());
        }
    }
    let canonical = fs::canonicalize(&full).map_err(|e| e.to_string())?;
    if !canonical.starts_with(base) {
        return Err("batch evidence path escaped manifest parent".into());
    }
    Ok(canonical)
}

fn verify_one(
    base: &Path,
    case: &NumericBatchCase,
) -> Result<(String, String, usize, usize, bool), String> {
    let original_manifest = relative_path(base, &case.original_manifest)?;
    let source_root = relative_path(base, &case.source_root)?;
    let corpus = relative_path(base, &case.corpus)?;
    let original_snapshot = relative_path(base, &case.original_snapshot)?;
    let native_project = relative_path(base, &case.native_project)?;
    let native_binary = relative_path(base, &case.native_binary)?;
    let native_snapshot = relative_path(base, &case.native_snapshot)?;
    let native_receipt = relative_path(base, &case.native_receipt)?;
    let native_seal = relative_path(base, &case.native_seal)?;
    let packet = case
        .evidence_packet
        .as_deref()
        .map(|item| relative_path(base, item))
        .transpose()?;
    let make_inputs = || ObservedTsNumericInputs {
        original_manifest_path: &original_manifest,
        source_root: &source_root,
        corpus_path: &corpus,
        original_snapshot_path: &original_snapshot,
        native_project_dir: &native_project,
        binary_path: &native_binary,
        native_snapshot_path: &native_snapshot,
        native_receipt_path: &native_receipt,
        binary_seal_path: &native_seal,
    };
    let report = compare_observed_ts_numeric_evidence(make_inputs())?;
    if let Some(packet_path) = packet.as_deref() {
        let sealed = verify_numeric_evidence_packet(packet_path, make_inputs())?;
        if sealed.finite_case_equality != report.finite_case_equality {
            return Err("packet and observed numeric equality differ".into());
        }
    }
    Ok((
        report
            .bound_binary
            .bound_evidence
            .original_capture
            .source_ref,
        report
            .bound_binary
            .bound_evidence
            .original_capture
            .corpus_id,
        report.bound_binary.bound_evidence.comparison.original_cases,
        report.diagnostics.differences.len(),
        report.finite_case_equality,
    ))
}

pub fn verify_numeric_batch(manifest_path: &Path) -> Result<NumericBatchReport, String> {
    let bytes = read_regular_file(manifest_path, MAX_MANIFEST)?;
    let manifest: NumericBatchManifest = serde_json::from_slice(&bytes)
        .map_err(|e| format!("invalid numeric batch manifest: {e}"))?;
    if manifest.schema != NUMERIC_BATCH_SCHEMA
        || manifest.cases.is_empty()
        || manifest.cases.len() > MAX_CASES
    {
        return Err("batch schema or case count invalid (1..64)".into());
    }
    let mut seen = BTreeSet::new();
    for case in &manifest.cases {
        if !valid_id(&case.id) || !seen.insert(case.id.as_str()) {
            return Err("numeric batch case IDs must be distinct bounded labels".into());
        }
    }
    let manifest_absolute = fs::canonicalize(manifest_path)
        .map_err(|e| format!("batch manifest canonicalization: {e}"))?;
    let base = manifest_absolute
        .parent()
        .ok_or("batch manifest has no parent")?;
    let mut results = Vec::with_capacity(manifest.cases.len());
    for case in &manifest.cases {
        let result = verify_one(base, case);
        let (source_ref, corpus_id, compared_cases, mismatched_cases, equality, error) =
            match result {
                Ok((source_ref, corpus_id, compared_cases, mismatched_cases, equality)) => (
                    Some(source_ref),
                    Some(corpus_id),
                    compared_cases,
                    mismatched_cases,
                    equality,
                    None,
                ),
                Err(error) => (None, None, 0, 0, false, Some(error)),
            };
        results.push(NumericBatchCaseResult {
            id: case.id.clone(),
            source_ref,
            corpus_id,
            compared_cases,
            mismatched_cases,
            equality,
            evidence_consistent: error.is_none(),
            packet_checked: error.is_none() && case.evidence_packet.is_some(),
            error,
            execution_attested: false,
            release_ready: false,
        });
    }
    let passed = results
        .iter()
        .filter(|case| case.evidence_consistent && case.equality)
        .count();
    Ok(NumericBatchReport {
        schema: NUMERIC_BATCH_RESULT_SCHEMA.into(),
        cases: results.len(),
        passed,
        failed: results.len() - passed,
        results,
        original_execution_attested: false,
        native_execution_attested: false,
        release_ready: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prevents_absolute_traversal_and_symlinked_inputs() {
        let root = std::env::temp_dir();
        assert!(relative_path(&root, "../secret").is_err());
        assert!(relative_path(&root, "/etc/passwd").is_err());
        assert!(relative_path(&root, "C:/Windows").is_err());
        assert!(relative_path(&root, "hello\\world").is_err());
    }

    #[test]
    fn rejects_missing_and_duplicate_case_ids() {
        let mut ids = BTreeSet::new();
        assert!(!valid_id(""));
        assert!(valid_id("01"));
        assert!(ids.insert("01"));
        assert!(!ids.insert("01"));
    }
}
