use crate::enum_inventory::{MAX_SOURCE_BYTES, scan_csharp_source_paths};
use crate::{
    CsharpSourceUnit, PlainKind, analyze_value_source, emit_reference_class_preview,
    lower_auto_property_class_preview, lower_bool_getter_class, lower_constant_class,
    lower_csharp_enum, lower_fix_record_mock_preview, lower_packed_primitive_struct,
    lower_plain_data, lower_primary_constructor_struct, lower_primary_value_source,
    lower_record_chain_preview, lower_reference_class_vm, lower_unity_pose_follow,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use tree_sitter::{Node, Parser};

pub const MIGRATION_FEEDBACK_SCHEMA: &str = "rustify/csharp-real-feedback@1";
pub const MIGRATION_DIFF_SCHEMA: &str = "rustify/csharp-real-feedback-diff@1";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MigrationFeedbackEntry {
    pub relative_path: String,
    pub source_fingerprint: Option<String>,
    pub source_bytes: u64,
    pub source_kind: String,
    pub disposition: String,
    pub blocker_category: Option<String>,
    pub blocker_detail: Option<String>,
    pub dependency_signals: Vec<String>,
    pub next_action: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MigrationFeedback {
    pub schema: String,
    pub root: String,
    pub files_scanned: usize,
    pub native_enum_candidates: usize,
    pub native_value_candidates: usize,
    pub native_class_candidates: usize,
    pub experimental_class_previews: usize,
    pub blocked: usize,
    pub kind_counts: BTreeMap<String, usize>,
    pub blocker_counts: BTreeMap<String, usize>,
    pub original_clr_executed: bool,
    pub native_generated_compiled: bool,
    pub verified_against_original_clr: bool,
    pub entries: Vec<MigrationFeedbackEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MigrationFeedbackDiff {
    pub schema: String,
    pub previous_files: usize,
    pub current_files: usize,
    pub improved: Vec<String>,
    pub regressed: Vec<String>,
    pub changed_source: Vec<String>,
    pub new_files: Vec<String>,
    pub removed_files: Vec<String>,
    pub unchanged: usize,
    pub gate_passed: bool,
    pub original_clr_parity_verified: bool,
}

fn fingerprint(bytes: &[u8]) -> String {
    let mut hash = 0xcbf29ce484222325_u64;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}

fn collect_types(node: Node<'_>, types: &mut Vec<String>) {
    for index in 0..node.named_child_count() {
        if let Some(child) = node.named_child(index as u32) {
            match child.kind() {
                "enum_declaration"
                | "struct_declaration"
                | "class_declaration"
                | "interface_declaration"
                | "record_declaration"
                | "delegate_declaration" => types.push(child.kind().into()),
                _ => collect_types(child, types),
            }
        }
    }
}

fn signals(source: &str) -> Vec<String> {
    let mut out = BTreeSet::new();
    if source.contains("using UnityEngine;")
        || source.contains("UnityEngine.")
        || source.contains("MonoBehaviour")
    {
        out.insert("unity_engine_reference");
    }
    if source.contains("using ProtoBuf;") || source.contains("[ProtoContract") {
        out.insert("protobuf_reference");
    }
    if source.contains("using System.Runtime.InteropServices;") || source.contains("[MarshalAs") {
        out.insert("interop_reference");
    }
    if source.contains("override ") {
        out.insert("override_member");
    }
    if source.contains("class ") && source.contains(" : ") {
        out.insert("possible_base_class");
    }
    out.into_iter().map(str::to_owned).collect()
}

#[allow(clippy::too_many_arguments)]
fn entry(
    path: &str,
    source_bytes: u64,
    source_fingerprint: Option<String>,
    source_kind: &str,
    disposition: &str,
    blocker_category: Option<&str>,
    blocker_detail: Option<String>,
    dependency_signals: Vec<String>,
    next_action: &str,
) -> MigrationFeedbackEntry {
    MigrationFeedbackEntry {
        relative_path: path.into(),
        source_fingerprint,
        source_bytes,
        source_kind: source_kind.into(),
        disposition: disposition.into(),
        blocker_category: blocker_category.map(str::to_owned),
        blocker_detail,
        dependency_signals,
        next_action: next_action.into(),
    }
}

fn classify(path: &str, source: &str) -> MigrationFeedbackEntry {
    let size = source.len() as u64;
    let fp = Some(fingerprint(source.as_bytes()));
    let dependency_signals = signals(source);
    let failed = |kind: &str, category: &str, reason: String, action: &str| {
        entry(
            path,
            size,
            fp.clone(),
            kind,
            "blocked",
            Some(category),
            Some(reason),
            dependency_signals.clone(),
            action,
        )
    };
    let mut parser = Parser::new();
    if parser
        .set_language(&tree_sitter_c_sharp::LANGUAGE.into())
        .is_err()
    {
        return failed(
            "unknown",
            "parser_unavailable",
            "C# grammar could not be initialized".into(),
            "repair_csharp_parser",
        );
    }
    let Some(tree) = parser.parse(source, None) else {
        return failed(
            "unknown",
            "parse_error",
            "C# parser returned no tree".into(),
            "review_source_parse",
        );
    };
    let root = tree.root_node();
    if root.has_error() {
        if let Ok(report) = lower_primary_constructor_struct(path, source) {
            return entry(
                path,
                size,
                fp,
                "struct",
                "native_value_candidate",
                None,
                Some("whole-unit parsed primary-constructor numeric struct".into()),
                dependency_signals,
                &format!("compile_native_primary_constructor_{}", report.name),
            );
        }
        return failed(
            "unknown",
            "parse_error",
            "C# syntax contains missing/error nodes".into(),
            "review_source_parse",
        );
    }
    let mut types = Vec::new();
    collect_types(root, &mut types);
    if types.len() != 1 {
        if let Ok(report) = lower_primary_constructor_struct(path, source) {
            return entry(
                path,
                size,
                fp,
                "struct",
                "native_value_candidate",
                None,
                Some("whole-unit parsed primary-constructor numeric struct".into()),
                dependency_signals,
                &format!("compile_native_primary_constructor_{}", report.name),
            );
        }
        return failed(
            "mixed_or_empty",
            "whole_unit_linking",
            format!(
                "expected one top-level type, found {} declaration(s)",
                types.len()
            ),
            "implement_multi_declaration_and_dependency_linking",
        );
    }
    match types[0].as_str() {
        "enum_declaration" => match lower_csharp_enum(path, source) {
            Ok(result) => entry(
                path,
                size,
                fp,
                "enum",
                "native_enum_candidate",
                None,
                None,
                dependency_signals,
                &format!("compile_generated_enum_{}", result.name),
            ),
            Err(reason) => failed(
                "enum",
                "enum_constant_or_declaration",
                reason,
                "extend_safe_enum_ast_lowering",
            ),
        },
        "struct_declaration" => {
            if let Ok(report) = lower_primary_constructor_struct(path, source) {
                return entry(
                    path,
                    size,
                    fp,
                    "struct",
                    "native_value_candidate",
                    None,
                    Some("source-validated primary-constructor numeric struct".into()),
                    dependency_signals,
                    &format!("compile_native_primary_constructor_{}", report.name),
                );
            }
            if let Ok(report) = lower_primary_value_source(path, source) {
                return entry(
                    path,
                    size,
                    fp,
                    "struct",
                    "native_value_candidate",
                    None,
                    None,
                    dependency_signals,
                    &format!("compile_native_primary_value_{}", report.name),
                );
            }
            if let Ok(report) = lower_packed_primitive_struct(path, source) {
                return entry(
                    path,
                    size,
                    fp,
                    "struct",
                    "native_value_candidate",
                    None,
                    None,
                    dependency_signals,
                    &format!("compile_native_packed_value_{}", report.name),
                );
            }
            if let Ok(report) = lower_plain_data(path, source)
                && report.kind == PlainKind::Value
            {
                return entry(
                    path,
                    size,
                    fp,
                    "struct",
                    "native_value_candidate",
                    None,
                    None,
                    dependency_signals,
                    &format!("compile_native_plain_struct_{}", report.name),
                );
            }
            let report = analyze_value_source(path, source);
            if report.complete() && report.emit_rust().is_ok() {
                return entry(
                    path,
                    size,
                    fp,
                    "struct",
                    "native_value_candidate",
                    None,
                    None,
                    dependency_signals,
                    "compile_generated_value_struct",
                );
            }
            let reason = report
                .blockers
                .first()
                .map(|b| b.reason.clone())
                .unwrap_or_else(|| "C# struct native emitter rejected value semantics".into());
            failed(
                "struct",
                "value_struct_semantics",
                reason,
                "extend_value_struct_ast_and_witness",
            )
        }
        "class_declaration" => {
            if source.len() > 64 * 1024 {
                return failed(
                    "class",
                    "large_reference_class",
                    "class exceeds bounded 64 KiB reference semantic-analysis budget".into(),
                    "split_large_class_into_source_linked_bounded_pilots",
                );
            }
            if source.contains("MonoBehaviour")
                && source.contains("this.transform.position")
                && source.contains("this.transform.rotation")
                && let Ok(ir) = lower_unity_pose_follow(path, source)
            {
                return entry(
                    path,
                    size,
                    fp,
                    "class",
                    "experimental_class_preview",
                    Some("unity_behavior_clr_parity_unverified"),
                    Some("source-bound world-pose-follow BehaviorIR; native Bevy hierarchy and CLR semantics unverified".into()),
                    dependency_signals,
                    &format!("verify_bevy_world_pose_follow_{}", ir.class_name),
                );
            }
            if dependency_signals
                .iter()
                .any(|signal| signal == "unity_engine_reference")
            {
                return failed(
                    "class",
                    "unity_runtime_dependency",
                    "UnityEngine reference requires explicit native runtime replacement".into(),
                    "inventory_external_unity_api_and_replacement",
                );
            }
            if dependency_signals
                .iter()
                .any(|signal| signal == "protobuf_reference")
            {
                return failed(
                    "class",
                    "serialization_runtime_dependency",
                    "ProtoBuf reference requires explicit wire-format parity policy".into(),
                    "inventory_serializer_schema_and_compatibility",
                );
            }
            if let Ok(report) = lower_plain_data(path, source)
                && report.kind == PlainKind::Reference
            {
                return entry(path, size, fp, "class", "native_class_candidate", None,
                    Some("primitive field-only reference class; CLR GC and serialization parity unverified".into()),
                    dependency_signals, &format!("compile_native_plain_class_{}", report.name));
            }
            if let Ok(report) = lower_constant_class(path, source) {
                return entry(
                    path,
                    size,
                    fp,
                    "class",
                    "native_class_candidate",
                    None,
                    Some(
                        "source-validated literal constant class compiles to real Rust constants"
                            .into(),
                    ),
                    dependency_signals,
                    &format!("compile_native_constant_class_{}", report.name),
                );
            }
            if let Ok(report) = lower_bool_getter_class(path, source) {
                return entry(
                    path,
                    size,
                    fp,
                    "class",
                    "native_class_candidate",
                    None,
                    Some("source-bound compiled Boolean getter methods; CLR GC and exception parity unverified".into()),
                    dependency_signals,
                    &format!("compile_native_bool_getter_class_{}", report.name),
                );
            }
            if let Ok(report) = lower_auto_property_class_preview(path, source) {
                return entry(
                    path,
                    size,
                    fp,
                    "class",
                    "experimental_class_preview",
                    Some("clr_reference_semantics_unverified"),
                    Some("UTF-16 local alias preview only; inheritance/GC/CLR unverified".into()),
                    dependency_signals,
                    &format!(
                        "run_source_bound_class_preview_{}_then_isolated_clr_oracle",
                        report.class_name
                    ),
                );
            }
            let units = [CsharpSourceUnit {
                path: path.into(),
                content: source.into(),
            }];
            let report = lower_reference_class_vm(path, &units, &[]);
            if report.executable_subset_lowered
                && report.blockers.is_empty()
                && emit_reference_class_preview(&report).is_ok()
            {
                return entry(
                    path,
                    size,
                    fp,
                    "class",
                    "experimental_class_preview",
                    Some("clr_reference_semantics_unverified"),
                    Some("bounded preview only; CLR identity/GC/behavior unverified".into()),
                    dependency_signals,
                    "run_isolated_clr_native_differential_before_promotion",
                );
            }
            let reason = report
                .blockers
                .first()
                .map(|b| b.reason.clone())
                .unwrap_or_else(|| "C# class outside sealed primitive reference subset".into());
            let (category, action) = if dependency_signals
                .iter()
                .any(|s| s == "unity_engine_reference")
            {
                (
                    "unity_runtime_dependency",
                    "inventory_external_unity_api_and_replacement",
                )
            } else if dependency_signals.iter().any(|s| s == "protobuf_reference") {
                (
                    "serialization_runtime_dependency",
                    "inventory_serializer_schema_and_compatibility",
                )
            } else {
                (
                    "class_reference_semantics",
                    "extend_source_bound_class_and_ownership_model",
                )
            };
            failed("class", category, reason, action)
        }
        other => failed(
            other,
            "unsupported_type_shape",
            format!("unsupported top-level C# syntax: {other}"),
            "implement_type_shape_without_silent_fallback",
        ),
    }
}

const C6_CACHE_SCHEMA: &str = "rustify/csharp-classification-cache@1";
const C6_MAX_CACHE_BYTES: u64 = 96 * 1024 * 1024;

#[derive(Clone, Serialize, Deserialize)]
struct CachedClassification {
    source: String,
    entry: MigrationFeedbackEntry,
}

type ClassificationRow = (MigrationFeedbackEntry, Option<CachedClassification>, bool);

#[derive(Serialize, Deserialize)]
struct SourceClassificationCache {
    schema: String,
    converter_key: String,
    entries: BTreeMap<String, CachedClassification>,
}

fn read_source_cache(path: &Path, converter_key: &str) -> Option<SourceClassificationCache> {
    let meta = fs::symlink_metadata(path).ok()?;
    if !meta.file_type().is_file() || meta.len() > C6_MAX_CACHE_BYTES {
        return None;
    }
    let cache: SourceClassificationCache = serde_json::from_slice(&fs::read(path).ok()?).ok()?;
    if cache.schema != C6_CACHE_SCHEMA || cache.converter_key != converter_key {
        return None;
    }
    Some(cache)
}

fn write_source_cache(
    path: &Path,
    converter_key: &str,
    entries: BTreeMap<String, CachedClassification>,
) -> Result<(), String> {
    if path.is_symlink() {
        return Err("cache destination is a symlink".into());
    }
    let parent = path.parent().ok_or("cache file has no parent")?;
    if !parent.is_dir() || parent.is_symlink() {
        return Err("cache parent is not a regular directory".into());
    }
    let cache = SourceClassificationCache {
        schema: C6_CACHE_SCHEMA.into(),
        converter_key: converter_key.into(),
        entries,
    };
    let bytes =
        serde_json::to_vec(&cache).map_err(|e| format!("cannot serialize source cache: {e}"))?;
    if bytes.len() as u64 > C6_MAX_CACHE_BYTES {
        return Err("source cache exceeds bounded size".into());
    }
    let temporary = path.with_extension(format!("c6-{}.tmp", std::process::id()));
    if temporary.exists() || temporary.is_symlink() {
        return Err("cache staging path already exists".into());
    }
    let written = (|| -> Result<(), String> {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)
            .map_err(|e| format!("cannot create cache staging file: {e}"))?;
        use std::io::Write;
        file.write_all(&bytes)
            .map_err(|e| format!("cannot write cache staging file: {e}"))?;
        file.sync_all()
            .map_err(|e| format!("cannot sync cache staging file: {e}"))?;
        fs::rename(&temporary, path)
            .map_err(|e| format!("cannot replace cache atomically: {e}"))?;
        Ok(())
    })();
    if written.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    written
}

fn classify_scanned_source(
    root: &Path,
    path: &Path,
    cached: Option<&BTreeMap<String, CachedClassification>>,
) -> Result<(MigrationFeedbackEntry, Option<CachedClassification>, bool), String> {
    let relative = path
        .strip_prefix(root)
        .map_err(|_| "source path escaped requested directory")?
        .to_str()
        .ok_or("non-UTF-8 source filename unsupported")?
        .replace('\\', "/");
    let metadata = fs::metadata(path).map_err(|e| format!("cannot inspect {relative}: {e}"))?;
    if metadata.len() > MAX_SOURCE_BYTES {
        let blocked = entry(
            &relative,
            metadata.len(),
            None,
            "unknown",
            "blocked",
            Some("source_size_limit"),
            Some("source exceeds 1 MiB parser limit".into()),
            Vec::new(),
            "split_or_raise_source_budget_after_review",
        );
        return Ok((blocked, None, false));
    }
    match fs::read_to_string(path) {
        Ok(source) => {
            if let Some(prior) = cached.and_then(|items| items.get(&relative)) {
                let source_fp = fingerprint(source.as_bytes());
                if prior.source == source
                    && prior.entry.relative_path == relative
                    && prior.entry.source_bytes == source.len() as u64
                    && prior.entry.source_fingerprint.as_deref() == Some(source_fp.as_str())
                {
                    return Ok((prior.entry.clone(), Some(prior.clone()), true));
                }
            }
            let classified = classify(&relative, &source);
            Ok((
                classified.clone(),
                Some(CachedClassification {
                    source,
                    entry: classified,
                }),
                false,
            ))
        }
        Err(err) => Ok((
            entry(
                &relative,
                metadata.len(),
                None,
                "unknown",
                "blocked",
                Some("source_decode_error"),
                Some(err.to_string()),
                Vec::new(),
                "repair_source_encoding",
            ),
            None,
            false,
        )),
    }
}

pub fn scan_migration_feedback(root: &Path) -> Result<MigrationFeedback, String> {
    scan_migration_feedback_impl(root, None)
}

pub fn scan_migration_feedback_with_cache(
    root: &Path,
    cache_path: &Path,
    converter_key: &str,
) -> Result<MigrationFeedback, String> {
    if converter_key.len() != 40 || !converter_key.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err("C6 cache converter key must be exact 40-character Git SHA".into());
    }
    if cache_path.starts_with(root) {
        return Err("C6 cache destination cannot be under the original source tree".into());
    }
    scan_migration_feedback_impl(
        root,
        Some((cache_path.to_path_buf(), converter_key.to_owned())),
    )
}

fn scan_migration_feedback_impl(
    root: &Path,
    cache_setting: Option<(PathBuf, String)>,
) -> Result<MigrationFeedback, String> {
    let paths = scan_csharp_source_paths(root)?;
    let previous_cache = cache_setting
        .as_ref()
        .and_then(|(path, key)| read_source_cache(path, key));
    let cached_entries = previous_cache.as_ref().map(|cache| &cache.entries);
    let workers = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
        .min(12);
    let next_index = std::sync::atomic::AtomicUsize::new(0);
    let rows = std::thread::scope(|scope| -> Result<Vec<ClassificationRow>, String> {
        let handles = (0..workers)
            .map(|_| {
                let paths = &paths;
                let next_index = &next_index;
                scope.spawn(move || {
                    let mut local = Vec::new();
                    loop {
                        let index = next_index.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if index >= paths.len() {
                            break;
                        }
                        let row = classify_scanned_source(root, &paths[index], cached_entries)?;
                        local.push((index, row));
                    }
                    Ok::<_, String>(local)
                })
            })
            .collect::<Vec<_>>();
        let mut indexed = Vec::with_capacity(paths.len());
        for handle in handles {
            let batch = handle
                .join()
                .map_err(|_| "C# source triage worker panicked".to_string())??;
            indexed.extend(batch);
        }
        indexed.sort_unstable_by_key(|(index, _)| *index);
        Ok(indexed.into_iter().map(|(_, row)| row).collect())
    })?;
    let mut entries = Vec::with_capacity(paths.len());
    let mut cache_entries = BTreeMap::new();
    let mut hits = 0;
    for (entry, cached, was_hit) in rows {
        hits += usize::from(was_hit);
        if let Some(cached) = cached {
            cache_entries.insert(entry.relative_path.clone(), cached);
        }
        entries.push(entry);
    }
    if let Some((path, key)) = cache_setting {
        if let Err(reason) = write_source_cache(&path, &key, cache_entries) {
            eprintln!("C6_SCAN_CACHE_WRITE_SKIPPED {reason}");
        }
        eprintln!("C6_SCAN_CACHE hits={hits} misses={}", entries.len() - hits);
    }

    let base_rel = "Assets/OVR/Scripts/Record.cs";
    let derived_rel = "Assets/OVR/Scripts/RangedRecord.cs";
    let base_present = entries.iter().any(|e| e.relative_path == base_rel);
    let derived_present = entries.iter().any(|e| e.relative_path == derived_rel);
    if base_present && derived_present {
        let base = root.join(base_rel);
        let derived = root.join(derived_rel);
        let types_ok = [base.as_path(), derived.as_path()].iter().all(|path| {
            fs::symlink_metadata(path)
                .is_ok_and(|m| m.file_type().is_file() && m.len() <= MAX_SOURCE_BYTES)
        });
        if types_ok {
            if let (Ok(base_source), Ok(derived_source)) =
                (fs::read_to_string(&base), fs::read_to_string(&derived))
            {
                if lower_record_chain_preview(base_rel, &base_source, derived_rel, &derived_source)
                    .is_ok()
                {
                    for e in &mut entries {
                        if e.relative_path == base_rel || e.relative_path == derived_rel {
                            let actual_bytes = if e.relative_path == base_rel {
                                base_source.as_bytes()
                            } else {
                                derived_source.as_bytes()
                            };
                            if e.source_bytes != actual_bytes.len() as u64
                                || e.source_fingerprint.as_deref()
                                    != Some(fingerprint(actual_bytes).as_str())
                            {
                                continue;
                            }
                            e.disposition = "experimental_class_preview".into();
                            e.blocker_category = Some("clr_reference_semantics_unverified".into());
                            e.blocker_detail = Some(
                                "two-file inheritance/UTF16/f32 preview; CLR identity/GC/polymorphism unverified"
                                    .into(),
                            );
                            e.next_action =
                                "execute_linked_record_chain_native_then_isolated_clr_oracle"
                                    .into();
                        }
                    }
                }
            }
        }
    }

    let fix_rel = "Assets/OVR/Scripts/FixRecord.cs";
    let delegate_rel = "Assets/OVR/Scripts/FixMethodDelegate.cs";
    if [base_rel, delegate_rel, fix_rel]
        .iter()
        .all(|rel| entries.iter().any(|e| e.relative_path == *rel))
    {
        let all_paths = [base_rel, delegate_rel, fix_rel].map(|relative| root.join(relative));
        let safe = all_paths.iter().all(|p| {
            fs::symlink_metadata(p)
                .is_ok_and(|m| m.file_type().is_file() && m.len() <= MAX_SOURCE_BYTES)
        });
        if safe {
            if let (Ok(base), Ok(delegate), Ok(fix)) = (
                fs::read_to_string(&all_paths[0]),
                fs::read_to_string(&all_paths[1]),
                fs::read_to_string(&all_paths[2]),
            ) {
                if lower_fix_record_mock_preview(
                    base_rel,
                    &base,
                    delegate_rel,
                    &delegate,
                    fix_rel,
                    &fix,
                )
                .is_ok()
                {
                    let sources = [
                        (base_rel, base.as_bytes()),
                        (delegate_rel, delegate.as_bytes()),
                        (fix_rel, fix.as_bytes()),
                    ];
                    let stable = sources.iter().all(|(name, bytes)| {
                        entries.iter().any(|e| {
                            e.relative_path == *name
                                && e.source_bytes == bytes.len() as u64
                                && e.source_fingerprint.as_deref()
                                    == Some(fingerprint(bytes).as_str())
                        })
                    });
                    if stable {
                        if let Some(target) =
                            entries.iter_mut().find(|e| e.relative_path == fix_rel)
                        {
                            target.disposition = "experimental_class_preview".into();
                            target.blocker_category = Some("unity_mock_bridge_only".into());
                            target.blocker_detail = Some(
                                "FixRecord/Record/delegate source graph lowered to Rust MOCK callbacks and opaque Unity object; real Unity/CLR dispatch unsupported".into(),
                            );
                            target.next_action =
                                "compile_rust_mock_then_verify_unity_delegate_clr_oracle_before_native_promotion"
                                    .into();
                        }
                    }
                }
            }
        }
    }

    let mut kind_counts = BTreeMap::new();
    let mut blocker_counts = BTreeMap::new();
    for e in &entries {
        *kind_counts.entry(e.source_kind.clone()).or_insert(0) += 1;
        if let Some(category) = &e.blocker_category {
            *blocker_counts.entry(category.clone()).or_insert(0) += 1;
        }
    }
    let count = |disposition: &str| {
        entries
            .iter()
            .filter(|e| e.disposition == disposition)
            .count()
    };
    let native_enum_candidates = count("native_enum_candidate");
    let native_value_candidates = count("native_value_candidate");
    let native_class_candidates = count("native_class_candidate");
    let experimental_class_previews = count("experimental_class_preview");
    let blocked = entries.len()
        - native_enum_candidates
        - native_value_candidates
        - native_class_candidates
        - experimental_class_previews;
    Ok(MigrationFeedback {
        schema: MIGRATION_FEEDBACK_SCHEMA.into(),
        root: root.display().to_string(),
        files_scanned: entries.len(),
        native_enum_candidates,
        native_value_candidates,
        native_class_candidates,
        experimental_class_previews,
        blocked,
        kind_counts,
        blocker_counts,
        original_clr_executed: false,
        native_generated_compiled: false,
        verified_against_original_clr: false,
        entries,
    })
}

fn tier(disposition: &str) -> u8 {
    match disposition {
        "native_enum_candidate" | "native_value_candidate" | "native_class_candidate" => 2,
        "experimental_class_preview" => 1,
        _ => 0,
    }
}

pub fn diff_migration_feedback(
    before: &MigrationFeedback,
    after: &MigrationFeedback,
) -> Result<MigrationFeedbackDiff, String> {
    if before.schema != MIGRATION_FEEDBACK_SCHEMA || after.schema != MIGRATION_FEEDBACK_SCHEMA {
        return Err("migration feedback schema mismatch".into());
    }
    let old = before
        .entries
        .iter()
        .map(|e| (e.relative_path.as_str(), e))
        .collect::<BTreeMap<_, _>>();
    let new = after
        .entries
        .iter()
        .map(|e| (e.relative_path.as_str(), e))
        .collect::<BTreeMap<_, _>>();
    if old.len() != before.entries.len() || new.len() != after.entries.len() {
        return Err("duplicate source paths in migration evidence".into());
    }
    let (mut improved, mut regressed, mut changed_source) = (Vec::new(), Vec::new(), Vec::new());
    let mut unchanged = 0;
    for (path, latest) in &new {
        if let Some(previous) = old.get(path) {
            if previous.source_fingerprint != latest.source_fingerprint
                || previous.source_bytes != latest.source_bytes
            {
                changed_source.push((*path).to_string());
            } else if tier(&latest.disposition) > tier(&previous.disposition) {
                improved.push((*path).to_string());
            } else if tier(&latest.disposition) < tier(&previous.disposition) {
                regressed.push((*path).to_string());
            } else {
                unchanged += 1;
            }
        }
    }
    let new_files: Vec<String> = new
        .keys()
        .filter(|path| !old.contains_key(**path))
        .map(|s| (*s).to_string())
        .collect();
    let removed_files: Vec<String> = old
        .keys()
        .filter(|path| !new.contains_key(**path))
        .map(|s| (*s).to_string())
        .collect();
    let gate_passed = regressed.is_empty() && removed_files.is_empty() && changed_source.is_empty();
    Ok(MigrationFeedbackDiff {
        schema: MIGRATION_DIFF_SCHEMA.into(),
        previous_files: before.entries.len(),
        current_files: after.entries.len(),
        improved,
        regressed: regressed.clone(),
        changed_source,
        new_files,
        removed_files,
        unchanged,
        gate_passed,
        original_clr_parity_verified: false,
    })
}
