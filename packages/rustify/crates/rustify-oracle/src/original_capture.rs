
use crate::numeric::{CaptureMethod, NumericSnapshot, SnapshotRole, validate_snapshot};
use crate::sha256::sha256_hex;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

pub const ORIGINAL_CAPTURE_MANIFEST_SCHEMA: &str = "rustify/original-numeric-capture@1";
pub const ORIGINAL_CAPTURE_CORPUS_SCHEMA: &str = "rustify/numeric-case-corpus@1";
pub const ORIGINAL_CAPTURE_CHECK_SCHEMA: &str = "rustify/original-numeric-capture-check@1";

const MAX_META_BYTES: u64 = 256 * 1024;
const MAX_EVIDENCE_BYTES: u64 = 4 * 1024 * 1024;
const MAX_SOURCES: usize = 256;
const MAX_CASES: usize = 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceDigest {
    pub path: String,
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModuleEdge {
    pub importer: String,
    pub imported: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CapturedRuntime {
    pub language: String,
    pub engine: String,
    pub version: String,
    pub platform: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SandboxClaim {
    pub filesystem_restricted: bool,
    pub network_disabled: bool,
    pub process_restricted: bool,
    pub run_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OriginalCaptureManifest {
    pub schema: String,
    pub source_ref: String,
    pub corpus_id: String,
    pub sources: Vec<SourceDigest>,
    pub corpus_sha256: String,
    pub original_snapshot_sha256: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stripped_typescript_sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stripped_typescript_modules: Vec<SourceDigest>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub module_edges: Vec<ModuleEdge>,
    pub runtime: CapturedRuntime,
    pub sandbox_claim: SandboxClaim,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CaseBinding {
    pub id: String,
    pub symbol: String,
    pub input_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OriginalCaseCorpus {
    pub schema: String,
    pub source_ref: String,
    pub corpus_id: String,
    pub cases: Vec<CaseBinding>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OriginalCaptureCheckReport {
    pub schema: String,
    pub source_ref: String,
    pub corpus_id: String,
    pub source_files_verified: usize,
    pub ordered_cases_verified: usize,
    pub source_sha256_verified: bool,
    pub corpus_sha256_verified: bool,
    pub snapshot_sha256_verified: bool,
    pub stripped_typescript_digest_declared: bool,
    pub stripped_modules_declared: usize,
    pub static_module_edges_declared: usize,
    pub declared_graph_consistency_checked: bool,
    pub module_dependency_closure_attested: bool,
    pub declared_runtime: CapturedRuntime,
    pub sandbox_controls_claimed: bool,
    pub sandbox_execution_attested: bool,
    pub original_execution_verified: bool,
    pub release_ready: bool,
}

fn label(value: &str, limit: usize) -> bool {
    !value.trim().is_empty() && value.len() <= limit && !value.chars().any(char::is_control)
}

fn digest_valid(hash: &str) -> bool {
    hash.len() == 64
        && hash
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn source_relative_path(path: &str) -> Result<PathBuf, String> {
    if !label(path, 512)
        || path.starts_with('/')
        || path.contains('\\')
        || path.contains(':')
        || path
            .split('/')
            .any(|part| part.is_empty() || part == "." || part == "..")
    {
        return Err(format!("unsafe relative source path: {path:?}"));
    }
    let candidate = PathBuf::from(path);
    if !candidate
        .components()
        .all(|component| matches!(component, std::path::Component::Normal(_)))
    {
        return Err(format!("source path must remain relative: {path:?}"));
    }
    Ok(candidate)
}

pub(crate) fn read_regular_file(path: &Path, max_bytes: u64) -> Result<Vec<u8>, String> {
    let meta = fs::symlink_metadata(path)
        .map_err(|error| format!("evidence {}: {error}", path.display()))?;
    if !meta.file_type().is_file() || meta.len() > max_bytes {
        return Err(format!(
            "evidence {} must be a regular file <= {max_bytes} bytes",
            path.display()
        ));
    }
    let mut bytes = Vec::new();
    File::open(path)
        .map_err(|error| format!("opening evidence {}: {error}", path.display()))?
        .take(max_bytes + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("reading evidence {}: {error}", path.display()))?;
    if bytes.len() as u64 > max_bytes {
        return Err("evidence file exceeded byte limit while reading".into());
    }
    Ok(bytes)
}

pub(crate) fn read_source(root: &Path, relative: &str) -> Result<Vec<u8>, String> {
    let relative = source_relative_path(relative)?;
    let mut candidate = root.to_path_buf();
    for component in relative.components() {
        candidate.push(component.as_os_str());
        let metadata = fs::symlink_metadata(&candidate)
            .map_err(|error| format!("source {}: {error}", candidate.display()))?;
        if metadata.file_type().is_symlink() {
            return Err(format!(
                "source path has symlink component: {}",
                candidate.display()
            ));
        }
    }
    let actual = fs::canonicalize(&candidate)
        .map_err(|error| format!("source {}: {error}", candidate.display()))?;
    if !actual.starts_with(root) {
        return Err("source escaped its selected root".into());
    }
    read_regular_file(&candidate, MAX_EVIDENCE_BYTES)
}

fn digest_match(bytes: &[u8], expected: &str, what: &str) -> Result<(), String> {
    if !digest_valid(expected) {
        return Err(format!(
            "{what} SHA-256 must be 64 lowercase hexadecimal digits"
        ));
    }
    let actual = sha256_hex(bytes);
    if actual != expected {
        return Err(format!("{what} SHA-256 mismatch"));
    }
    Ok(())
}

fn parse_manifest(bytes: &[u8]) -> Result<OriginalCaptureManifest, String> {
    let manifest: OriginalCaptureManifest = serde_json::from_slice(bytes)
        .map_err(|error| format!("invalid original capture manifest: {error}"))?;
    if manifest.schema != ORIGINAL_CAPTURE_MANIFEST_SCHEMA
        || !label(&manifest.source_ref, 256)
        || !label(&manifest.corpus_id, 128)
        || manifest.sources.is_empty()
        || manifest.sources.len() > MAX_SOURCES
        || !matches!(manifest.runtime.language.as_str(), "js" | "ts")
        || !label(&manifest.runtime.engine, 128)
        || !label(&manifest.runtime.version, 128)
        || !label(&manifest.runtime.platform, 128)
        || !label(&manifest.sandbox_claim.run_id, 128)
    {
        return Err("invalid original capture schema, runtime, or required fields".into());
    }
    let mut seen = BTreeSet::new();
    for source in &manifest.sources {
        source_relative_path(&source.path)?;
        if !digest_valid(&source.sha256) || !seen.insert(source.path.as_str()) {
            return Err("invalid or duplicated original capture source digest".into());
        }
    }
    if !seen.contains(manifest.source_ref.as_str()) {
        return Err("capture source_ref is not covered by the source hash inventory".into());
    }
    if !digest_valid(&manifest.corpus_sha256)
        || !digest_valid(&manifest.original_snapshot_sha256)
        || manifest
            .stripped_typescript_sha256
            .as_ref()
            .is_some_and(|digest| !digest_valid(digest))
    {
        return Err("capture artifact digest is malformed".into());
    }
    if manifest.runtime.engine == "node-strip-types"
        && (manifest.runtime.language != "ts"
            || !manifest.source_ref.ends_with(".ts")
            || manifest.source_ref.ends_with(".d.ts")
            || manifest.sources.len() != 1
            || manifest.stripped_typescript_sha256.is_none())
    {
        return Err(
            "node-strip-types capture requires one TS source and a stripped JS digest".into(),
        );
    }
    if manifest.runtime.engine == "node-strip-types-vm" {
        if manifest.runtime.language != "ts"
            || manifest.sources.len() < 2
            || !manifest.source_ref.ends_with(".ts")
            || manifest.source_ref.ends_with(".d.ts")
            || manifest.stripped_typescript_sha256.is_some()
            || manifest.stripped_typescript_modules.len() != manifest.sources.len()
            || manifest.module_edges.is_empty()
        {
            return Err(
                "vm TS capture requires a closed multi-file graph and module digests".into(),
            );
        }
        for (raw, transformed) in manifest
            .sources
            .iter()
            .zip(&manifest.stripped_typescript_modules)
        {
            source_relative_path(&transformed.path)?;
            if !raw.path.ends_with(".ts")
                || raw.path.ends_with(".d.ts")
                || raw.path != transformed.path
                || !digest_valid(&transformed.sha256)
            {
                return Err(
                    "vm TS stripped-module inventory differs from the original files".into(),
                );
            }
        }
        let inventory: BTreeSet<_> = manifest
            .sources
            .iter()
            .map(|item| item.path.as_str())
            .collect();
        let mut seen_edges = BTreeSet::new();
        for edge in &manifest.module_edges {
            source_relative_path(&edge.importer)?;
            source_relative_path(&edge.imported)?;
            if !inventory.contains(edge.importer.as_str())
                || !inventory.contains(edge.imported.as_str())
                || !seen_edges.insert((edge.importer.as_str(), edge.imported.as_str()))
            {
                return Err("vm TS graph has missing, extra or duplicate dependency edges".into());
            }
        }
        let mut reached = BTreeSet::new();
        reached.insert(manifest.source_ref.as_str());
        loop {
            let mut changed = false;
            for edge in &manifest.module_edges {
                if reached.contains(edge.importer.as_str()) {
                    changed |= reached.insert(edge.imported.as_str());
                }
            }
            if !changed {
                break;
            }
        }
        if reached != inventory {
            return Err("vm TS graph declares unreachable or unlinked modules".into());
        }
    } else if !manifest.stripped_typescript_modules.is_empty() || !manifest.module_edges.is_empty()
    {
        return Err("linked TS graph metadata requires node-strip-types-vm runtime".into());
    }
    Ok(manifest)
}

fn parse_corpus(bytes: &[u8]) -> Result<OriginalCaseCorpus, String> {
    let corpus: OriginalCaseCorpus = serde_json::from_slice(bytes)
        .map_err(|error| format!("invalid numeric case corpus: {error}"))?;
    if corpus.schema != ORIGINAL_CAPTURE_CORPUS_SCHEMA
        || !label(&corpus.source_ref, 256)
        || !label(&corpus.corpus_id, 128)
        || corpus.cases.is_empty()
        || corpus.cases.len() > MAX_CASES
    {
        return Err("invalid original case corpus schema or case count".into());
    }
    let mut seen = BTreeSet::new();
    for case in &corpus.cases {
        if !label(&case.id, 128)
            || !label(&case.symbol, 256)
            || !label(&case.input_id, 128)
            || !seen.insert(case.id.as_str())
        {
            return Err("invalid or duplicated numeric corpus case binding".into());
        }
    }
    Ok(corpus)
}

pub fn read_original_numeric_corpus(path: impl AsRef<Path>) -> Result<OriginalCaseCorpus, String> {
    read_original_numeric_corpus_and_bytes(path).map(|(corpus, _)| corpus)
}

pub fn read_original_numeric_corpus_and_bytes(
    path: impl AsRef<Path>,
) -> Result<(OriginalCaseCorpus, Vec<u8>), String> {
    let bytes = read_regular_file(path.as_ref(), MAX_EVIDENCE_BYTES)?;
    let corpus = parse_corpus(&bytes)?;
    Ok((corpus, bytes))
}

pub fn read_original_capture_manifest(
    path: impl AsRef<Path>,
) -> Result<OriginalCaptureManifest, String> {
    let bytes = read_regular_file(path.as_ref(), MAX_META_BYTES)?;
    parse_manifest(&bytes)
}

fn check_case_alignment(
    corpus: &OriginalCaseCorpus,
    snapshot: &NumericSnapshot,
) -> Result<(), String> {
    if corpus.cases.len() != snapshot.cases.len() {
        return Err("original snapshot and input corpus case counts differ".into());
    }
    for (input, captured) in corpus.cases.iter().zip(&snapshot.cases) {
        if input.id != captured.id
            || input.symbol != captured.symbol
            || input.input_id != captured.input_id
        {
            return Err(format!(
                "original snapshot input/order mismatch at {}",
                input.id
            ));
        }
    }
    Ok(())
}

pub fn verify_external_numeric_capture(
    manifest_path: impl AsRef<Path>,
    source_root: impl AsRef<Path>,
    corpus_path: impl AsRef<Path>,
    original_snapshot_path: impl AsRef<Path>,
) -> Result<OriginalCaptureCheckReport, String> {
    let manifest = parse_manifest(&read_regular_file(manifest_path.as_ref(), MAX_META_BYTES)?)?;
    let root = fs::canonicalize(source_root).map_err(|error| format!("source root: {error}"))?;
    if !root.is_dir() {
        return Err("source root must be an existing directory".into());
    }

    let mut total_source_bytes = 0_usize;
    for source in &manifest.sources {
        let bytes = read_source(&root, &source.path)?;
        total_source_bytes = total_source_bytes.saturating_add(bytes.len());
        if total_source_bytes > 16 * 1024 * 1024 {
            return Err("original source inventory exceeds 16 MiB aggregate limit".into());
        }
        digest_match(&bytes, &source.sha256, &format!("source {:?}", source.path))?;
    }

    let corpus_bytes = read_regular_file(corpus_path.as_ref(), MAX_EVIDENCE_BYTES)?;
    digest_match(&corpus_bytes, &manifest.corpus_sha256, "case corpus")?;
    let corpus = parse_corpus(&corpus_bytes)?;

    let snapshot_bytes = read_regular_file(original_snapshot_path.as_ref(), MAX_EVIDENCE_BYTES)?;
    digest_match(
        &snapshot_bytes,
        &manifest.original_snapshot_sha256,
        "original snapshot",
    )?;
    let snapshot: NumericSnapshot = serde_json::from_slice(&snapshot_bytes)
        .map_err(|error| format!("invalid numeric original snapshot: {error}"))?;
    validate_snapshot(&snapshot)?;
    if snapshot.role != SnapshotRole::Original
        || snapshot.capture_method != CaptureMethod::ExternalUnverified
        || snapshot.source_ref != manifest.source_ref
        || snapshot.corpus_id != manifest.corpus_id
        || corpus.source_ref != manifest.source_ref
        || corpus.corpus_id != manifest.corpus_id
    {
        return Err("original snapshot/corpus roles or source/corpus identities disagree".into());
    }
    check_case_alignment(&corpus, &snapshot)?;

    let sandbox_claim = &manifest.sandbox_claim;
    Ok(OriginalCaptureCheckReport {
        schema: ORIGINAL_CAPTURE_CHECK_SCHEMA.into(),
        source_ref: manifest.source_ref,
        corpus_id: manifest.corpus_id,
        source_files_verified: manifest.sources.len(),
        ordered_cases_verified: snapshot.cases.len(),
        source_sha256_verified: true,
        corpus_sha256_verified: true,
        snapshot_sha256_verified: true,
        stripped_typescript_digest_declared: manifest.stripped_typescript_sha256.is_some(),
        stripped_modules_declared: manifest.stripped_typescript_modules.len(),
        static_module_edges_declared: manifest.module_edges.len(),
        declared_graph_consistency_checked: manifest.runtime.engine == "node-strip-types-vm",
        module_dependency_closure_attested: false,
        declared_runtime: manifest.runtime,
        sandbox_controls_claimed: sandbox_claim.filesystem_restricted
            && sandbox_claim.network_disabled
            && sandbox_claim.process_restricted,
        sandbox_execution_attested: false,
        original_execution_verified: false,
        release_ready: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_path_traversal_absolute_windows_and_symlinks_without_executing_code() {
        for bad in [
            "",
            ".",
            "..",
            "../secret.ts",
            "a/../bad.ts",
            "/etc/passwd",
            "C:\\temp\\evil.ts",
            "a//b.ts",
        ] {
            assert!(source_relative_path(bad).is_err(), "accepted {bad:?}");
        }
        assert!(source_relative_path("src/index.ts").is_ok());
    }

    #[test]
    fn manifest_rejects_missing_sources_and_wrong_hashes() {
        let mut manifest = OriginalCaptureManifest {
            schema: ORIGINAL_CAPTURE_MANIFEST_SCHEMA.into(),
            source_ref: "src/index.ts".into(),
            corpus_id: "corpus-1".into(),
            sources: vec![SourceDigest {
                path: "src/index.ts".into(),
                sha256: sha256_hex(b"example"),
            }],
            corpus_sha256: sha256_hex(b"corpus"),
            original_snapshot_sha256: sha256_hex(b"snapshot"),
            stripped_typescript_sha256: None,
            stripped_typescript_modules: Vec::new(),
            module_edges: Vec::new(),
            runtime: CapturedRuntime {
                language: "ts".into(),
                engine: "node".into(),
                version: "v20-example".into(),
                platform: "linux".into(),
            },
            sandbox_claim: SandboxClaim {
                filesystem_restricted: false,
                network_disabled: false,
                process_restricted: false,
                run_id: "not-executed".into(),
            },
        };
        let encoded = serde_json::to_vec(&manifest).unwrap();
        assert!(parse_manifest(&encoded).is_ok());
        manifest.source_ref = "src/untracked.ts".into();
        assert!(parse_manifest(&serde_json::to_vec(&manifest).unwrap()).is_err());
        manifest.source_ref = "src/index.ts".into();
        manifest.sources[0].sha256 = "0".repeat(64);
        assert!(digest_match(b"example", &manifest.sources[0].sha256, "source").is_err());

        manifest.sources[0].sha256 = sha256_hex(b"example");
        manifest.runtime.engine = "node-strip-types".into();
        assert!(parse_manifest(&serde_json::to_vec(&manifest).unwrap()).is_err());
        manifest.stripped_typescript_sha256 = Some(sha256_hex(b"stripped JS"));
        assert!(parse_manifest(&serde_json::to_vec(&manifest).unwrap()).is_ok());
        manifest.runtime.language = "js".into();
        assert!(parse_manifest(&serde_json::to_vec(&manifest).unwrap()).is_err());
        manifest.runtime.language = "ts".into();
        manifest.stripped_typescript_sha256 = Some("INVALID".into());
        assert!(parse_manifest(&serde_json::to_vec(&manifest).unwrap()).is_err());
    }

    #[test]
    fn multi_ts_manifest_requires_exact_reachable_transitive_graph() {
        let digest = sha256_hex(b"not executed");
        let sources = ["main.ts", "state.ts", "constants.ts"]
            .into_iter()
            .map(|name| SourceDigest {
                path: name.into(),
                sha256: digest.clone(),
            })
            .collect::<Vec<_>>();
        let mut manifest = OriginalCaptureManifest {
            schema: ORIGINAL_CAPTURE_MANIFEST_SCHEMA.into(),
            source_ref: "main.ts".into(),
            corpus_id: "r3.19-regression".into(),
            sources: sources.clone(),
            corpus_sha256: digest.clone(),
            original_snapshot_sha256: digest,
            stripped_typescript_sha256: None,
            stripped_typescript_modules: sources,
            module_edges: vec![
                ModuleEdge {
                    importer: "main.ts".into(),
                    imported: "state.ts".into(),
                },
                ModuleEdge {
                    importer: "state.ts".into(),
                    imported: "constants.ts".into(),
                },
            ],
            runtime: CapturedRuntime {
                language: "ts".into(),
                engine: "node-strip-types-vm".into(),
                version: "not-attested".into(),
                platform: "not-attested".into(),
            },
            sandbox_claim: SandboxClaim {
                filesystem_restricted: false,
                network_disabled: false,
                process_restricted: false,
                run_id: "not-executed".into(),
            },
        };
        let valid = serde_json::to_vec(&manifest).expect("JSON");
        assert!(parse_manifest(&valid).is_ok());
        manifest.module_edges.pop();
        assert!(parse_manifest(&serde_json::to_vec(&manifest).unwrap()).is_err());
        manifest.module_edges.push(ModuleEdge {
            importer: "state.ts".into(),
            imported: "constants.ts".into(),
        });
        manifest.module_edges.push(manifest.module_edges[0].clone());
        assert!(parse_manifest(&serde_json::to_vec(&manifest).unwrap()).is_err());
        manifest.module_edges.pop();
        manifest.module_edges[1].imported = "missing.ts".into();
        assert!(parse_manifest(&serde_json::to_vec(&manifest).unwrap()).is_err());
        manifest.module_edges[1].imported = "constants.ts".into();
        manifest.stripped_typescript_modules[0].path = "state.ts".into();
        assert!(parse_manifest(&serde_json::to_vec(&manifest).unwrap()).is_err());
        manifest.stripped_typescript_modules[0].path = "main.ts".into();
        manifest.stripped_typescript_modules[1].sha256 = "00".into();
        assert!(parse_manifest(&serde_json::to_vec(&manifest).unwrap()).is_err());
        manifest.stripped_typescript_modules[1].sha256 = sha256_hex(b"not executed");
        manifest.runtime.language = "js".into();
        assert!(parse_manifest(&serde_json::to_vec(&manifest).unwrap()).is_err());
        manifest.runtime.language = "ts".into();
        manifest.runtime.engine = "node-strip-types".into();
        assert!(parse_manifest(&serde_json::to_vec(&manifest).unwrap()).is_err());
    }

    #[test]
    fn offline_manifest_checks_byte_integrity_and_refuses_stale_source() {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let unique = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "rustify-original-capture-check-{}-{unique}",
            std::process::id()
        ));
        fs::create_dir_all(dir.join("src")).unwrap();
        let source_path = dir.join("src/index.ts");
        let source = b"export const x: number = -0;\n";
        fs::write(&source_path, source).unwrap();
        let corpus = OriginalCaseCorpus {
            schema: ORIGINAL_CAPTURE_CORPUS_SCHEMA.into(),
            source_ref: "src/index.ts".into(),
            corpus_id: "fixture-case-corpus".into(),
            cases: vec![CaseBinding {
                id: "negative".into(),
                symbol: "read".into(),
                input_id: "no-args".into(),
            }],
        };
        let original = NumericSnapshot {
            schema: crate::numeric::NUMERIC_SNAPSHOT_SCHEMA.into(),
            role: SnapshotRole::Original,
            capture_method: CaptureMethod::ExternalUnverified,
            source_ref: "src/index.ts".into(),
            corpus_id: "fixture-case-corpus".into(),
            cases: vec![crate::numeric::NumericCase {
                id: "negative".into(),
                symbol: "read".into(),
                input_id: "no-args".into(),
                outcome: crate::numeric::NumericOutcome::Number {
                    bits: "0x8000000000000000".into(),
                },
            }],
        };
        let corpus_bytes = serde_json::to_vec(&corpus).unwrap();
        let original_bytes = serde_json::to_vec(&original).unwrap();
        let manifest = OriginalCaptureManifest {
            schema: ORIGINAL_CAPTURE_MANIFEST_SCHEMA.into(),
            source_ref: corpus.source_ref.clone(),
            corpus_id: corpus.corpus_id.clone(),
            sources: vec![SourceDigest {
                path: "src/index.ts".into(),
                sha256: sha256_hex(source),
            }],
            corpus_sha256: sha256_hex(&corpus_bytes),
            original_snapshot_sha256: sha256_hex(&original_bytes),
            stripped_typescript_sha256: None,
            stripped_typescript_modules: Vec::new(),
            module_edges: Vec::new(),
            runtime: CapturedRuntime {
                language: "ts".into(),
                engine: "example-not-executed".into(),
                version: "unverified".into(),
                platform: "unverified".into(),
            },
            sandbox_claim: SandboxClaim {
                filesystem_restricted: false,
                network_disabled: false,
                process_restricted: false,
                run_id: "unverified".into(),
            },
        };
        fs::write(
            dir.join("manifest.json"),
            serde_json::to_vec(&manifest).unwrap(),
        )
        .unwrap();
        fs::write(dir.join("corpus.json"), &corpus_bytes).unwrap();
        fs::write(dir.join("original.json"), &original_bytes).unwrap();
        let check = || {
            verify_external_numeric_capture(
                dir.join("manifest.json"),
                &dir,
                dir.join("corpus.json"),
                dir.join("original.json"),
            )
        };
        let report = check().unwrap();
        assert_eq!(report.ordered_cases_verified, 1);
        assert!(report.source_sha256_verified);
        assert!(!report.sandbox_execution_attested);
        assert!(!report.original_execution_verified);
        assert!(!report.release_ready);

        fs::write(&source_path, b"export const x: number = +0;\n").unwrap();
        assert!(check().is_err());
        fs::write(&source_path, source).unwrap();
        fs::write(dir.join("corpus.json"), b"{}").unwrap();
        assert!(check().is_err());
        fs::write(dir.join("corpus.json"), &corpus_bytes).unwrap();
        let mut forged = original.clone();
        forged.cases[0].input_id = "changed-input".into();
        let forged_bytes = serde_json::to_vec(&forged).unwrap();
        fs::write(dir.join("original.json"), forged_bytes).unwrap();
        assert!(check().is_err());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn case_order_is_part_of_numeric_snapshot_evidence() {
        let corpus = OriginalCaseCorpus {
            schema: ORIGINAL_CAPTURE_CORPUS_SCHEMA.into(),
            source_ref: "example.ts".into(),
            corpus_id: "case-ids".into(),
            cases: vec![CaseBinding {
                id: "first".into(),
                symbol: "read".into(),
                input_id: "zero-args".into(),
            }],
        };
        let snapshot = NumericSnapshot {
            schema: crate::numeric::NUMERIC_SNAPSHOT_SCHEMA.into(),
            role: SnapshotRole::Original,
            capture_method: CaptureMethod::ExternalUnverified,
            source_ref: "example.ts".into(),
            corpus_id: "case-ids".into(),
            cases: vec![crate::numeric::NumericCase {
                id: "second".into(),
                symbol: "read".into(),
                input_id: "zero-args".into(),
                outcome: crate::numeric::NumericOutcome::Number {
                    bits: "0x0000000000000000".into(),
                },
            }],
        };
        assert!(check_case_alignment(&corpus, &snapshot).is_err());
    }
}
