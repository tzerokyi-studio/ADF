
use crate::numeric::{NumericParityReport, compare, read_snapshot};
use crate::original_capture::{
    OriginalCaptureCheckReport, OriginalCaseCorpus, SourceDigest, read_original_capture_manifest,
    read_original_numeric_corpus_and_bytes, read_regular_file, read_source,
    verify_external_numeric_capture,
};
use crate::sha256::sha256_hex;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

pub const NATIVE_NUMERIC_EVIDENCE_SCHEMA: &str = "rustify/native-numeric-evidence@1";
pub const BOUND_NUMERIC_DIFF_SCHEMA: &str = "rustify/bound-numeric-diff@1";
pub const NATIVE_NUMERIC_EVIDENCE_FILE: &str = "rustify-native-evidence.json";
pub const NATIVE_NUMERIC_BIN_FILE: &str = "rustify_numeric_snapshot.rs";
const MAX_FILE_BYTES: u64 = 4 * 1024 * 1024;
const MAX_EVIDENCE_BYTES: u64 = 256 * 1024;
const MAX_SOURCES: usize = 256;
const MAX_TOTAL_SOURCE_BYTES: usize = 16 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NativeNumericEvidence {
    pub schema: String,
    pub source_ref: String,
    pub corpus_id: String,
    pub sources: Vec<SourceDigest>,
    pub corpus_sha256: String,
    pub native_cargo_manifest_sha256: String,
    pub native_lib_sha256: String,
    pub native_harness_sha256: String,
    pub translation_report_sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NativeNumericEvidenceCheck {
    pub schema: String,
    pub source_ref: String,
    pub corpus_id: String,
    pub source_files_checked: usize,
    pub original_source_inventory_matched: bool,
    pub original_corpus_sha256_matched: bool,
    pub native_source_bytes_matched: bool,
    pub generated_rust_bytes_matched: bool,
    pub native_execution_verified: bool,
    pub original_execution_verified: bool,
    pub release_ready: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoundNumericDiffReport {
    pub schema: String,
    pub original_capture: OriginalCaptureCheckReport,
    pub native_evidence: NativeNumericEvidenceCheck,
    pub comparison: NumericParityReport,
    pub bounded_case_equality: bool,
    pub original_execution_verified: bool,
    pub native_execution_verified: bool,
    pub release_ready: bool,
}

fn label(value: &str, max: usize) -> bool {
    !value.trim().is_empty() && value.len() <= max && !value.chars().any(char::is_control)
}

fn valid_digest(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn hash_checked(bytes: &[u8], claimed: &str, what: &str) -> Result<(), String> {
    if !valid_digest(claimed) || sha256_hex(bytes) != claimed {
        return Err(format!("{what} SHA-256 mismatch or malformed digest"));
    }
    Ok(())
}

fn source_inventory(source_root: &Path, paths: &[String]) -> Result<Vec<SourceDigest>, String> {
    if paths.is_empty() || paths.len() > MAX_SOURCES {
        return Err("native source inventory must include 1..256 files".into());
    }
    let root = fs::canonicalize(source_root).map_err(|error| error.to_string())?;
    if !root.is_dir() {
        return Err("native source root must be a directory".into());
    }
    let mut seen = BTreeSet::new();
    let mut total = 0_usize;
    let mut sources = Vec::with_capacity(paths.len());
    for path in paths {
        if !seen.insert(path.as_str()) {
            return Err(format!("duplicate native source path {path:?}"));
        }
        let bytes = read_source(&root, path)?;
        total = total.saturating_add(bytes.len());
        if total > MAX_TOTAL_SOURCE_BYTES {
            return Err("native source inventory exceeds aggregate 16 MiB bound".into());
        }
        sources.push(SourceDigest {
            path: path.clone(),
            sha256: sha256_hex(&bytes),
        });
    }
    Ok(sources)
}

fn compare_inventories(original: &[SourceDigest], native: &[SourceDigest]) -> Result<(), String> {
    let original_map = original
        .iter()
        .map(|source| (source.path.as_str(), source.sha256.as_str()))
        .collect::<BTreeMap<_, _>>();
    let native_map = native
        .iter()
        .map(|source| (source.path.as_str(), source.sha256.as_str()))
        .collect::<BTreeMap<_, _>>();
    if original_map.len() != original.len()
        || native_map.len() != native.len()
        || original_map != native_map
    {
        return Err("original and generated-native source inventories differ".into());
    }
    Ok(())
}

fn validate_evidence(evidence: &NativeNumericEvidence) -> Result<(), String> {
    if evidence.schema != NATIVE_NUMERIC_EVIDENCE_SCHEMA
        || !label(&evidence.source_ref, 256)
        || !label(&evidence.corpus_id, 128)
        || evidence.sources.is_empty()
        || evidence.sources.len() > MAX_SOURCES
        || !valid_digest(&evidence.corpus_sha256)
        || !valid_digest(&evidence.native_cargo_manifest_sha256)
        || !valid_digest(&evidence.native_lib_sha256)
        || !valid_digest(&evidence.native_harness_sha256)
        || !valid_digest(&evidence.translation_report_sha256)
    {
        return Err("invalid or incomplete native numeric build evidence".into());
    }
    let mut seen = BTreeSet::new();
    for item in &evidence.sources {
        if !valid_digest(&item.sha256) || !seen.insert(item.path.as_str()) {
            return Err("duplicate native source or invalid native source hash".into());
        }
    }
    if !seen.contains(evidence.source_ref.as_str()) {
        return Err("native evidence does not include selected source entry".into());
    }
    Ok(())
}

pub struct NativeNumericEvidenceInputs<'a> {
    pub source_root: &'a Path,
    pub paths: &'a [String],
    pub corpus: &'a OriginalCaseCorpus,
    pub corpus_bytes: &'a [u8],
    pub cargo_manifest: &'a [u8],
    pub native_lib: &'a [u8],
    pub native_harness: &'a [u8],
    pub translation_report: &'a [u8],
}

pub fn make_native_numeric_evidence(
    inputs: NativeNumericEvidenceInputs<'_>,
) -> Result<NativeNumericEvidence, String> {
    let NativeNumericEvidenceInputs {
        source_root,
        paths,
        corpus,
        corpus_bytes,
        cargo_manifest,
        native_lib,
        native_harness,
        translation_report,
    } = inputs;
    if corpus.schema != crate::original_capture::ORIGINAL_CAPTURE_CORPUS_SCHEMA
        || !paths.iter().any(|path| path == &corpus.source_ref)
        || corpus_bytes.len() as u64 > MAX_FILE_BYTES
        || cargo_manifest.len() as u64 > MAX_FILE_BYTES
        || native_lib.len() as u64 > MAX_FILE_BYTES
        || native_harness.len() as u64 > MAX_FILE_BYTES
        || translation_report.len() as u64 > MAX_FILE_BYTES
    {
        return Err("native evidence corpus, entry or artifact size invalid".into());
    }
    let evidence = NativeNumericEvidence {
        schema: NATIVE_NUMERIC_EVIDENCE_SCHEMA.into(),
        source_ref: corpus.source_ref.clone(),
        corpus_id: corpus.corpus_id.clone(),
        sources: source_inventory(source_root, paths)?,
        corpus_sha256: sha256_hex(corpus_bytes),
        native_cargo_manifest_sha256: sha256_hex(cargo_manifest),
        native_lib_sha256: sha256_hex(native_lib),
        native_harness_sha256: sha256_hex(native_harness),
        translation_report_sha256: sha256_hex(translation_report),
    };
    validate_evidence(&evidence)?;
    Ok(evidence)
}

pub(crate) fn read_evidence(native_project_dir: &Path) -> Result<NativeNumericEvidence, String> {
    let bytes = read_regular_file(
        &native_project_dir.join(NATIVE_NUMERIC_EVIDENCE_FILE),
        MAX_EVIDENCE_BYTES,
    )?;
    let evidence: NativeNumericEvidence = serde_json::from_slice(&bytes)
        .map_err(|error| format!("invalid native numeric evidence JSON: {error}"))?;
    validate_evidence(&evidence)?;
    Ok(evidence)
}

pub(crate) fn verify_native_inputs(
    native_project_dir: &Path,
    source_root: &Path,
    original_sources: &[SourceDigest],
    original_source_ref: &str,
    original_corpus_id: &str,
    original_corpus_sha256: &str,
) -> Result<NativeNumericEvidenceCheck, String> {
    let evidence = read_evidence(native_project_dir)?;
    if evidence.source_ref != original_source_ref
        || evidence.corpus_id != original_corpus_id
        || evidence.corpus_sha256 != original_corpus_sha256
    {
        return Err("native evidence is bound to a different original source/corpus".into());
    }
    compare_inventories(original_sources, &evidence.sources)?;
    let paths = evidence
        .sources
        .iter()
        .map(|source| source.path.clone())
        .collect::<Vec<_>>();
    let observed = source_inventory(source_root, &paths)?;
    compare_inventories(&evidence.sources, &observed)?;

    let cargo = read_regular_file(&native_project_dir.join("Cargo.toml"), MAX_FILE_BYTES)?;
    hash_checked(
        &cargo,
        &evidence.native_cargo_manifest_sha256,
        "generated Cargo manifest",
    )?;
    let lib = read_regular_file(&native_project_dir.join("src/lib.rs"), MAX_FILE_BYTES)?;
    hash_checked(
        &lib,
        &evidence.native_lib_sha256,
        "generated native library",
    )?;
    let harness = read_regular_file(
        &native_project_dir
            .join("src/bin")
            .join(NATIVE_NUMERIC_BIN_FILE),
        MAX_FILE_BYTES,
    )?;
    hash_checked(
        &harness,
        &evidence.native_harness_sha256,
        "generated native harness",
    )?;
    let report_bytes = read_regular_file(
        &native_project_dir.join("rustify-report.json"),
        MAX_FILE_BYTES,
    )?;
    hash_checked(
        &report_bytes,
        &evidence.translation_report_sha256,
        "native translation report",
    )?;
    let report: serde_json::Value = serde_json::from_slice(&report_bytes)
        .map_err(|error| format!("invalid source translation report: {error}"))?;
    let report_paths = report
        .get("source_paths")
        .and_then(serde_json::Value::as_array)
        .ok_or("native report is missing source_paths")?;
    let mut reported = BTreeSet::new();
    for path in report_paths {
        let item = path
            .as_str()
            .ok_or("native report source path is not text")?;
        if !reported.insert(item) {
            return Err("duplicate native translation report source".into());
        }
    }
    if reported.len() != evidence.sources.len()
        || !evidence
            .sources
            .iter()
            .all(|item| reported.contains(item.path.as_str()))
        || report.get("schema").and_then(serde_json::Value::as_str)
            != Some("rustify/native-numeric-cells@4")
        || report
            .get("source_entrypoint")
            .and_then(serde_json::Value::as_str)
            != Some(evidence.source_ref.as_str())
        || report
            .get("blockers")
            .and_then(serde_json::Value::as_array)
            .is_none_or(|items| !items.is_empty())
        || report
            .get("source_executed")
            .and_then(serde_json::Value::as_bool)
            != Some(false)
        || report
            .get("source_parity_verified")
            .and_then(serde_json::Value::as_bool)
            != Some(false)
    {
        return Err(
            "native translation report identity or unverified status mismatches evidence".into(),
        );
    }

    Ok(NativeNumericEvidenceCheck {
        schema: NATIVE_NUMERIC_EVIDENCE_SCHEMA.into(),
        source_ref: evidence.source_ref,
        corpus_id: evidence.corpus_id,
        source_files_checked: evidence.sources.len(),
        original_source_inventory_matched: true,
        original_corpus_sha256_matched: true,
        native_source_bytes_matched: true,
        generated_rust_bytes_matched: true,
        original_execution_verified: false,
        native_execution_verified: false,
        release_ready: false,
    })
}

pub fn compare_bound_numeric_evidence(
    manifest_path: &Path,
    source_root: &Path,
    corpus_path: &Path,
    original_snapshot_path: &Path,
    native_project_dir: &Path,
    native_snapshot_path: &Path,
) -> Result<BoundNumericDiffReport, String> {
    let capture = verify_external_numeric_capture(
        manifest_path,
        source_root,
        corpus_path,
        original_snapshot_path,
    )?;
    let original = read_original_capture_manifest(manifest_path)?;
    let native_evidence = verify_native_inputs(
        native_project_dir,
        source_root,
        &original.sources,
        &original.source_ref,
        &original.corpus_id,
        &original.corpus_sha256,
    )?;
    let (corpus, corpus_bytes) = read_original_numeric_corpus_and_bytes(corpus_path)?;
    hash_checked(
        &corpus_bytes,
        &original.corpus_sha256,
        "original case corpus",
    )?;
    let original_snapshot = read_snapshot(original_snapshot_path)?;
    let native_snapshot = read_snapshot(native_snapshot_path)?;
    if corpus.cases.len() != native_snapshot.cases.len()
        || corpus
            .cases
            .iter()
            .zip(&native_snapshot.cases)
            .any(|(input, actual)| {
                input.id != actual.id
                    || input.symbol != actual.symbol
                    || input.input_id != actual.input_id
            })
    {
        return Err(
            "generated native numeric snapshot does not match ordered original case corpus".into(),
        );
    }
    let comparison = compare(&original_snapshot, &native_snapshot)?;
    Ok(BoundNumericDiffReport {
        schema: BOUND_NUMERIC_DIFF_SCHEMA.into(),
        original_capture: capture,
        native_evidence,
        bounded_case_equality: comparison.comparison_passed,
        comparison,
        original_execution_verified: false,
        native_execution_verified: false,
        release_ready: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source(path: &str, data: &[u8]) -> SourceDigest {
        SourceDigest {
            path: path.into(),
            sha256: sha256_hex(data),
        }
    }

    #[test]
    fn mismatched_or_duplicate_original_native_inputs_fail_closed() {
        let original = vec![source("main.ts", b"a"), source("dep.ts", b"b")];
        let reversed = vec![source("dep.ts", b"b"), source("main.ts", b"a")];
        assert!(compare_inventories(&original, &reversed).is_ok());
        let mut changed = reversed.clone();
        changed[0].sha256 = sha256_hex(b"changed");
        assert!(compare_inventories(&original, &changed).is_err());
        changed = original.clone();
        changed.push(original[0].clone());
        assert!(compare_inventories(&original, &changed).is_err());
    }

    #[test]
    fn malformed_native_input_claims_are_rejected() {
        let mut item = NativeNumericEvidence {
            schema: NATIVE_NUMERIC_EVIDENCE_SCHEMA.into(),
            source_ref: "state.ts".into(),
            corpus_id: "r3.21-corpus".into(),
            sources: vec![source("state.ts", b"original source")],
            corpus_sha256: sha256_hex(b"corpus"),
            native_cargo_manifest_sha256: sha256_hex(b"cargo manifest"),
            native_lib_sha256: sha256_hex(b"rust"),
            native_harness_sha256: sha256_hex(b"runner source"),
            translation_report_sha256: sha256_hex(b"translation report"),
        };
        assert!(validate_evidence(&item).is_ok());
        item.native_lib_sha256 = "0".repeat(63);
        assert!(validate_evidence(&item).is_err());
        item.native_lib_sha256 = sha256_hex(b"rust");
        item.sources[0].path = "unrelated.ts".into();
        assert!(validate_evidence(&item).is_err());
    }
}
