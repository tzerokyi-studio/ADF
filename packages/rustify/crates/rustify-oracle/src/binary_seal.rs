
use crate::native_evidence::{
    BoundNumericDiffReport, NATIVE_NUMERIC_EVIDENCE_FILE, compare_bound_numeric_evidence,
    read_evidence, verify_native_inputs,
};
use crate::numeric::{CaptureMethod, NumericSnapshot, SnapshotRole, validate_snapshot};
use crate::original_capture::{read_original_numeric_corpus_and_bytes, read_regular_file};
use crate::sha256::sha256_hex;
use serde::{Deserialize, Serialize};
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

pub const NATIVE_BINARY_SEAL_SCHEMA: &str = "rustify/native-numeric-binary-seal@1";
pub const NATIVE_BINARY_SEAL_CHECK_SCHEMA: &str = "rustify/native-numeric-binary-check@1";
pub const BOUND_BINARY_DIFF_SCHEMA: &str = "rustify/bound-binary-numeric-diff@1";

const MAX_META_BYTES: u64 = 256 * 1024;
const MAX_SNAPSHOT_BYTES: u64 = 4 * 1024 * 1024;
const MAX_BINARY_BYTES: u64 = 128 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NativeBinarySeal {
    pub schema: String,
    pub source_ref: String,
    pub corpus_id: String,
    pub native_evidence_sha256: String,
    pub corpus_sha256: String,
    pub native_snapshot_sha256: String,
    pub binary_sha256: String,
    pub binary_size_bytes: u64,
    pub executable_format: String,
    pub build_provenance_verified: bool,
    pub native_execution_verified: bool,
    pub snapshot_producer_verified: bool,
    pub release_ready: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NativeBinarySealCheck {
    pub schema: String,
    pub source_ref: String,
    pub corpus_id: String,
    pub generated_inputs_sha256_checked: bool,
    pub native_snapshot_sha256_checked: bool,
    pub compiled_binary_sha256_checked: bool,
    pub binary_size_bytes: u64,
    pub executable_format: String,
    pub build_provenance_verified: bool,
    pub native_execution_verified: bool,
    pub snapshot_producer_verified: bool,
    pub release_ready: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoundBinaryNumericDiffReport {
    pub schema: String,
    pub bound_evidence: BoundNumericDiffReport,
    pub native_binary: NativeBinarySealCheck,
    pub bounded_case_equality: bool,
    pub original_execution_verified: bool,
    pub native_execution_verified: bool,
    pub build_provenance_verified: bool,
    pub release_ready: bool,
}

fn executable_format(bytes: &[u8]) -> Result<&'static str, String> {
    if bytes.starts_with(b"\x7fELF") {
        Ok("elf")
    } else if bytes.starts_with(b"MZ") {
        Ok("pe")
    } else if bytes.starts_with(&[0xfe, 0xed, 0xfa, 0xce])
        || bytes.starts_with(&[0xce, 0xfa, 0xed, 0xfe])
        || bytes.starts_with(&[0xfe, 0xed, 0xfa, 0xcf])
        || bytes.starts_with(&[0xcf, 0xfa, 0xed, 0xfe])
        || bytes.starts_with(&[0xca, 0xfe, 0xba, 0xbe])
        || bytes.starts_with(&[0xbe, 0xba, 0xfe, 0xca])
    {
        Ok("mach-o")
    } else {
        Err("native numeric binary must have ELF, PE or Mach-O magic bytes".into())
    }
}

pub(crate) fn native_binary_bytes(binary_path: &Path) -> Result<Vec<u8>, String> {
    if !matches!(
        binary_path.file_name().and_then(|name| name.to_str()),
        Some("rustify_numeric_snapshot" | "rustify_numeric_snapshot.exe")
    ) {
        return Err("compiled binary filename must be rustify_numeric_snapshot[.exe]".into());
    }
    let bytes = read_regular_file(binary_path, MAX_BINARY_BYTES)?;
    if bytes.is_empty() {
        return Err("compiled binary is empty".into());
    }
    executable_format(&bytes)?;
    Ok(bytes)
}

fn native_snapshot_bytes(
    snapshot_path: &Path,
    corpus: &crate::original_capture::OriginalCaseCorpus,
) -> Result<Vec<u8>, String> {
    let bytes = read_regular_file(snapshot_path, MAX_SNAPSHOT_BYTES)?;
    let snapshot: NumericSnapshot = serde_json::from_slice(&bytes)
        .map_err(|error| format!("invalid native numeric snapshot: {error}"))?;
    validate_snapshot(&snapshot)?;
    if snapshot.role != SnapshotRole::Native
        || snapshot.capture_method != CaptureMethod::NativeExecution
        || snapshot.source_ref != corpus.source_ref
        || snapshot.corpus_id != corpus.corpus_id
        || snapshot.cases.len() != corpus.cases.len()
        || snapshot
            .cases
            .iter()
            .zip(&corpus.cases)
            .any(|(actual, input)| {
                actual.id != input.id
                    || actual.symbol != input.symbol
                    || actual.input_id != input.input_id
            })
    {
        return Err("native numeric snapshot is not aligned to the exact input corpus".into());
    }
    Ok(bytes)
}

pub fn make_native_binary_seal(
    native_project_dir: &Path,
    source_root: &Path,
    corpus_path: &Path,
    binary_path: &Path,
    native_snapshot_path: &Path,
) -> Result<NativeBinarySeal, String> {
    let input_evidence = read_evidence(native_project_dir)?;
    verify_native_inputs(
        native_project_dir,
        source_root,
        &input_evidence.sources,
        &input_evidence.source_ref,
        &input_evidence.corpus_id,
        &input_evidence.corpus_sha256,
    )?;
    let (corpus, corpus_bytes) = read_original_numeric_corpus_and_bytes(corpus_path)?;
    if corpus.source_ref != input_evidence.source_ref
        || corpus.corpus_id != input_evidence.corpus_id
        || sha256_hex(&corpus_bytes) != input_evidence.corpus_sha256
    {
        return Err("native binary seal source/corpus identity mismatch".into());
    }
    let snapshot_bytes = native_snapshot_bytes(native_snapshot_path, &corpus)?;
    let binary_bytes = native_binary_bytes(binary_path)?;
    let evidence_bytes = read_regular_file(
        &native_project_dir.join(NATIVE_NUMERIC_EVIDENCE_FILE),
        MAX_META_BYTES,
    )?;
    Ok(NativeBinarySeal {
        schema: NATIVE_BINARY_SEAL_SCHEMA.into(),
        source_ref: corpus.source_ref,
        corpus_id: corpus.corpus_id,
        native_evidence_sha256: sha256_hex(&evidence_bytes),
        corpus_sha256: sha256_hex(&corpus_bytes),
        native_snapshot_sha256: sha256_hex(&snapshot_bytes),
        binary_sha256: sha256_hex(&binary_bytes),
        binary_size_bytes: binary_bytes.len() as u64,
        executable_format: executable_format(&binary_bytes)?.into(),
        build_provenance_verified: false,
        native_execution_verified: false,
        snapshot_producer_verified: false,
        release_ready: false,
    })
}

pub fn write_native_binary_seal_new(
    destination: &Path,
    seal: &NativeBinarySeal,
) -> Result<(), String> {
    if destination.extension().and_then(|name| name.to_str()) != Some("json") {
        return Err("numeric binary seal destination must end with .json".into());
    }
    let mut encoded = serde_json::to_vec_pretty(seal)
        .map_err(|error| format!("serialize native binary seal: {error}"))?;
    encoded.push(b'\n');
    if encoded.len() as u64 > MAX_META_BYTES {
        return Err("native numeric binary seal exceeds metadata limit".into());
    }
    let mut output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(destination)
        .map_err(|error| format!("seal output {}: {error}", destination.display()))?;
    output
        .write_all(&encoded)
        .map_err(|error| format!("writing seal {}: {error}", destination.display()))?;
    output
        .flush()
        .map_err(|error| format!("flushing seal {}: {error}", destination.display()))?;
    Ok(())
}

pub fn verify_native_binary_seal(
    native_project_dir: &Path,
    source_root: &Path,
    corpus_path: &Path,
    binary_path: &Path,
    native_snapshot_path: &Path,
    seal_path: &Path,
) -> Result<NativeBinarySealCheck, String> {
    let bytes = read_regular_file(seal_path, MAX_META_BYTES)?;
    let sealed: NativeBinarySeal = serde_json::from_slice(&bytes)
        .map_err(|error| format!("invalid native binary seal: {error}"))?;
    let actual = make_native_binary_seal(
        native_project_dir,
        source_root,
        corpus_path,
        binary_path,
        native_snapshot_path,
    )?;
    if sealed != actual {
        return Err("compiled binary / native snapshot / build-input seal SHA-256 mismatch".into());
    }
    Ok(NativeBinarySealCheck {
        schema: NATIVE_BINARY_SEAL_CHECK_SCHEMA.into(),
        source_ref: actual.source_ref,
        corpus_id: actual.corpus_id,
        generated_inputs_sha256_checked: true,
        native_snapshot_sha256_checked: true,
        compiled_binary_sha256_checked: true,
        binary_size_bytes: actual.binary_size_bytes,
        executable_format: actual.executable_format,
        build_provenance_verified: false,
        native_execution_verified: false,
        snapshot_producer_verified: false,
        release_ready: false,
    })
}

pub struct BoundBinaryNumericInputs<'a> {
    pub original_manifest_path: &'a Path,
    pub source_root: &'a Path,
    pub corpus_path: &'a Path,
    pub original_snapshot_path: &'a Path,
    pub native_project_dir: &'a Path,
    pub binary_path: &'a Path,
    pub native_snapshot_path: &'a Path,
    pub seal_path: &'a Path,
}

pub fn compare_bound_binary_numeric_evidence(
    inputs: BoundBinaryNumericInputs<'_>,
) -> Result<BoundBinaryNumericDiffReport, String> {
    let BoundBinaryNumericInputs {
        original_manifest_path,
        source_root,
        corpus_path,
        original_snapshot_path,
        native_project_dir,
        binary_path,
        native_snapshot_path,
        seal_path,
    } = inputs;
    let bound_evidence = compare_bound_numeric_evidence(
        original_manifest_path,
        source_root,
        corpus_path,
        original_snapshot_path,
        native_project_dir,
        native_snapshot_path,
    )?;
    let native_binary = verify_native_binary_seal(
        native_project_dir,
        source_root,
        corpus_path,
        binary_path,
        native_snapshot_path,
        seal_path,
    )?;
    let bounded_case_equality = bound_evidence.bounded_case_equality;
    Ok(BoundBinaryNumericDiffReport {
        schema: BOUND_BINARY_DIFF_SCHEMA.into(),
        bound_evidence,
        native_binary,
        bounded_case_equality,
        original_execution_verified: false,
        native_execution_verified: false,
        build_provenance_verified: false,
        release_ready: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn executable_magic_is_not_an_attestation() {
        assert_eq!(executable_format(b"\x7fELFfake"), Ok("elf"));
        assert_eq!(executable_format(b"MZfake"), Ok("pe"));
        assert_eq!(executable_format(&[0xcf, 0xfa, 0xed, 0xfe]), Ok("mach-o"));
        assert!(executable_format(b"#!/bin/sh").is_err());
        assert!(executable_format(b"").is_err());
    }

    #[test]
    fn unsigned_seal_never_claims_execution_or_compilation() {
        let seal = NativeBinarySeal {
            schema: NATIVE_BINARY_SEAL_SCHEMA.into(),
            source_ref: "state.ts".into(),
            corpus_id: "r3.22-fixture".into(),
            native_evidence_sha256: sha256_hex(b"sidecar"),
            corpus_sha256: sha256_hex(b"corpus"),
            native_snapshot_sha256: sha256_hex(b"snapshot"),
            binary_sha256: sha256_hex(b"\x7fELFfake"),
            binary_size_bytes: 8,
            executable_format: "elf".into(),
            build_provenance_verified: false,
            native_execution_verified: false,
            snapshot_producer_verified: false,
            release_ready: false,
        };
        let encoded = serde_json::to_vec(&seal).unwrap();
        assert_eq!(
            serde_json::from_slice::<NativeBinarySeal>(&encoded).unwrap(),
            seal
        );
        let mut forged = seal.clone();
        forged.native_execution_verified = true;
        assert_ne!(forged, seal);
        forged = seal;
        forged.binary_sha256 = sha256_hex(b"tampered");
        assert_ne!(forged.binary_sha256, sha256_hex(b"\x7fELFfake"));
    }
}
