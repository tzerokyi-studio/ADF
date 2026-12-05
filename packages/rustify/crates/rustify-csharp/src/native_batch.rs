use crate::{
    MigrationFeedback, PlainKind, analyze_value_source, lower_bool_getter_class,
    lower_constant_class, lower_csharp_enum, lower_packed_primitive_struct, lower_plain_data,
    lower_primary_constructor_struct, lower_primary_value_source, scan_migration_feedback,
    scan_migration_feedback_with_cache,
};
use serde::Serialize;
use std::collections::BTreeSet;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

pub const NATIVE_BATCH_SCHEMA: &str = "rustify/csharp-native-value-batch@3";

#[derive(Debug, Clone, Serialize)]
pub struct NativeBatchModule {
    pub source_path: String,
    pub rust_module: String,
    pub rust_type: String,
    pub member_count: usize,
    pub is_flags: bool,
    pub source_kind: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeBatchReport {
    pub schema: &'static str,
    pub sources_seen: usize,
    pub native_enum_modules_written: usize,
    pub native_value_modules_written: usize,
    pub native_class_modules_written: usize,
    pub blocked_or_unbatched: usize,
    pub original_clr_executed: bool,
    pub native_compiler_checked: bool,
    pub verified_against_original_clr: bool,
    pub modules: Vec<NativeBatchModule>,
    pub feedback: MigrationFeedback,
}

fn module_name(path: &str) -> Result<String, String> {
    if !path.ends_with(".cs") {
        return Err("C6 native batch requires a C# source path".into());
    }
    let mut name = String::from("cs_");
    let mut previous_underscore = false;
    for ch in path.trim_end_matches(".cs").chars() {
        if ch.is_ascii_alphanumeric() {
            name.push(ch.to_ascii_lowercase());
            previous_underscore = false;
        } else if ch == '.' || ch == '/' || ch == '\\' || ch == '-' || ch == '_' {
            if !previous_underscore {
                name.push('_');
                previous_underscore = true;
            }
        } else {
            return Err("unsafe non-ASCII native module name".into());
        }
    }
    if name.len() > 180 {
        return Err("native module identifier exceeds length limit".into());
    }
    Ok(name)
}

fn write_new(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)
        .map_err(|e| format!("cannot create new artifact {}: {e}", path.display()))?;
    file.write_all(bytes)
        .map_err(|e| format!("cannot write native artifact: {e}"))?;
    file.flush()
        .map_err(|e| format!("cannot flush native artifact: {e}"))
}

pub fn generate_native_enum_batch(
    source_root: &Path,
    output_dir: &Path,
) -> Result<NativeBatchReport, String> {
    generate_native_enum_batch_with_feedback(
        source_root,
        output_dir,
        scan_migration_feedback(source_root)?,
    )
}

pub fn generate_native_enum_batch_cached(
    source_root: &Path,
    output_dir: &Path,
    cache_path: &Path,
    converter_key: &str,
) -> Result<NativeBatchReport, String> {
    generate_native_enum_batch_with_feedback(
        source_root,
        output_dir,
        scan_migration_feedback_with_cache(source_root, cache_path, converter_key)?,
    )
}

fn generate_native_enum_batch_with_feedback(
    source_root: &Path,
    output_dir: &Path,
    feedback: MigrationFeedback,
) -> Result<NativeBatchReport, String> {
    let mut names = BTreeSet::new();
    let mut generated = Vec::new();
    let mut enum_count = 0;
    let mut value_count = 0;
    let mut class_count = 0;
    for entry in &feedback.entries {
        if entry.disposition != "native_enum_candidate"
            && entry.disposition != "native_value_candidate"
            && entry.disposition != "native_class_candidate"
        {
            continue;
        }
        let module = module_name(&entry.relative_path)?;
        if !names.insert(module.clone()) {
            return Err(format!(
                "two original source paths collide under native Rust module name {module}"
            ));
        }
        let source_path = source_root.join(&entry.relative_path);
        let source = fs::read_to_string(&source_path)
            .map_err(|e| format!("cannot reread {}: {e}", entry.relative_path))?;
        let (metadata, generated_source) = if entry.disposition == "native_class_candidate" {
            if let Ok(report) = lower_plain_data(&entry.relative_path, &source)
                && report.kind == PlainKind::Reference
            {
                class_count += 1;
                (
                    NativeBatchModule {
                        source_path: entry.relative_path.clone(),
                        rust_module: module,
                        rust_type: report.name.clone(),
                        member_count: report.fields.len(),
                        is_flags: false,
                        source_kind: "class".into(),
                    },
                    report.emit_rust(),
                )
            } else if let Ok(report) = lower_bool_getter_class(&entry.relative_path, &source) {
                class_count += 1;
                (
                    NativeBatchModule {
                        source_path: entry.relative_path.clone(),
                        rust_module: module,
                        rust_type: report.name.clone(),
                        member_count: report.fields.len() + report.getters.len(),
                        is_flags: false,
                        source_kind: "class".into(),
                    },
                    report.emit_rust(),
                )
            } else {
                let report =
                    lower_constant_class(&entry.relative_path, &source).map_err(|reason| {
                        format!(
                            "native constant-class capability changed after scan {}: {reason}",
                            entry.relative_path
                        )
                    })?;
                class_count += 1;
                (
                    NativeBatchModule {
                        source_path: entry.relative_path.clone(),
                        rust_module: module,
                        rust_type: report.name.clone(),
                        member_count: report.constants.len(),
                        is_flags: false,
                        source_kind: "class".into(),
                    },
                    report.emit_rust(),
                )
            }
        } else if entry.disposition == "native_enum_candidate" {
            let check = lower_csharp_enum(&entry.relative_path, &source)
                .map_err(|e| format!("enum source changed since scan: {e}"))?;
            enum_count += 1;
            (
                NativeBatchModule {
                    source_path: entry.relative_path.clone(),
                    rust_module: module,
                    rust_type: check.name.clone(),
                    member_count: check.members.len(),
                    is_flags: check.is_flags,
                    source_kind: "enum".into(),
                },
                check.emit_rust(),
            )
        } else if let Ok(check) = lower_primary_constructor_struct(&entry.relative_path, &source) {
            value_count += 1;
            (
                NativeBatchModule {
                    source_path: entry.relative_path.clone(),
                    rust_module: module,
                    rust_type: check.name.clone(),
                    member_count: check.fields.len(),
                    is_flags: false,
                    source_kind: "primary_constructor_struct".into(),
                },
                check.emit_rust(),
            )
        } else if let Ok(check) = lower_primary_value_source(&entry.relative_path, &source) {
            value_count += 1;
            (
                NativeBatchModule {
                    source_path: entry.relative_path.clone(),
                    rust_module: module,
                    rust_type: check.name.clone(),
                    member_count: 1,
                    is_flags: false,
                    source_kind: "struct".into(),
                },
                check.emit_rust(),
            )
        } else if let Ok(check) = lower_packed_primitive_struct(&entry.relative_path, &source) {
            value_count += 1;
            (
                NativeBatchModule {
                    source_path: entry.relative_path.clone(),
                    rust_module: module,
                    rust_type: check.name.clone(),
                    member_count: check.fields.len(),
                    is_flags: false,
                    source_kind: "packed_primitive_struct".into(),
                },
                check.emit_rust(),
            )
        } else if let Ok(report) = lower_plain_data(&entry.relative_path, &source)
            && report.kind == PlainKind::Value
        {
            value_count += 1;
            (
                NativeBatchModule {
                    source_path: entry.relative_path.clone(),
                    rust_module: module,
                    rust_type: report.name.clone(),
                    member_count: report.fields.len(),
                    is_flags: false,
                    source_kind: "plain_primitive_struct".into(),
                },
                report.emit_rust(),
            )
        } else {
            let check = analyze_value_source(&entry.relative_path, &source);
            if !check.complete() || check.structs.len() != 1 {
                return Err(format!(
                    "readonly value capability changed between scan and batch: {}",
                    entry.relative_path
                ));
            }
            let generated_rust = check.emit_rust().map_err(|reason| {
                format!(
                    "readonly value emitter changed between scan and batch {}: {reason}",
                    entry.relative_path
                )
            })?;
            let shape = &check.structs[0];
            value_count += 1;
            (
                NativeBatchModule {
                    source_path: entry.relative_path.clone(),
                    rust_module: module,
                    rust_type: shape.name.clone(),
                    member_count: shape.fields.len(),
                    is_flags: false,
                    source_kind: "readonly_struct".into(),
                },
                generated_rust,
            )
        };
        let expected = entry
            .source_fingerprint
            .as_deref()
            .ok_or("native candidate missing a source fingerprint")?;
        let snapshot = scan_single_fingerprint(source.as_bytes());
        if snapshot != expected {
            return Err(format!(
                "C# source changed during migration: {}",
                entry.relative_path
            ));
        }
        generated.push((metadata, generated_source));
    }
    if enum_count != feedback.native_enum_candidates
        || value_count != feedback.native_value_candidates
        || class_count != feedback.native_class_candidates
        || generated.len() != enum_count + value_count + class_count
    {
        return Err("C6 source inventory/native batch capability counts disagree".into());
    }

    fs::create_dir(output_dir)
        .map_err(|e| format!("native batch output must be a new directory: {e}"))?;
    let created = (|| -> Result<NativeBatchReport, String> {
        let src_dir = output_dir.join("src");
        let gen_dir = src_dir.join("generated");
        fs::create_dir(&src_dir).map_err(|e| format!("cannot create crate src: {e}"))?;
        fs::create_dir(&gen_dir).map_err(|e| format!("cannot create generated module dir: {e}"))?;
        let mut root = String::from(
            "//! Rustify C6 bounded native preview. Original C# parity unverified.\n\
             #![forbid(unsafe_code)]\n",
        );
        let mut modules = Vec::new();
        for (metadata, code) in generated {
            root.push_str(&format!(
                "#[path = \"generated/{}.rs\"]\npub mod {};\n",
                metadata.rust_module, metadata.rust_module
            ));
            write_new(
                &gen_dir.join(format!("{}.rs", metadata.rust_module)),
                code.as_bytes(),
            )?;
            modules.push(metadata);
        }
        write_new(
            &output_dir.join("Cargo.toml"),
            b"[package]\nname = \"rustify_source_enum_preview\"\nversion = \"0.0.0\"\nedition = \"2024\"\npublish = false\n\n[workspace]\n",
        )?;
        write_new(&src_dir.join("lib.rs"), root.as_bytes())?;
        let report = NativeBatchReport {
            schema: NATIVE_BATCH_SCHEMA,
            sources_seen: feedback.files_scanned,
            native_enum_modules_written: enum_count,
            native_value_modules_written: value_count,
            native_class_modules_written: class_count,
            blocked_or_unbatched: feedback.files_scanned - modules.len(),
            original_clr_executed: false,
            native_compiler_checked: false,
            verified_against_original_clr: false,
            modules,
            feedback,
        };
        let json = serde_json::to_vec_pretty(&report)
            .map_err(|e| format!("cannot serialize C6 batch manifest: {e}"))?;
        write_new(&output_dir.join("migration-report.json"), &json)?;
        Ok(report)
    })();
    if created.is_err() {
        let _ = fs::remove_dir_all(output_dir);
    }
    created
}

fn scan_single_fingerprint(bytes: &[u8]) -> String {
    let mut hash = 0xcbf29ce484222325_u64;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}
