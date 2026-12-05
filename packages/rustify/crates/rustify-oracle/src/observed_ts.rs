
use crate::binary_seal::{
    BoundBinaryNumericDiffReport, BoundBinaryNumericInputs, compare_bound_binary_numeric_evidence,
};
use crate::native_run::{NativeRunCheckInputs, NativeRunReceiptCheck, verify_native_run_receipt};
use crate::numeric::read_snapshot;
use crate::numeric_diagnostics::{NumericDiagnostics, diagnose_numeric_cases};
use crate::original_capture::{CapturedRuntime, read_original_capture_manifest};
use serde::{Deserialize, Serialize};
use std::path::Path;

pub const OBSERVED_TS_NUMERIC_DIFF_SCHEMA: &str = "rustify/observed-ts-numeric-diff@1";

pub struct ObservedTsNumericInputs<'a> {
    pub original_manifest_path: &'a Path,
    pub source_root: &'a Path,
    pub corpus_path: &'a Path,
    pub original_snapshot_path: &'a Path,
    pub native_project_dir: &'a Path,
    pub binary_path: &'a Path,
    pub native_snapshot_path: &'a Path,
    pub native_receipt_path: &'a Path,
    pub binary_seal_path: &'a Path,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObservedTsNumericReport {
    pub schema: String,
    pub original_runtime: CapturedRuntime,
    pub bound_binary: BoundBinaryNumericDiffReport,
    pub native_run: NativeRunReceiptCheck,
    pub diagnostics: NumericDiagnostics,
    pub finite_case_equality: bool,
    pub original_capture_bytes_checked: bool,
    pub native_local_process_observed_declared: bool,
    pub original_execution_attested: bool,
    pub native_execution_attested: bool,
    pub os_sandbox_attested: bool,
    pub build_provenance_attested: bool,
    pub release_ready: bool,
}

fn require_typescript_runtime(runtime: &CapturedRuntime) -> Result<(), String> {
    if runtime.language != "ts"
        || !matches!(
            runtime.engine.as_str(),
            "node-strip-types" | "node-strip-types-vm"
        )
    {
        return Err(
            "observed TS numeric diff requires a declared TypeScript strip-only capture".into(),
        );
    }
    Ok(())
}

pub fn compare_observed_ts_numeric_evidence(
    inputs: ObservedTsNumericInputs<'_>,
) -> Result<ObservedTsNumericReport, String> {
    let manifest = read_original_capture_manifest(inputs.original_manifest_path)?;
    require_typescript_runtime(&manifest.runtime)?;

    let bound_binary = compare_bound_binary_numeric_evidence(BoundBinaryNumericInputs {
        original_manifest_path: inputs.original_manifest_path,
        source_root: inputs.source_root,
        corpus_path: inputs.corpus_path,
        original_snapshot_path: inputs.original_snapshot_path,
        native_project_dir: inputs.native_project_dir,
        binary_path: inputs.binary_path,
        native_snapshot_path: inputs.native_snapshot_path,
        seal_path: inputs.binary_seal_path,
    })?;

    let native_run = verify_native_run_receipt(NativeRunCheckInputs {
        native_project_dir: inputs.native_project_dir,
        source_root: inputs.source_root,
        corpus_path: inputs.corpus_path,
        binary_path: inputs.binary_path,
        native_snapshot_path: inputs.native_snapshot_path,
        receipt_path: inputs.native_receipt_path,
        binary_seal_path: inputs.binary_seal_path,
    })?;

    if bound_binary.bound_evidence.original_capture.source_ref != native_run.source_ref
        || bound_binary.bound_evidence.original_capture.corpus_id != native_run.corpus_id
    {
        return Err("original and native run receipts refer to different source/corpus".into());
    }

    let original = read_snapshot(inputs.original_snapshot_path)?;
    let native = read_snapshot(inputs.native_snapshot_path)?;
    let diagnostics = diagnose_numeric_cases(&original, &native)?;
    if diagnostics.identical_ordered_cases != bound_binary.bounded_case_equality {
        return Err("numeric snapshots changed between checks".into());
    }

    Ok(ObservedTsNumericReport {
        schema: OBSERVED_TS_NUMERIC_DIFF_SCHEMA.into(),
        original_runtime: manifest.runtime,
        finite_case_equality: bound_binary.bounded_case_equality,
        original_capture_bytes_checked: true,
        native_local_process_observed_declared: native_run.local_process_observed_declared,
        original_execution_attested: false,
        native_execution_attested: false,
        os_sandbox_attested: false,
        build_provenance_attested: false,
        release_ready: false,
        bound_binary,
        native_run,
        diagnostics,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn runtime(language: &str, engine: &str) -> CapturedRuntime {
        CapturedRuntime {
            language: language.into(),
            engine: engine.into(),
            version: "v22".into(),
            platform: "linux-x64".into(),
        }
    }

    #[test]
    fn only_declared_strip_only_typescript_is_accepted() {
        assert!(require_typescript_runtime(&runtime("ts", "node-strip-types")).is_ok());
        assert!(require_typescript_runtime(&runtime("ts", "node-strip-types-vm")).is_ok());
        assert!(require_typescript_runtime(&runtime("js", "node")).is_err());
        assert!(require_typescript_runtime(&runtime("ts", "tsx")).is_err());
    }

    #[test]
    fn invalid_original_manifest_fails_before_native_process_handling() {
        let absent = Path::new("nonexistent-rustify-r324-original-manifest.json");
        let err = compare_observed_ts_numeric_evidence(ObservedTsNumericInputs {
            original_manifest_path: absent,
            source_root: Path::new("."),
            corpus_path: absent,
            original_snapshot_path: absent,
            native_project_dir: Path::new("."),
            binary_path: absent,
            native_snapshot_path: absent,
            native_receipt_path: absent,
            binary_seal_path: absent,
        })
        .unwrap_err();
        assert!(!err.is_empty());
    }
}
