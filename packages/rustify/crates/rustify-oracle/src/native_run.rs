
use crate::binary_seal::{native_binary_bytes, verify_native_binary_seal};
use crate::native_evidence::{NATIVE_NUMERIC_EVIDENCE_FILE, read_evidence, verify_native_inputs};
use crate::numeric::{CaptureMethod, NumericSnapshot, SnapshotRole, validate_snapshot};
use crate::original_capture::{read_original_numeric_corpus_and_bytes, read_regular_file};
use crate::sha256::sha256_hex;
use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

pub const NATIVE_RUN_RECEIPT_SCHEMA: &str = "rustify/native-numeric-run-receipt@1";
pub const NATIVE_RUN_CHECK_SCHEMA: &str = "rustify/native-numeric-run-check@1";
const OUTPUT_LIMIT: usize = 4 * 1024 * 1024;
const STDERR_LIMIT: usize = 64 * 1024;
const RECEIPT_LIMIT: u64 = 256 * 1024;
const WALL_TIMEOUT_MS: u64 = 5_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NativeRunReceipt {
    pub schema: String,
    pub source_ref: String,
    pub corpus_id: String,
    pub corpus_sha256: String,
    pub native_evidence_sha256: String,
    pub binary_sha256: String,
    pub stdout_snapshot_sha256: String,
    pub stdout_bytes: usize,
    pub exit_code: i32,
    pub timeout_limit_ms: u64,
    pub elapsed_ms: u64,
    pub local_process_observed: bool,
    pub source_execution_observed: bool,
    pub independent_execution_attested: bool,
    pub snapshot_producer_attested: bool,
    pub release_ready: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NativeRunReceiptCheck {
    pub schema: String,
    pub source_ref: String,
    pub corpus_id: String,
    pub local_receipt_byte_consistency: bool,
    pub binary_seal_consistent: bool,
    pub local_process_observed_declared: bool,
    pub independent_execution_attested: bool,
    pub snapshot_producer_attested: bool,
    pub release_ready: bool,
}

pub struct NativeRunInputs<'a> {
    pub native_project_dir: &'a Path,
    pub source_root: &'a Path,
    pub corpus_path: &'a Path,
    pub binary_path: &'a Path,
    pub new_snapshot_path: &'a Path,
    pub new_receipt_path: &'a Path,
    pub allow_execution: bool,
}

pub struct NativeRunCheckInputs<'a> {
    pub native_project_dir: &'a Path,
    pub source_root: &'a Path,
    pub corpus_path: &'a Path,
    pub binary_path: &'a Path,
    pub native_snapshot_path: &'a Path,
    pub receipt_path: &'a Path,
    pub binary_seal_path: &'a Path,
}

fn output_path_allowed(path: &Path) -> Result<(), String> {
    if path.extension().and_then(|name| name.to_str()) != Some("json") {
        return Err("native recording outputs must have a .json extension".into());
    }
    if path.symlink_metadata().is_ok() {
        return Err(format!(
            "native recording output already exists: {}",
            path.display()
        ));
    }
    Ok(())
}

fn read_bounded<R: Read>(mut pipe: R, limit: usize) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    pipe.by_ref()
        .take((limit + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("reading child output: {error}"))?;
    if bytes.len() > limit {
        return Err("native child exceeded output byte limit".into());
    }
    Ok(bytes)
}

fn verify_numeric_bytes(
    bytes: &[u8],
    corpus: &crate::original_capture::OriginalCaseCorpus,
) -> Result<(), String> {
    if bytes.is_empty() || bytes.len() > OUTPUT_LIMIT {
        return Err("native numeric stdout must be a bounded nonempty JSON snapshot".into());
    }
    let snapshot: NumericSnapshot = serde_json::from_slice(bytes)
        .map_err(|error| format!("invalid native stdout numeric JSON: {error}"))?;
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
        return Err("native stdout identities/order do not match the exact corpus".into());
    }
    Ok(())
}

fn check_inputs(
    native_project_dir: &Path,
    source_root: &Path,
    corpus_path: &Path,
) -> Result<(crate::original_capture::OriginalCaseCorpus, String, String), String> {
    let evidence = read_evidence(native_project_dir)?;
    verify_native_inputs(
        native_project_dir,
        source_root,
        &evidence.sources,
        &evidence.source_ref,
        &evidence.corpus_id,
        &evidence.corpus_sha256,
    )?;
    let (corpus, corpus_bytes) = read_original_numeric_corpus_and_bytes(corpus_path)?;
    let corpus_hash = sha256_hex(&corpus_bytes);
    if evidence.source_ref != corpus.source_ref
        || evidence.corpus_id != corpus.corpus_id
        || evidence.corpus_sha256 != corpus_hash
    {
        return Err("native recorder's source and corpus are not bound to generated inputs".into());
    }
    let sidecar = read_regular_file(
        &native_project_dir.join(NATIVE_NUMERIC_EVIDENCE_FILE),
        RECEIPT_LIMIT,
    )?;
    Ok((corpus, corpus_hash, sha256_hex(&sidecar)))
}

pub fn record_native_numeric_once(inputs: NativeRunInputs<'_>) -> Result<NativeRunReceipt, String> {
    if !inputs.allow_execution {
        return Err("native numeric execution requires explicit --allow-execution".into());
    }
    if inputs.new_snapshot_path == inputs.new_receipt_path {
        return Err("native snapshot and run receipt must use different output paths".into());
    }
    output_path_allowed(inputs.new_snapshot_path)?;
    output_path_allowed(inputs.new_receipt_path)?;

    let (corpus, corpus_hash, sidecar_hash) = check_inputs(
        inputs.native_project_dir,
        inputs.source_root,
        inputs.corpus_path,
    )?;
    let binary_hash = sha256_hex(&native_binary_bytes(inputs.binary_path)?);
    let executable_path = fs::canonicalize(inputs.binary_path)
        .map_err(|error| format!("canonicalize native executable: {error}"))?;

    let mut snapshot_file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(inputs.new_snapshot_path)
        .map_err(|error| format!("reserve native snapshot: {error}"))?;
    let mut receipt_file = match OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(inputs.new_receipt_path)
    {
        Ok(file) => file,
        Err(error) => {
            drop(snapshot_file);
            let _ = fs::remove_file(inputs.new_snapshot_path);
            return Err(format!("reserve native run receipt: {error}"));
        }
    };

    let result = (|| {
        let started = Instant::now();
        let mut child = Command::new(&executable_path)
            .current_dir(inputs.native_project_dir)
            .env_clear()
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| format!("launch explicitly selected native binary: {error}"))?;
        let stdout = child
            .stdout
            .take()
            .ok_or("native stdout pipe unavailable")?;
        let stderr = child
            .stderr
            .take()
            .ok_or("native stderr pipe unavailable")?;
        let out_thread = thread::spawn(move || read_bounded(stdout, OUTPUT_LIMIT));
        let err_thread = thread::spawn(move || read_bounded(stderr, STDERR_LIMIT));

        let (status, timed_out) = loop {
            match child.try_wait() {
                Ok(Some(status)) => break (status, false),
                Ok(None) if started.elapsed() < Duration::from_millis(WALL_TIMEOUT_MS) => {
                    thread::sleep(Duration::from_millis(10));
                }
                Ok(None) => {
                    let _ = child.kill();
                    let status = child
                        .wait()
                        .map_err(|error| format!("reap timed-out child: {error}"))?;
                    break (status, true);
                }
                Err(error) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(format!("wait for native child: {error}"));
                }
            }
        };
        let stdout = out_thread
            .join()
            .map_err(|_| "native stdout reader panicked".to_owned())??;
        let stderr = err_thread
            .join()
            .map_err(|_| "native stderr reader panicked".to_owned())??;
        if timed_out {
            return Err("native numeric process exceeded five-second wall timeout".into());
        }
        if !status.success() || !stderr.is_empty() {
            return Err(format!(
                "native numeric child failed (exit {:?}; stderr {} bytes)",
                status.code(),
                stderr.len()
            ));
        }
        verify_numeric_bytes(&stdout, &corpus)?;
        if sha256_hex(&native_binary_bytes(inputs.binary_path)?) != binary_hash {
            return Err("native executable bytes changed during local recording".into());
        }
        check_inputs(
            inputs.native_project_dir,
            inputs.source_root,
            inputs.corpus_path,
        )?;
        let elapsed_ms = started.elapsed().as_millis().min(u128::from(u64::MAX)) as u64;
        let receipt = NativeRunReceipt {
            schema: NATIVE_RUN_RECEIPT_SCHEMA.into(),
            source_ref: corpus.source_ref,
            corpus_id: corpus.corpus_id,
            corpus_sha256: corpus_hash,
            native_evidence_sha256: sidecar_hash,
            binary_sha256: binary_hash,
            stdout_snapshot_sha256: sha256_hex(&stdout),
            stdout_bytes: stdout.len(),
            exit_code: status
                .code()
                .ok_or("native process did not supply an exit code")?,
            timeout_limit_ms: WALL_TIMEOUT_MS,
            elapsed_ms,
            local_process_observed: true,
            source_execution_observed: false,
            independent_execution_attested: false,
            snapshot_producer_attested: false,
            release_ready: false,
        };
        let mut encoded = serde_json::to_vec_pretty(&receipt).map_err(|error| error.to_string())?;
        encoded.push(b'\n');
        snapshot_file
            .write_all(&stdout)
            .map_err(|error| format!("write native snapshot: {error}"))?;
        receipt_file
            .write_all(&encoded)
            .map_err(|error| format!("write native receipt: {error}"))?;
        snapshot_file.flush().map_err(|error| error.to_string())?;
        receipt_file.flush().map_err(|error| error.to_string())?;
        Ok(receipt)
    })();
    if result.is_err() {
        drop(snapshot_file);
        drop(receipt_file);
        let _ = fs::remove_file(inputs.new_snapshot_path);
        let _ = fs::remove_file(inputs.new_receipt_path);
    }
    result
}

pub fn verify_native_run_receipt(
    inputs: NativeRunCheckInputs<'_>,
) -> Result<NativeRunReceiptCheck, String> {
    let (corpus, corpus_hash, sidecar_hash) = check_inputs(
        inputs.native_project_dir,
        inputs.source_root,
        inputs.corpus_path,
    )?;
    verify_native_binary_seal(
        inputs.native_project_dir,
        inputs.source_root,
        inputs.corpus_path,
        inputs.binary_path,
        inputs.native_snapshot_path,
        inputs.binary_seal_path,
    )?;
    let native_bytes = read_regular_file(inputs.native_snapshot_path, OUTPUT_LIMIT as u64)?;
    verify_numeric_bytes(&native_bytes, &corpus)?;
    let binary_hash = sha256_hex(&native_binary_bytes(inputs.binary_path)?);
    let bytes = read_regular_file(inputs.receipt_path, RECEIPT_LIMIT)?;
    let receipt: NativeRunReceipt = serde_json::from_slice(&bytes)
        .map_err(|error| format!("invalid native run receipt: {error}"))?;
    if receipt.schema != NATIVE_RUN_RECEIPT_SCHEMA
        || receipt.source_ref != corpus.source_ref
        || receipt.corpus_id != corpus.corpus_id
        || receipt.corpus_sha256 != corpus_hash
        || receipt.native_evidence_sha256 != sidecar_hash
        || receipt.binary_sha256 != binary_hash
        || receipt.stdout_snapshot_sha256 != sha256_hex(&native_bytes)
        || receipt.stdout_bytes != native_bytes.len()
        || receipt.exit_code != 0
        || receipt.timeout_limit_ms != WALL_TIMEOUT_MS
        || receipt.elapsed_ms > WALL_TIMEOUT_MS + 1_000
        || !receipt.local_process_observed
        || receipt.source_execution_observed
        || receipt.independent_execution_attested
        || receipt.snapshot_producer_attested
        || receipt.release_ready
    {
        return Err(
            "native run receipt is inconsistent with the supplied binary/snapshot evidence".into(),
        );
    }
    Ok(NativeRunReceiptCheck {
        schema: NATIVE_RUN_CHECK_SCHEMA.into(),
        source_ref: corpus.source_ref,
        corpus_id: corpus.corpus_id,
        local_receipt_byte_consistency: true,
        binary_seal_consistent: true,
        local_process_observed_declared: true,
        independent_execution_attested: false,
        snapshot_producer_attested: false,
        release_ready: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opt_in_is_mandatory_before_running_any_binary() {
        let path = Path::new("/nonexistent-rustify-executable");
        let err = record_native_numeric_once(NativeRunInputs {
            native_project_dir: path,
            source_root: path,
            corpus_path: path,
            binary_path: path,
            new_snapshot_path: Path::new("/nonexistent-rustify-native-snapshot.json"),
            new_receipt_path: Path::new("/nonexistent-rustify-native-receipt.json"),
            allow_execution: false,
        })
        .unwrap_err();
        assert!(err.contains("--allow-execution"));
    }

    #[test]
    fn output_suffix_and_snapshot_identity_fail_closed() {
        assert!(output_path_allowed(Path::new("untrusted-output.txt")).is_err());
        let corpus = crate::original_capture::OriginalCaseCorpus {
            schema: crate::original_capture::ORIGINAL_CAPTURE_CORPUS_SCHEMA.into(),
            source_ref: "state.ts".into(),
            corpus_id: "unit-only".into(),
            cases: Vec::new(),
        };
        assert!(verify_numeric_bytes(b"{}", &corpus).is_err());
        assert!(read_bounded(&b"abcd"[..], 3).is_err());
    }
}
