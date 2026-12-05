use rustify_gate::assess;
use rustify_oracle::{DifferenceKind, diff, read_cases};
use std::path::Path;

fn fixture(name: &str) -> Vec<rustify_oracle::Case> {
    read_cases(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/oracle")
            .join(name),
    )
    .expect("checked-in observation fixture")
}

#[test]
fn source_oracle_and_gate_compose_without_a_second_comparator() {
    let expected = fixture("expected.jsonl");
    let actual = fixture("actual.jsonl");
    let observed = diff(&expected, &actual);
    assert!(observed.passed());
    assert_eq!(observed.matched, 2);
    assert!(assess(&observed, 0, 0).ready);
    assert!(!assess(&observed, 1, 0).ready);
    assert!(!assess(&observed, 0, 1).ready);

    let mismatch = diff(&expected, &fixture("mismatch.jsonl"));
    assert_eq!(mismatch.differences[0].kind, DifferenceKind::Mismatch);
    assert!(!assess(&mismatch, 0, 0).ready);
    let missing = diff(&expected, &actual[..1]);
    assert_eq!(missing.differences[0].kind, DifferenceKind::MissingActual);
    assert!(!assess(&missing, 0, 0).ready);
    let extra = diff(&expected[..1], &actual);
    assert_eq!(extra.differences[0].kind, DifferenceKind::UnexpectedActual);
    assert!(!assess(&extra, 0, 0).ready);
    assert!(!assess(&diff(&[], &[]), 0, 0).ready);
}

#[test]
fn duplicate_case_ids_are_rejected_at_file_boundary() {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/oracle/duplicate-case-id.jsonl");
    assert!(matches!(
        read_cases(path),
        Err(rustify_oracle::CaseError::DuplicateId(_))
    ));
}

#[test]
#[ignore = "requires the isolated REA capture workflow and authored authority binary"]
fn rea_observed_affine_reconstruction() {
    use rustify_oracle::execution::{Invocation, RunOptions, run_cases};
    use rustify_oracle::sha256::sha256_hex;
    use std::collections::BTreeMap;
    use std::fs;
    use std::path::PathBuf;
    use std::process::Command;

    let contract_path = PathBuf::from(std::env::var_os("ADF_REA_CONTRACT").unwrap());
    let authority = PathBuf::from(std::env::var_os("ADF_REA_AUTHORITY").unwrap());
    let contract = fs::read_to_string(&contract_path).unwrap();
    assert!(contract.len() < 512);
    let fields: Vec<_> = contract.trim_end().split('\t').collect();
    assert_eq!(fields.len(), 7);
    assert_eq!(fields[0], sha256_hex(&fs::read(&authority).unwrap()));
    let sample = |i: usize| {
        let input = fields[i].parse::<i32>().unwrap();
        let output = fields[i + 1].parse::<i64>().unwrap();
        let id = fields[i + 2];
        assert_eq!(id.len(), 67);
        assert!(id.starts_with("ev_"));
        assert!(id[3..].bytes().all(|b| b.is_ascii_hexdigit()));
        (input, output)
    };
    let (first_input, first_output) = sample(1);
    let (second_input, second_output) = sample(4);
    assert_eq!((first_input, second_input), (2, 5));
    assert_ne!(fields[3], fields[6]);
    let offset = first_output.checked_sub(i64::from(first_input)).unwrap();
    assert_eq!(
        offset,
        second_output.checked_sub(i64::from(second_input)).unwrap()
    );
    assert!(offset.abs() <= 1_000_000);
    let scratch = contract_path.parent().unwrap();
    let candidate_src = scratch.join("reconstruction.rs");
    let candidate = scratch.join("reconstruction");
    let code = format!(
        r#"fn main() {{
    match std::env::args().nth(1).and_then(|s| s.parse::<i32>().ok()) {{
        Some(n) => println!("result={{}}", i64::from(n) + ({offset}i64)),
        None => {{ eprintln!("invalid"); std::process::exit(2); }}
    }}
}}"#
    );
    fs::write(&candidate_src, code).unwrap();
    let compiled = Command::new("rustc")
        .args([
            "--edition=2024",
            "-D",
            "warnings",
            "-C",
            "target-feature=+crt-static",
        ])
        .arg(&candidate_src)
        .arg("-o")
        .arg(&candidate)
        .output()
        .unwrap();
    assert!(
        compiled.status.success(),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let inputs: Vec<_> = ["2", "5", "8", "-3", "bad"]
        .iter()
        .map(|value| Invocation {
            id: (*value).into(),
            args: vec![(*value).into()],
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
    let expected = observe(&authority);
    assert_eq!(
        expected[0].observation.stdout,
        format!("result={first_output}\n")
    );
    assert_eq!(
        expected[1].observation.stdout,
        format!("result={second_output}\n")
    );
    let actual = observe(&candidate);
    let report = diff(&expected, &actual);
    assert_eq!(report.matched, 5);
    assert!(assess(&report, 0, 0).ready);
    assert!(!assess(&report, 1, 0).ready);
    assert!(!assess(&report, 0, 1).ready);
    assert!(!assess(&diff(&expected, &actual[..4]), 0, 0).ready);
    let mut changed = actual;
    changed[2].observation.stdout.push('!');
    assert!(!assess(&diff(&expected, &changed), 0, 0).ready);
    println!(
        "REA_CAPTURE_TO_RUSTIFY_PASS cases=5 holdouts=3 offset={offset} authority_sha256={} candidate_sha256={} evidence={},{}",
        fields[0],
        sha256_hex(&fs::read(candidate).unwrap()),
        fields[3],
        fields[6]
    );
}

#[test]
#[ignore = "requires the actual isolated REA native evidence workflow"]
fn rea_native_static_reconstruction() {
    use rustify_oracle::execution::{Invocation, RunOptions, run_cases};
    use rustify_oracle::sha256::sha256_hex;
    use std::collections::BTreeMap;
    use std::fs;
    use std::path::PathBuf;

    let contract = PathBuf::from(std::env::var_os("ADF_REA_NATIVE_CONTRACT").unwrap());
    let authority = PathBuf::from(std::env::var_os("ADF_REA_NATIVE_AUTHORITY").unwrap());
    let candidate = PathBuf::from(std::env::var_os("ADF_REA_NATIVE_CANDIDATE").unwrap());
    let record = fs::read_to_string(&contract).unwrap();
    assert!(record.len() < 512);
    let fields: Vec<_> = record.trim_end().split('\t').collect();
    assert_eq!(fields.len(), 4);
    assert_eq!(fields[0], sha256_hex(&fs::read(&authority).unwrap()));
    for id in &fields[1..3] {
        assert!(id.starts_with("ev_") && id.len() == 67);
        assert!(id[3..].bytes().all(|b| b.is_ascii_hexdigit()));
    }
    assert_ne!(fields[1], fields[2]);
    assert_eq!(
        fields[3],
        sha256_hex(&fs::read(contract.with_extension("rs")).unwrap())
    );
    let candidate_hash = sha256_hex(&fs::read(&candidate).unwrap());
    assert_ne!(fields[0], candidate_hash);

    let inputs: Vec<_> = (0..=255)
        .map(|value| Invocation {
            id: value.to_string(),
            args: vec![value.to_string()],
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
    let expected = observe(&authority);
    let actual = observe(&candidate);
    for i in [0, 1, 17, 54, 55, 127, 255] {
        assert_eq!(expected[i], actual[i]);
        assert_eq!(actual[i].observation.exit_code, 0);
    }
    let report = diff(&expected, &actual);
    assert_eq!(report.matched, 256);
    assert!(assess(&report, 0, 0).ready);
    assert!(!assess(&report, 1, 0).ready);
    assert!(!assess(&report, 0, 1).ready);
    assert!(!assess(&diff(&expected, &actual[..255]), 0, 0).ready);
    let mut changed = actual;
    changed[17].observation.stdout.push('!');
    assert!(!assess(&diff(&expected, &changed), 0, 0).ready);
    println!(
        "REA_NATIVE_RECONSTRUCTION_PASS frozen=7 exhaustive=256 authority={} candidate={} evidence={},{}",
        fields[0], candidate_hash, fields[1], fields[2]
    );
}
