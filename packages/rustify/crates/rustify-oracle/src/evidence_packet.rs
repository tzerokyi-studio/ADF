
use crate::native_evidence::NATIVE_NUMERIC_EVIDENCE_FILE;
use crate::observed_ts::{ObservedTsNumericInputs, compare_observed_ts_numeric_evidence};
use crate::original_capture::read_regular_file;
use crate::sha256::sha256_hex;
use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

pub const EVIDENCE_PACKET_SCHEMA: &str = "rustify/numeric-evidence-packet@1";
const MAX_PACKET_BYTES: u64 = 8 * 1024 * 1024;
const MAX_META_BYTES: u64 = 256 * 1024;
const MAX_NUMERIC_BYTES: u64 = 4 * 1024 * 1024;
const MAX_BINARY_BYTES: u64 = 128 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvidenceByteDigest {
    pub role: String,
    pub sha256: String,
    pub bytes: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NumericEvidencePacket {
    pub schema: String,
    pub source_ref: String,
    pub corpus_id: String,
    pub inputs: Vec<EvidenceByteDigest>,
    pub observed_report_sha256: String,
    pub compared_cases: usize,
    pub mismatched_cases: usize,
    pub finite_case_equality: bool,
    pub original_execution_attested: bool,
    pub native_execution_attested: bool,
    pub os_sandbox_attested: bool,
    pub build_provenance_attested: bool,
    pub release_ready: bool,
}

fn digest_input(role: &str, path: &Path, limit: u64) -> Result<EvidenceByteDigest, String> {
    let bytes = read_regular_file(path, limit)?;
    Ok(EvidenceByteDigest {
        role: role.into(),
        sha256: sha256_hex(&bytes),
        bytes: bytes.len(),
    })
}

pub fn make_numeric_evidence_packet(
    inputs: ObservedTsNumericInputs<'_>,
) -> Result<NumericEvidencePacket, String> {
    let report = compare_observed_ts_numeric_evidence(ObservedTsNumericInputs {
        original_manifest_path: inputs.original_manifest_path,
        source_root: inputs.source_root,
        corpus_path: inputs.corpus_path,
        original_snapshot_path: inputs.original_snapshot_path,
        native_project_dir: inputs.native_project_dir,
        binary_path: inputs.binary_path,
        native_snapshot_path: inputs.native_snapshot_path,
        native_receipt_path: inputs.native_receipt_path,
        binary_seal_path: inputs.binary_seal_path,
    })?;
    let sidecar = inputs.native_project_dir.join(NATIVE_NUMERIC_EVIDENCE_FILE);
    let files: [(&str, &Path, u64); 8] = [
        (
            "original_manifest",
            inputs.original_manifest_path,
            MAX_META_BYTES,
        ),
        ("case_corpus", inputs.corpus_path, MAX_NUMERIC_BYTES),
        (
            "original_snapshot",
            inputs.original_snapshot_path,
            MAX_NUMERIC_BYTES,
        ),
        ("native_generated_inputs", &sidecar, MAX_META_BYTES),
        ("native_binary", inputs.binary_path, MAX_BINARY_BYTES),
        (
            "native_snapshot",
            inputs.native_snapshot_path,
            MAX_NUMERIC_BYTES,
        ),
        (
            "native_run_receipt",
            inputs.native_receipt_path,
            MAX_META_BYTES,
        ),
        (
            "native_binary_seal",
            inputs.binary_seal_path,
            MAX_META_BYTES,
        ),
    ];
    let digests: Vec<_> = files
        .iter()
        .map(|(role, path, limit)| digest_input(role, path, *limit))
        .collect::<Result<_, _>>()?;
    let checked_again = compare_observed_ts_numeric_evidence(inputs)?;
    let checked_report_bytes = serde_json::to_vec(&checked_again).map_err(|e| e.to_string())?;
    let first_report_bytes = serde_json::to_vec(&report).map_err(|e| e.to_string())?;
    if first_report_bytes != checked_report_bytes {
        return Err("comparison evidence changed while preparing packet".into());
    }
    Ok(NumericEvidencePacket {
        schema: EVIDENCE_PACKET_SCHEMA.into(),
        source_ref: report
            .bound_binary
            .bound_evidence
            .original_capture
            .source_ref,
        corpus_id: report
            .bound_binary
            .bound_evidence
            .original_capture
            .corpus_id,
        inputs: digests,
        observed_report_sha256: sha256_hex(&checked_report_bytes),
        compared_cases: report.bound_binary.bound_evidence.comparison.original_cases,
        mismatched_cases: report.diagnostics.differences.len(),
        finite_case_equality: report.finite_case_equality,
        original_execution_attested: false,
        native_execution_attested: false,
        os_sandbox_attested: false,
        build_provenance_attested: false,
        release_ready: false,
    })
}

pub fn write_numeric_evidence_packet_new(
    path: &Path,
    packet: &NumericEvidencePacket,
) -> Result<(), String> {
    if path.extension().and_then(|extension| extension.to_str()) != Some("json") {
        return Err("packet output must have a .json extension".into());
    }
    let mut bytes = serde_json::to_vec_pretty(packet).map_err(|e| e.to_string())?;
    bytes.push(b'\n');
    if bytes.len() as u64 > MAX_PACKET_BYTES {
        return Err("numeric evidence packet exceeds 8 MiB".into());
    }
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| format!("create numeric evidence packet: {e}"))?;
    if let Err(error) = file.write_all(&bytes).and_then(|()| file.flush()) {
        drop(file);
        let _ = fs::remove_file(path);
        return Err(format!("write numeric evidence packet: {error}"));
    }
    Ok(())
}

pub fn verify_numeric_evidence_packet(
    path: &Path,
    inputs: ObservedTsNumericInputs<'_>,
) -> Result<NumericEvidencePacket, String> {
    let bytes = read_regular_file(path, MAX_PACKET_BYTES)?;
    let saved: NumericEvidencePacket =
        serde_json::from_slice(&bytes).map_err(|e| format!("invalid evidence packet: {e}"))?;
    let actual = make_numeric_evidence_packet(inputs)?;
    if saved != actual {
        return Err("numeric evidence packet no longer matches supplied bytes".into());
    }
    Ok(actual)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn immutable_packet_output_rejects_rewrites_and_extensions() {
        let base = std::env::temp_dir().join(format!(
            "rustify-r326-{}-{}",
            std::process::id(),
            "packet-test",
        ));
        let packet = NumericEvidencePacket {
            schema: EVIDENCE_PACKET_SCHEMA.into(),
            source_ref: "a.ts".into(),
            corpus_id: "case-set".into(),
            inputs: Vec::new(),
            observed_report_sha256: "0".repeat(64),
            compared_cases: 0,
            mismatched_cases: 0,
            finite_case_equality: false,
            original_execution_attested: false,
            native_execution_attested: false,
            os_sandbox_attested: false,
            build_provenance_attested: false,
            release_ready: false,
        };
        let file = base.with_extension("json");
        fs::write(&file, b"preserve").unwrap();
        assert!(write_numeric_evidence_packet_new(&file, &packet).is_err());
        assert_eq!(fs::read(&file).unwrap(), b"preserve");
        fs::remove_file(file).unwrap();
        assert!(write_numeric_evidence_packet_new(&base, &packet).is_err());
    }
}
