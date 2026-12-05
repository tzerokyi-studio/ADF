use rustify_oracle::binary_seal::{make_native_binary_seal, write_native_binary_seal_new};
use rustify_oracle::evidence_packet::{
    make_numeric_evidence_packet, verify_numeric_evidence_packet, write_numeric_evidence_packet_new,
};
use rustify_oracle::execution::{
    Invocation, RunError, RunOptions, run_cases, verify_recording_inputs, write_recording_new,
};
use rustify_oracle::native_evidence::{NativeNumericEvidenceInputs, make_native_numeric_evidence};
use rustify_oracle::native_run::{NativeRunInputs, record_native_numeric_once};
use rustify_oracle::numeric_batch::{NumericBatchCase, NumericBatchManifest, verify_numeric_batch};
use rustify_oracle::observed_ts::{ObservedTsNumericInputs, compare_observed_ts_numeric_evidence};
use rustify_oracle::original_capture::OriginalCaseCorpus;
use rustify_oracle::sha256::sha256_hex;
use rustify_oracle::{diff, read_cases};
use serde::Serialize;
use serde_json::json;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        loop {
            let path = std::env::temp_dir().join(format!(
                "adf-evidence-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("scratch: {error}"),
            }
        }
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn compile(source: &Path, binary: &Path) {
    let built = Command::new("rustc")
        .args(["--edition=2024", "-D", "warnings"])
        .arg(source)
        .arg("-o")
        .arg(binary)
        .output()
        .expect("compile trusted native fixture");
    assert!(
        built.status.success(),
        "{}",
        String::from_utf8_lossy(&built.stderr)
    );
}

fn invocation(id: &str, mode: &str) -> Invocation {
    Invocation {
        id: id.into(),
        args: vec![mode.into()],
        stdin: "input".into(),
        env: BTreeMap::from([("ADF_FIXTURE".into(), "explicit".into())]),
        seed_files: BTreeMap::from([("seed.txt".into(), "seed".into())]),
        capture_files: vec!["output.txt".into()],
    }
}

#[test]
fn actual_record_replay_limits_and_input_identity() {
    let scratch = Scratch::new();
    let source = scratch.0.join("fixture.rs");
    let binary = scratch
        .0
        .join(format!("fixture{}", std::env::consts::EXE_SUFFIX));
    fs::write(
        &source,
        r#"
use std::io::Read;
fn main() {
    let mode = std::env::args().nth(1).unwrap();
    match mode.as_str() {
        "timeout" => std::thread::sleep(std::time::Duration::from_secs(2)),
        "stream" => print!("{}", "x".repeat(4096)),
        "file" => std::fs::write("output.txt", "x".repeat(4096)).unwrap(),
        "normal" => {
            let mut input = String::new();
            std::io::stdin().read_to_string(&mut input).unwrap();
            let seed = std::fs::read_to_string("seed.txt").unwrap();
            let value = std::env::var("ADF_FIXTURE").unwrap();
            println!("{input}:{seed}:{value}");
            eprint!("diagnostic");
            std::fs::write("output.txt", "owned fixture").unwrap();
            std::process::exit(7);
        }
        _ => panic!("unknown fixture"),
    }
}
"#,
    )
    .unwrap();
    compile(&source, &binary);
    let inputs = vec![invocation("normal", "normal")];
    let recording = scratch.0.join("record.jsonl");
    let mut options = RunOptions::new(&binary);
    assert!(run_cases(&inputs, &options).is_err());
    options.allow_execution = true;
    let observed = run_cases(&inputs, &options).unwrap();
    assert_eq!(observed[0].observation.exit_code, 7);
    assert_eq!(observed[0].observation.stdout, "input:seed:explicit\n");
    assert_eq!(observed[0].observation.stderr, "diagnostic");
    assert_eq!(
        observed[0].observation.written_files["output.txt"],
        "owned fixture"
    );
    write_recording_new(&recording, &inputs, &observed).unwrap();
    let saved = fs::read(&recording).unwrap();
    assert!(write_recording_new(&recording, &inputs, &observed).is_err());
    assert_eq!(fs::read(&recording).unwrap(), saved);
    verify_recording_inputs(&recording, &inputs).unwrap();
    let replay = run_cases(&inputs, &options).unwrap();
    assert!(diff(&read_cases(&recording).unwrap(), &replay).passed());
    let mut changed = inputs.clone();
    changed[0].stdin.push('!');
    assert!(verify_recording_inputs(&recording, &changed).is_err());
    let mut wrong = observed;
    wrong[0].id = "wrong".into();
    let invalid = scratch.0.join("invalid.jsonl");
    assert!(write_recording_new(&invalid, &inputs, &wrong).is_err());
    assert!(!invalid.exists());
    options.timeout = Duration::from_millis(100);
    assert!(matches!(
        run_cases(&[invocation("timeout", "timeout")], &options),
        Err(RunError::Timeout(_))
    ));
    options.timeout = Duration::from_secs(5);
    options.max_stream_bytes = 128;
    for mode in ["stream", "file"] {
        assert!(matches!(
            run_cases(&[invocation(mode, mode)], &options),
            Err(RunError::Limit(_))
        ));
    }
}

fn write_json(path: &Path, data: &impl Serialize) {
    fs::write(path, serde_json::to_vec(data).unwrap()).unwrap();
}

#[test]
fn actual_native_receipt_seal_packet_and_mixed_batch() {
    let scratch = Scratch::new();
    let root = &scratch.0;
    let source = root.join("source");
    let native = root.join("native");
    fs::create_dir(&source).unwrap();
    fs::create_dir_all(native.join("src/bin")).unwrap();
    let ts = b"export function value(): number { return 7; }\n";
    fs::write(source.join("state.ts"), ts).unwrap();
    let corpus_path = root.join("corpus.json");
    let original = root.join("original.json");
    let manifest = root.join("manifest.json");
    let snapshot = root.join("native.json");
    let receipt = root.join("receipt.json");
    let seal_path = root.join("seal.json");
    let packet_path = root.join("packet.json");
    let binary_name = format!("rustify_numeric_snapshot{}", std::env::consts::EXE_SUFFIX);
    let binary = native.join(&binary_name);
    let corpus_json = json!({
        "schema": "rustify/numeric-case-corpus@1", "source_ref": "state.ts",
        "corpus_id": "authored-fixture", "cases": [{"id": "value", "symbol": "value", "input_id": "none"}]
    });
    write_json(&corpus_path, &corpus_json);
    let corpus: OriginalCaseCorpus = serde_json::from_value(corpus_json).unwrap();
    let corpus_bytes = fs::read(&corpus_path).unwrap();
    let expected = json!({
        "schema": "rustify/numeric-snapshot@1", "role": "original",
        "capture_method": "external_unverified", "source_ref": "state.ts",
        "corpus_id": "authored-fixture", "cases": [{
            "id": "value", "symbol": "value", "input_id": "none",
            "outcome": {"kind": "number", "bits": "0x401c000000000000"}
        }]
    });
    write_json(&original, &expected);
    let mut output = expected;
    output["role"] = "native".into();
    output["capture_method"] = "native_execution".into();
    let encoded = serde_json::to_string(&output).unwrap();
    let (prefix, suffix) = encoded.split_once("0x401c000000000000").unwrap();
    let lib = b"pub fn value() -> f64 { 7.0 }\n";
    let harness = format!(
        "#[path = \"../lib.rs\"]\nmod library;\nfn main() {{ print!(\"{{}}0x{{:016x}}{{}}\", {prefix:?}, library::value().to_bits(), {suffix:?}); }}\n"
    );
    let cargo = b"[package]\nname = \"native_fixture\"\nversion = \"0.1.0\"\nedition = \"2024\"\n";
    let report = serde_json::to_vec(&json!({
        "schema": "rustify/native-numeric-cells@4", "source_paths": ["state.ts"],
        "source_entrypoint": "state.ts", "blockers": [],
        "source_executed": false, "source_parity_verified": false
    }))
    .unwrap();
    fs::write(native.join("Cargo.toml"), cargo).unwrap();
    fs::write(native.join("src/lib.rs"), lib).unwrap();
    let harness_path = native.join("src/bin/rustify_numeric_snapshot.rs");
    fs::write(&harness_path, &harness).unwrap();
    fs::write(native.join("rustify-report.json"), &report).unwrap();
    let sidecar = make_native_numeric_evidence(NativeNumericEvidenceInputs {
        source_root: &source,
        paths: &["state.ts".into()],
        corpus: &corpus,
        corpus_bytes: &corpus_bytes,
        cargo_manifest: cargo,
        native_lib: lib,
        native_harness: harness.as_bytes(),
        translation_report: &report,
    })
    .unwrap();
    write_json(&native.join("rustify-native-evidence.json"), &sidecar);
    write_json(
        &manifest,
        &json!({
            "schema": "rustify/original-numeric-capture@1", "source_ref": "state.ts",
            "corpus_id": "authored-fixture", "sources": sidecar.sources,
            "corpus_sha256": sha256_hex(&corpus_bytes),
            "original_snapshot_sha256": sha256_hex(&fs::read(&original).unwrap()),
            "stripped_typescript_sha256": sha256_hex(b"export function value() { return 7; }\n"),
            "runtime": {"language": "ts", "engine": "node-strip-types",
                "version": "synthetic-not-executed", "platform": "synthetic-not-executed"},
            "sandbox_claim": {"filesystem_restricted": false, "network_disabled": false,
                "process_restricted": false, "run_id": "authored-expectation-no-source-execution"}
        }),
    );
    compile(&harness_path, &binary);
    let run = |allow_execution| {
        record_native_numeric_once(NativeRunInputs {
            native_project_dir: &native,
            source_root: &source,
            corpus_path: &corpus_path,
            binary_path: &binary,
            new_snapshot_path: &snapshot,
            new_receipt_path: &receipt,
            allow_execution,
        })
    };
    assert!(run(false).is_err());
    assert!(!snapshot.exists() && !receipt.exists());
    let observed = run(true).unwrap();
    assert!(observed.local_process_observed);
    assert!(!observed.independent_execution_attested && !observed.release_ready);
    assert!(run(true).is_err());
    let seal = make_native_binary_seal(&native, &source, &corpus_path, &binary, &snapshot).unwrap();
    write_native_binary_seal_new(&seal_path, &seal).unwrap();
    let inputs = || ObservedTsNumericInputs {
        original_manifest_path: &manifest,
        source_root: &source,
        corpus_path: &corpus_path,
        original_snapshot_path: &original,
        native_project_dir: &native,
        binary_path: &binary,
        native_snapshot_path: &snapshot,
        native_receipt_path: &receipt,
        binary_seal_path: &seal_path,
    };
    let compared = compare_observed_ts_numeric_evidence(inputs()).unwrap();
    assert!(compared.finite_case_equality);
    assert!(
        !compared.original_execution_attested
            && !compared.native_execution_attested
            && !compared.release_ready
    );
    let packet = make_numeric_evidence_packet(inputs()).unwrap();
    write_numeric_evidence_packet_new(&packet_path, &packet).unwrap();
    assert_eq!(
        verify_numeric_evidence_packet(&packet_path, inputs()).unwrap(),
        packet
    );
    assert!(write_numeric_evidence_packet_new(&packet_path, &packet).is_err());
    let good = NumericBatchCase {
        id: "valid".into(),
        original_manifest: "manifest.json".into(),
        source_root: "source".into(),
        corpus: "corpus.json".into(),
        original_snapshot: "original.json".into(),
        native_project: "native".into(),
        native_binary: format!("native/{binary_name}"),
        native_snapshot: "native.json".into(),
        native_receipt: "receipt.json".into(),
        native_seal: "seal.json".into(),
        evidence_packet: Some("packet.json".into()),
    };
    let mut bad = good.clone();
    bad.id = "blocked".into();
    bad.native_receipt = "../outside.json".into();
    let batch_path = root.join("batch.json");
    write_json(
        &batch_path,
        &NumericBatchManifest {
            schema: "rustify/numeric-batch@1".into(),
            cases: vec![bad, good],
        },
    );
    let batch = verify_numeric_batch(&batch_path).unwrap();
    assert_eq!((batch.passed, batch.failed), (1, 1));
    assert!(!batch.passed() && !batch.release_ready);
    assert!(batch.results[0].error.is_some());
    assert!(batch.results[1].packet_checked);
    fs::write(native.join("src/lib.rs"), b"changed source").unwrap();
    assert!(verify_numeric_evidence_packet(&packet_path, inputs()).is_err());
    fs::write(native.join("src/lib.rs"), lib).unwrap();
    let mut changed = fs::read(&binary).unwrap();
    changed.push(0);
    fs::write(&binary, changed).unwrap();
    assert!(compare_observed_ts_numeric_evidence(inputs()).is_err());
}

#[test]
fn actual_reconstruction_two_executables() {
    let scratch = Scratch::new();
    let original = scratch.0.join("original.rs");
    let candidate = scratch.0.join("candidate.rs");
    let original_bin = scratch.0.join("original");
    let candidate_bin = scratch.0.join("candidate");
    fs::write(
        &original,
        r#"
fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("value") => println!("17"),
        Some("empty") => println!(""),
        _ => { eprintln!("invalid"); std::process::exit(2); }
    }
}
"#,
    )
    .unwrap();
    fs::write(
        &candidate,
        r#"
fn main() {
    let arg = std::env::args().nth(1);
    if arg.as_deref() == Some("value") {
        println!("{}", 8 + 9);
    } else if arg.as_deref() == Some("empty") {
        println!();
    } else {
        eprintln!("invalid");
        std::process::exit(2);
    }
}
"#,
    )
    .unwrap();
    compile(&original, &original_bin);
    compile(&candidate, &candidate_bin);
    let inputs: Vec<_> = ["value", "empty", "invalid"]
        .iter()
        .map(|mode| Invocation {
            id: (*mode).into(),
            args: vec![(*mode).into()],
            stdin: String::new(),
            env: BTreeMap::new(),
            seed_files: BTreeMap::new(),
            capture_files: Vec::new(),
        })
        .collect();
    let observe = |binary: &Path| {
        let mut options = RunOptions::new(binary);
        options.allow_execution = true;
        run_cases(&inputs, &options).unwrap()
    };
    let expected = observe(&original_bin);
    let actual = observe(&candidate_bin);
    let report = diff(&expected, &actual);
    assert!(report.passed());
    assert_eq!(report.matched, 3);
    assert_eq!(expected[2].observation.exit_code, 2);
    assert_eq!(expected[2].observation.stderr, "invalid\n");
    assert!(!diff(&expected, &actual[..2]).passed());
    let mut changed = actual;
    changed[0].observation.stdout = "18\n".into();
    assert!(!diff(&expected, &changed).passed());
    println!(
        "REA_FIXTURE_COMPARISON_PASS original_sha256={} candidate_sha256={} matched=3",
        sha256_hex(&fs::read(original_bin).unwrap()),
        sha256_hex(&fs::read(candidate_bin).unwrap())
    );
}
