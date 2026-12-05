use rustify_csharp::{
    ClassOwnershipRequest, CsharpSourceUnit, ExceptionStep, VmCommand, analyze_reference_aliases,
    analyze_reference_classes, analyze_reference_escape_constraints, analyze_reference_identity,
    analyze_reference_null_flow, analyze_reference_workspace_sources, analyze_source,
    analyze_value_source, analyze_workspace_sources, assess_class_ownership_policies,
    audit_class_differential_preflight, audit_reference_class_readiness,
    audit_reference_operations, build_class_exception_oracle_package,
    build_null_read_fault_harness, build_paired_class_harness, build_reference_class_ir,
    catalogue_class_exception_effects, catalogue_reference_effect_routes,
    catalogue_reference_flow_shapes, catalogue_reference_lifetime_constraints,
    catalogue_reference_operations, compare_class_exception_native_observables,
    compare_class_exception_observable_stdout, compare_class_exception_source_stdout,
    compare_class_fault_stdout, compare_class_parity_stdout, design_reference_class_contracts,
    design_reference_class_execution, emit_class_exception_native_probe,
    emit_reference_class_preview, generate_null_read_fault_probes,
    link_reference_class_ir_semantics, lower_class_exception_source, lower_reference_class_vm,
    propagate_reference_states, replay_class_exception_flow, replay_reference_class_vm,
    review_reference_policy_matrix, source_pair_fingerprint, triangulate_class_parity,
    witness_terminal_null_read,
};
use std::error::Error;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("rustify-csharp: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args.len() == 1 && args[0] == "--help" {
        println!(
            "rustify-csharp analyze|values-analyze <input.cs> [--json]\nrustify-csharp translate|values-translate <input.cs> <new-output.rs> [--json]\nrustify-csharp unity-pose-follow <input.cs> <new-contract.json> [--json] (source-derived Bevy BehaviorIR; CLR unverified)\nrustify-csharp class-fix-record-preview <Record.cs> <FixMethodDelegate.cs> <FixRecord.cs> <new-output.rs> [--json] (MOCK, not native ready)\nrustify-csharp class-record-chain-preview <Record.cs> <RangedRecord.cs> <new-output.rs> [--json]\nrustify-csharp class-auto-preview <input.cs> <new-output.rs> [--json] (experimental reference class; CLR unverified)\nrustify-csharp value-primary-translate <input.cs> <new-output.rs> [--json] (strict value preview, CLR parity unverified)\nrustify-csharp migration-batch <source-directory> <new-crate-dir> [--json] (enum-only standalone Cargo crate)\nrustify-csharp migration-feedback <source-directory> [--json] (typed source blocker report)\nrustify-csharp migration-feedback-diff <old.json> <new.json> [--json] (fail on same-source regression)\nrustify-csharp enum-scan <source-directory> [--json] (read-only; enum-only candidates)\nrustify-csharp enum-translate <input.cs> <new-output.rs> [--json] (bounded default-i32 enum; CLR parity unverified)\nrustify-csharp workspace-analyze|workspace-translate <manifest.json> [output.rs] [--json]\nrustify-csharp class-analyze <file.cs> [--json] (read-only; NO class codegen)\nrustify-csharp class-graph <manifest.json> [--json] (read-only type graph)\nrustify-csharp class-alias <manifest.json> [--json] (read-only handle-flow scan)\nrustify-csharp class-identity <manifest.json> [--json] (read-only equality/null scan)\nrustify-csharp class-null-flow <manifest.json> [--json] (read-only branch null analysis)\nrustify-csharp class-escape <manifest.json> [--json] (read-only escape constraints)\nrustify-csharp class-ownership <manifest.json> [--json] (candidate policy gate; ALWAYS blocks class emission)\nrustify-csharp class-contract <manifest.json> [--json] (unproven native class semantics contract; no emission)\nrustify-csharp class-ir <manifest.json> [--json] (declaration-only class IR; NO class emission)\nrustify-csharp class-semantics <manifest.json> [--json] (source-linked class IR; NO emission)\nrustify-csharp class-ops <manifest.json> [--json] (symbolic reference operations; NO emission)\nrustify-csharp class-op-gate <manifest.json> [--json] (source replay audit; ALWAYS blocks emission)\nrustify-csharp class-flow <manifest.json> [--json] (source-only reference CFG shape; NO emission)\nrustify-csharp class-flow-state <manifest.json> [--json] (symbolic reference state joins; NO emission)\nrustify-csharp class-effects <manifest.json> [--json] (branch-local potential escapes/effects; NO emission)\nrustify-csharp class-lifetime <manifest.json> [--json] (lifetime/GC obligations; NO emission)\nrustify-csharp class-policy-matrix <manifest.json> [--json] (blocked Box/Rc/Arc/GC candidates; NO emission)\nrustify-csharp class-fault-corpus <manifest.json> [--json] (generate typed per-field null probes; NO execution)\nrustify-csharp class-fault-corpus-write <manifest.json> <new-output-dir> [--json] (write separate negative-case manifests)\nrustify-csharp class-fault-witness <manifest.json> [--json] (Rust VM expected-failure witness; NOT CLR proof)\nrustify-csharp class-fault-harness <manifest.json> <new-output-dir> [--json] (write bounded NULL field-read probes)\nrustify-csharp class-fault-parity <manifest.json> <clr.stdout> <native.stdout> [--json] (compare supplied failure recordings)\nrustify-csharp class-diff-preflight <manifest.json> [--json] (diagnostic-only; ALWAYS BLOCKED)\nrustify-csharp class-harness <manifest.json> <new-output-dir> [--json] (write CLR/native paired sources; NEVER execute)\nrustify-csharp class-parity <manifest.json> <clr.stdout> <native.stdout> [--json] (compare supplied recordings; NOT proof)\nrustify-csharp class-preview <manifest.json> <new-output.rs> [--json] (explicit UNVERIFIED native source preview)\nrustify-csharp class-simulate <manifest.json> [--json] (bounded Rust-only class scenario; NOT CLR parity)\nrustify-csharp class-execution <manifest.json> [--json] (C5.21 transition design; ALWAYS DENIES emission)\nrustify-csharp class-readiness <manifest.json> [--json] (source-only preflight; ALWAYS DENIES native emission)\nrustify-csharp class-exception-effects <manifest.json> [--json] (read-only throw/finally/invocation inventory)\nrustify-csharp class-exception-replay <script.json> [--json] (authored Rust-only model; NOT CLR parity)\nrustify-csharp class-exception-source <file.cs> <class> <member> [--constructor] [--json] (strict AST lowering; NO CLR execution)\nrustify-csharp class-exception-source-parity <file.cs> <class> <member> <clr.stdout> <native.stdout> [--constructor] [--json] (OFFLINE supplied recordings only)\nrustify-csharp class-exception-oracle <file.cs> <class> <member> <new-dir> [--constructor] [--json] (write unexecuted CLR oracle sources)\nrustify-csharp class-exception-observable-parity <file.cs> <class> <member> <clr.stdout> [--constructor] [--json] (compare supplied CLR output to real source observable markers)\nrustify-csharp class-exception-native-probe <file.cs> <class> <member> <new-output.rs> [--constructor] [--json] (generate Rust executable source; NO build)\nrustify-csharp class-exception-native-parity <file.cs> <class> <member> <clr.stdout> <native.stdout> [--constructor] [--json] (compare offline supplied paired observable output)"
        );
        return Ok(());
    }
    let json = args.last().is_some_and(|s| s == "--json");
    let argc = args.len() - usize::from(json);
    if argc < 2 {
        return Err("usage: rustify-csharp analyze|values-analyze <file.cs> [--json] | translate|values-translate <file.cs> <new-file.rs> [--json]".into());
    }
    if args[0] == "unity-pose-follow" {
        if argc != 3 {
            return Err("usage: unity-pose-follow <source.cs> <new-contract.json> [--json]".into());
        }
        let input = Path::new(&args[1]);
        let output = Path::new(&args[2]);
        let metadata = std::fs::symlink_metadata(input)?;
        if !metadata.file_type().is_file()
            || metadata.len() > 1024 * 1024
            || input.extension().and_then(|s| s.to_str()) != Some("cs")
            || output.extension().and_then(|s| s.to_str()) != Some("json")
        {
            return Err(
                "unity-pose-follow needs one regular <=1MiB .cs input and a new .json output"
                    .into(),
            );
        }
        let source = std::fs::read_to_string(input)?;
        let report = rustify_csharp::lower_unity_pose_follow(&args[1], &source)?;
        let content = serde_json::to_vec_pretty(&report)?;
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(output)?;
        file.write_all(&content)?;
        file.write_all(b"\n")?;
        file.flush()?;
        if json {
            println!("{}", serde_json::to_string_pretty(&report)?);
        } else {
            println!(
                "Unity BehaviorIR {} written (no CLR/native-runtime parity claim)",
                report.class_name
            );
        }
        return Ok(());
    }
    if args[0] == "class-fix-record-preview" {
        if argc != 5 {
            return Err(
                "usage: rustify-csharp class-fix-record-preview <Record.cs> <FixMethodDelegate.cs> <FixRecord.cs> <new-output.rs> [--json]"
                    .into(),
            );
        }
        let base = Path::new(&args[1]);
        let delegate = Path::new(&args[2]);
        let fix = Path::new(&args[3]);
        let output = Path::new(&args[4]);
        if [base, delegate, fix].iter().any(|p| {
            p.extension().and_then(|s| s.to_str()) != Some("cs")
                || std::fs::symlink_metadata(p)
                    .map_or(true, |m| !m.file_type().is_file() || m.len() > 1024 * 1024)
        }) || output.extension().and_then(|s| s.to_str()) != Some("rs")
        {
            return Err(
                "FixRecord mock preview: three regular <=1MiB .cs and fresh .rs required".into(),
            );
        }
        let base_source = std::fs::read_to_string(base)?;
        let delegate_source = std::fs::read_to_string(delegate)?;
        let fix_source = std::fs::read_to_string(fix)?;
        let report = rustify_csharp::lower_fix_record_mock_preview(
            &args[1],
            &base_source,
            &args[2],
            &delegate_source,
            &args[3],
            &fix_source,
        )
        .map_err(|reason| format!("C6 FixRecord mock preview denied: {reason}"))?;
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(output)?;
        file.write_all(report.emit_rust().as_bytes())?;
        file.flush()?;
        if json {
            println!("{}", serde_json::to_string_pretty(&report)?);
        } else {
            println!(
                "C6 experimental FixRecord MOCK preview written. Unity/CLR parity NOT verified."
            );
        }
        return Ok(());
    }
    if args[0] == "class-record-chain-preview" {
        if argc != 4 {
            return Err(
                "usage: rustify-csharp class-record-chain-preview <base.cs> <derived.cs> <new-output.rs> [--json]"
                    .into(),
            );
        }
        let base = Path::new(&args[1]);
        let derived = Path::new(&args[2]);
        let output = Path::new(&args[3]);
        if [base, derived].iter().any(|path| {
            path.extension().and_then(|s| s.to_str()) != Some("cs")
                || std::fs::metadata(path).map_or(true, |m| m.len() > 1024 * 1024)
        }) || output.extension().and_then(|s| s.to_str()) != Some("rs")
        {
            return Err(
                "C6 class record-chain preview requires two <=1MiB .cs files and new .rs output"
                    .into(),
            );
        }
        let base_source = std::fs::read_to_string(base)?;
        let derived_source = std::fs::read_to_string(derived)?;
        let report = rustify_csharp::lower_record_chain_preview(
            &args[1],
            &base_source,
            &args[2],
            &derived_source,
        )
        .map_err(|reason| format!("C6 record chain preview refused: {reason}"))?;
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(output)?;
        file.write_all(report.emit_rust().as_bytes())?;
        file.flush()?;
        if json {
            println!("{}", serde_json::to_string_pretty(&report)?);
        } else {
            println!(
                "C6 experimental {} -> {} chain preview written. CLR inheritance NOT verified.",
                report.base_class, report.derived_class
            );
        }
        return Ok(());
    }
    if args[0] == "class-auto-preview" {
        if argc != 3 {
            return Err(
                "usage: rustify-csharp class-auto-preview <input.cs> <new-output.rs> [--json]"
                    .into(),
            );
        }
        let input = Path::new(&args[1]);
        let output = Path::new(&args[2]);
        if input.extension().and_then(|s| s.to_str()) != Some("cs")
            || std::fs::metadata(input)?.len() > 1024 * 1024
            || output.extension().and_then(|s| s.to_str()) != Some("rs")
        {
            return Err(
                "C6 experimental class preview requires <=1 MiB .cs and new .rs output".into(),
            );
        }
        let source = std::fs::read_to_string(input)?;
        let report = rustify_csharp::lower_auto_property_class_preview(&args[1], &source)
            .map_err(|reason| format!("C6 class preview refused: {reason}"))?;
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(output)?;
        file.write_all(report.emit_rust().as_bytes())?;
        file.flush()?;
        if json {
            println!("{}", serde_json::to_string_pretty(&report)?);
        } else {
            println!(
                "C6 experimental class preview {} written. CLR/GC/inheritance NOT verified.",
                report.class_name
            );
        }
        return Ok(());
    }
    if args[0] == "value-primary-translate" {
        if argc != 3 {
            return Err(
                "usage: rustify-csharp value-primary-translate <file.cs> <new-output.rs> [--json]"
                    .into(),
            );
        }
        let input = Path::new(&args[1]);
        let output = Path::new(&args[2]);
        if input.extension().and_then(|s| s.to_str()) != Some("cs")
            || std::fs::metadata(input)?.len() > 1024 * 1024
            || output.extension().and_then(|s| s.to_str()) != Some("rs")
        {
            return Err(
                "C6 primary-value input must be <=1 MiB .cs, new output must be .rs".into(),
            );
        }
        let source = std::fs::read_to_string(input)?;
        let report = rustify_csharp::lower_primary_value_source(&args[1], &source)
            .map_err(|reason| format!("native primary-value translation refused: {reason}"))?;
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(output)?;
        file.write_all(report.emit_rust().as_bytes())?;
        file.flush()?;
        if json {
            println!("{}", serde_json::to_string_pretty(&report)?);
        } else {
            println!(
                "C6 value preview for {} generated. Original CLR parity UNVERIFIED.",
                report.name
            );
        }
        return Ok(());
    }
    if args[0] == "migration-batch" {
        if argc != 3 {
            return Err(
                "usage: rustify-csharp migration-batch <source-directory> <new-output-directory> [--json]"
                    .into(),
            );
        }
        let report = match (
            std::env::var_os("RUSTIFY_C6_SCAN_CACHE_PATH"),
            std::env::var("RUSTIFY_C6_CONVERTER_KEY").ok(),
        ) {
            (None, None) => {
                rustify_csharp::generate_native_enum_batch(Path::new(&args[1]), Path::new(&args[2]))
            }
            (Some(cache), Some(key)) => rustify_csharp::generate_native_enum_batch_cached(
                Path::new(&args[1]),
                Path::new(&args[2]),
                Path::new(&cache),
                &key,
            ),
            _ => Err("C6 cache requires both path and converter SHA".into()),
        }
        .map_err(|reason| format!("native enum batch refused: {reason}"))?;
        if json {
            println!("{}", serde_json::to_string_pretty(&report)?);
        } else {
            println!(
                "C6 native enum-only Cargo crate: {} generated modules, {} blocked/unbatched. CLR parity NOT verified.",
                report.native_enum_modules_written, report.blocked_or_unbatched
            );
        }
        return Ok(());
    }
    if args[0] == "migration-feedback" {
        if argc != 2 {
            return Err("usage: rustify-csharp migration-feedback <directory> [--json]".into());
        }
        let report = rustify_csharp::scan_migration_feedback(Path::new(&args[1]))
            .map_err(|e| format!("migration feedback refused: {e}"))?;
        if json {
            println!("{}", serde_json::to_string_pretty(&report)?);
        } else {
            println!(
                "C6 real source feedback: {} files, {} enum + {} value candidates, {} experimental class previews, {} blocked",
                report.files_scanned,
                report.native_enum_candidates,
                report.native_value_candidates,
                report.experimental_class_previews,
                report.blocked
            );
            for (category, count) in &report.blocker_counts {
                println!("BLOCKER {category}: {count}");
            }
        }
        return Ok(());
    }
    if args[0] == "migration-feedback-diff" {
        if argc != 3 {
            return Err(
                "usage: rustify-csharp migration-feedback-diff <old.json> <new.json> [--json]"
                    .into(),
            );
        }
        let read_feedback =
            |arg: &str| -> Result<rustify_csharp::MigrationFeedback, Box<dyn Error>> {
                let path = Path::new(arg);
                if path.extension().and_then(|x| x.to_str()) != Some("json")
                    || std::fs::metadata(path)?.len() > 16 * 1024 * 1024
                {
                    return Err("migration feedback JSON must be <= 16 MiB".into());
                }
                Ok(serde_json::from_str(&std::fs::read_to_string(path)?)?)
            };
        let before = read_feedback(&args[1])?;
        let after = read_feedback(&args[2])?;
        let diff = rustify_csharp::diff_migration_feedback(&before, &after)?;
        if json {
            println!("{}", serde_json::to_string_pretty(&diff)?);
        } else {
            println!(
                "C6 source diff: {} improved, {} regressed, {} changed sources, {} new, {} removed",
                diff.improved.len(),
                diff.regressed.len(),
                diff.changed_source.len(),
                diff.new_files.len(),
                diff.removed_files.len()
            );
            for path in &diff.regressed {
                eprintln!("REGRESSED {path}");
            }
        }
        if !diff.gate_passed {
            return Err("C6 regression gate denied unchanged-source capability loss".into());
        }
        return Ok(());
    }
    if args[0] == "enum-scan" {
        if argc != 2 {
            return Err("usage: rustify-csharp enum-scan <source-directory> [--json]".into());
        }
        let report = rustify_csharp::inventory_csharp_enums(Path::new(&args[1]))
            .map_err(|reason| format!("enum inventory refused: {reason}"))?;
        if json {
            println!("{}", serde_json::to_string_pretty(&report)?);
        } else {
            println!(
                "C# enum-only inventory: {} sources, {} native enum candidates, {} blocked. Original CLR parity unverified.",
                report.files_scanned, report.enum_candidates, report.blocked
            );
            for entry in &report.entries {
                if let Some(reason) = &entry.blocker {
                    println!("BLOCKED {}: {}", entry.relative_path, reason);
                }
            }
        }
        return Ok(());
    }
    if args[0] == "enum-translate" {
        if argc != 3 {
            return Err(
                "usage: rustify-csharp enum-translate <file.cs> <new-output.rs> [--json]".into(),
            );
        }
        let source_path = Path::new(&args[1]);
        if source_path.extension().and_then(|s| s.to_str()) != Some("cs")
            || std::fs::metadata(source_path)?.len() > 1024 * 1024
        {
            return Err("enum input must be one bounded .cs source".into());
        }
        let target_path = Path::new(&args[2]);
        if target_path.extension().and_then(|s| s.to_str()) != Some("rs") {
            return Err("enum native output must have .rs extension".into());
        }
        let source = std::fs::read_to_string(source_path)?;
        let report = rustify_csharp::lower_csharp_enum(&args[1], &source)
            .map_err(|e| format!("enum conversion blocked: {e}"))?;
        let generated = report.emit_rust();
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(target_path)?;
        file.write_all(generated.as_bytes())?;
        file.flush()?;
        if json {
            println!("{}", serde_json::to_string_pretty(&report)?);
        } else {
            println!(
                "Generated native Rust for {} ({} enum members). CLR parity not verified.",
                report.name,
                report.members.len()
            );
        }
        return Ok(());
    }
    if matches!(
        args[0].as_str(),
        "class-exception-source"
            | "class-exception-source-parity"
            | "class-exception-oracle"
            | "class-exception-observable-parity"
            | "class-exception-native-probe"
            | "class-exception-native-parity"
    ) {
        let constructor = args
            .get(argc.saturating_sub(1))
            .is_some_and(|value| value == "--constructor");
        let positional = argc - usize::from(constructor);
        let paired = args[0] == "class-exception-source-parity";
        let oracle = args[0] == "class-exception-oracle";
        let observable = args[0] == "class-exception-observable-parity";
        let native_probe = args[0] == "class-exception-native-probe";
        let native_pair = args[0] == "class-exception-native-parity";
        let expected_positional = if paired || native_pair {
            6
        } else if oracle || observable || native_probe {
            5
        } else {
            4
        };
        if positional != expected_positional {
            return Err("usage: class-exception-source <file.cs> <class> <member> [--constructor] [--json] | class-exception-source-parity <file.cs> <class> <member> <clr.stdout> <native.stdout> [--constructor] [--json] | class-exception-oracle <file.cs> <class> <member> <new-dir> [--constructor] [--json] | class-exception-observable-parity <file.cs> <class> <member> <clr.stdout> [--constructor] [--json]".into());
        }
        let source_path = Path::new(&args[1]);
        if source_path.extension().and_then(|value| value.to_str()) != Some("cs") {
            return Err("exception source requires an explicit .cs file".into());
        }
        let meta = std::fs::symlink_metadata(source_path)?;
        if !meta.is_file() || meta.file_type().is_symlink() || meta.len() > 1024 * 1024 {
            return Err("exception source must be a non-symlink file no larger than 1 MiB".into());
        }
        let source = CsharpSourceUnit {
            path: source_path.to_string_lossy().into_owned(),
            content: std::fs::read_to_string(source_path)?,
        };
        let report = lower_class_exception_source(&source, &args[2], &args[3], constructor)?;
        if oracle {
            let bundle = build_class_exception_oracle_package(&source, &report)?;
            let native = emit_class_exception_native_probe(&report)?;
            let output = Path::new(&args[4]);
            std::fs::create_dir(output)?;
            for (file, content) in [
                ("OriginalSource.cs", bundle.original_source.as_str()),
                (
                    "OriginalHarness.cs",
                    bundle.original_harness_source.as_str(),
                ),
                ("Oracle.csproj", bundle.oracle_project_source.as_str()),
                ("ModelTrace.txt", bundle.expected_model_stdout.as_str()),
                ("NativeProbe.rs", native.native_source.as_str()),
                (
                    "ExpectedNativeTrace.txt",
                    native.expected_native_stdout.as_str(),
                ),
            ] {
                let mut handle = OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(output.join(file))?;
                handle.write_all(content.as_bytes())?;
                handle.flush()?;
            }
            if json {
                println!(
                    "{}",
                    serde_json::json!({
                        "schema": bundle.schema,
                        "source_fingerprint": bundle.source_fingerprint,
                        "output": output.display().to_string(),
                        "package_generated": true,
                        "clr_executed": false,
                        "native_ready": false,
                    })
                );
            } else {
                println!(
                    "C# source oracle authored at {}; original CLR NOT executed",
                    output.display()
                );
            }
        } else if native_probe {
            let generated = emit_class_exception_native_probe(&report)?;
            let output = Path::new(&args[4]);
            if output.extension().and_then(|value| value.to_str()) != Some("rs") {
                return Err("native exception probe output must end with .rs".into());
            }
            let mut handle = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(output)?;
            handle.write_all(generated.native_source.as_bytes())?;
            handle.flush()?;
            if json {
                println!(
                    "{}",
                    serde_json::json!({
                        "schema": generated.schema,
                        "source_fingerprint": generated.source_fingerprint,
                        "output": output.display().to_string(),
                        "native_source_generated": true,
                        "rust_compiler_executed": false,
                        "clr_parity_verified": false,
                        "native_class_emitter_ready": false,
                    })
                );
            } else {
                println!(
                    "Rust exception probe authored at {}; Rust compilation NOT executed",
                    output.display()
                );
            }
        } else if native_pair {
            let clr = Path::new(&args[4]);
            let native = Path::new(&args[5]);
            if std::fs::canonicalize(clr)? == std::fs::canonicalize(native)? {
                return Err("native/original capture inputs must be distinct files".into());
            }
            for path in [clr, native] {
                let info = std::fs::symlink_metadata(path)?;
                if !info.is_file() || info.file_type().is_symlink() || info.len() > 64 * 1024 {
                    return Err("paired observable captures must be files up to 64 KiB".into());
                }
            }
            let comparison = compare_class_exception_native_observables(
                &report,
                &std::fs::read_to_string(clr)?,
                &std::fs::read_to_string(native)?,
            );
            if json {
                println!("{}", serde_json::to_string_pretty(&comparison)?);
            } else {
                println!(
                    "C# original and Rust probe observable model agreement: {}; process provenance UNVERIFIED",
                    comparison.pair_observables_match,
                );
            }
            if !comparison.pair_observables_match {
                return Err("original/native transcripts differ from source observables".into());
            }
        } else if observable {
            let original = Path::new(&args[4]);
            let info = std::fs::symlink_metadata(original)?;
            if !info.is_file() || info.file_type().is_symlink() || info.len() > 64 * 1024 {
                return Err("supplied CLR transcript must be a regular file up to 64 KiB".into());
            }
            let comparison = compare_class_exception_observable_stdout(
                &report,
                &std::fs::read_to_string(original)?,
            );
            if json {
                println!("{}", serde_json::to_string_pretty(&comparison)?);
            } else {
                println!(
                    "C# original-vs-model observable markers agree: {}; CLR capture provenance UNVERIFIED",
                    comparison.supplied_clr_matches_source_model,
                );
            }
            if !comparison.supplied_clr_matches_source_model {
                return Err("CLR-labeled transcript differs from the observable model".into());
            }
        } else if paired {
            let clr = Path::new(&args[4]);
            let native = Path::new(&args[5]);
            if std::fs::canonicalize(clr)? == std::fs::canonicalize(native)? {
                return Err("original/native recordings must be separate input files".into());
            }
            for path in [clr, native] {
                let info = std::fs::symlink_metadata(path)?;
                if !info.is_file() || info.file_type().is_symlink() || info.len() > 64 * 1024 {
                    return Err("offline trace requires a regular file up to 64 KiB".into());
                }
            }
            let comparison = compare_class_exception_source_stdout(
                &report,
                &std::fs::read_to_string(clr)?,
                &std::fs::read_to_string(native)?,
            );
            if json {
                println!("{}", serde_json::to_string_pretty(&comparison)?);
            } else {
                println!(
                    "C# exceptional source differential: {} matched; origin UNVERIFIED",
                    comparison.pair_observations_match,
                );
            }
            if !comparison.pair_observations_match {
                return Err("offline original/native transcripts differ from bounded model".into());
            }
        } else if json {
            println!("{}", serde_json::to_string_pretty(&report)?);
        } else {
            println!(
                "C# exceptional AST lowered: {} steps, {} model events; CLR semantics UNVERIFIED",
                report.steps.len(),
                report.trace.events.len(),
            );
        }
        return Ok(());
    }
    if args[0] == "class-exception-replay" {
        if argc != 2 {
            return Err("usage: class-exception-replay <script.json> [--json]".into());
        }
        let path = Path::new(&args[1]);
        if path.extension().and_then(|extension| extension.to_str()) != Some("json")
            || std::fs::metadata(path)?.len() > 64 * 1024
        {
            return Err("exception script must be bounded .json (at most 64 KiB)".into());
        }
        let steps: Vec<ExceptionStep> = serde_json::from_slice(&std::fs::read(path)?)?;
        let trace = replay_class_exception_flow(&steps)?;
        if json {
            println!("{}", serde_json::to_string_pretty(&trace)?);
        } else {
            println!(
                "C# exceptional model: {} events; CLR parity UNVERIFIED, native class emission REFUSED",
                trace.events.len()
            );
        }
        return Ok(());
    }
    if args[0] == "class-analyze" {
        return run_class_analysis(&args, argc, json);
    }
    if matches!(args[0].as_str(), "values-analyze" | "values-translate") {
        return run_values(&args, argc, json);
    }
    if matches!(
        args[0].as_str(),
        "workspace-analyze"
            | "workspace-translate"
            | "class-graph"
            | "class-alias"
            | "class-identity"
            | "class-null-flow"
            | "class-escape"
            | "class-ownership"
            | "class-contract"
            | "class-ir"
            | "class-semantics"
            | "class-ops"
            | "class-op-gate"
            | "class-flow"
            | "class-flow-state"
            | "class-effects"
            | "class-lifetime"
            | "class-policy-matrix"
            | "class-fault-corpus"
            | "class-fault-corpus-write"
            | "class-fault-witness"
            | "class-fault-harness"
            | "class-fault-parity"
            | "class-diff-preflight"
            | "class-harness"
            | "class-parity"
            | "class-preview"
            | "class-simulate"
            | "class-execution"
            | "class-readiness"
            | "class-exception-effects"
    ) {
        return run_workspace(&args, argc, json);
    }
    let source = &args[1];
    if Path::new(source).extension().and_then(|ext| ext.to_str()) != Some("cs") {
        return Err("source must be a .cs file".into());
    }
    if std::fs::metadata(source)?.len() > 1024 * 1024 {
        return Err("source larger than 1 MiB slice limit".into());
    }
    let input = std::fs::read_to_string(source)?;
    let report = analyze_source(source, &input);
    if json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        println!(
            "C# parsed: {} methods, {} lowered, {} blockers; parity UNVERIFIED",
            report.discovered,
            report.lowered,
            report.blockers.len()
        );
        for blocker in &report.blockers {
            eprintln!(
                "{}:{}: {}",
                blocker.span.file, blocker.span.line, blocker.reason
            );
        }
    }
    match args[0].as_str() {
        "analyze" if argc == 2 => {
            if !report.complete() {
                return Err("C# analysis blocked".into());
            }
            Ok(())
        }
        "translate" if argc == 3 => {
            let target = Path::new(&args[2]);
            if target.extension().and_then(|ext| ext.to_str()) != Some("rs") {
                return Err("native output requires .rs extension".into());
            }
            let native = report.emit_rust()?;
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(target)?;
            file.write_all(native.as_bytes())?;
            file.flush()?;
            if !json {
                println!(
                    "Native Rust emitted to {}; original-vs-Rust parity NOT proven",
                    target.display()
                );
            }
            Ok(())
        }
        _ => Err("unknown operation or invalid arguments".into()),
    }
}

fn run_values(args: &[String], argc: usize, json: bool) -> Result<(), Box<dyn Error>> {
    let source = &args[1];
    if Path::new(source).extension().and_then(|ext| ext.to_str()) != Some("cs") {
        return Err("value source must be a .cs file".into());
    }
    if std::fs::metadata(source)?.len() > 1024 * 1024 {
        return Err("source larger than 1 MiB limit".into());
    }
    let text = std::fs::read_to_string(source)?;
    let report = analyze_value_source(source, &text);
    if json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        println!(
            "C# readonly structs: {}, blockers: {}, original parity UNVERIFIED",
            report.structs.len(),
            report.blockers.len()
        );
        for b in &report.blockers {
            eprintln!("{}:{}: {}", b.span.file, b.span.line, b.reason);
        }
    }
    match (args[0].as_str(), argc) {
        ("values-analyze", 2) => {
            if !report.complete() {
                return Err("readonly C# structs have unsupported declarations".into());
            }
            Ok(())
        }
        ("values-translate", 3) => {
            let target = Path::new(&args[2]);
            if target.extension().and_then(|ext| ext.to_str()) != Some("rs") {
                return Err("output must end with .rs".into());
            }
            let generated = report.emit_rust()?;
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(target)?;
            file.write_all(generated.as_bytes())?;
            file.flush()?;
            if !json {
                println!("Native value type generated; original-vs-Rust behavior UNVERIFIED");
            }
            Ok(())
        }
        _ => Err("invalid readonly struct operation".into()),
    }
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ExplicitWorkspace {
    root: String,
    sources: Vec<String>,
    #[serde(default)]
    ownership_candidates: Vec<ClassOwnershipRequest>,
    #[serde(default)]
    scenario: Vec<VmCommand>,
}

fn run_workspace(args: &[String], argc: usize, json: bool) -> Result<(), Box<dyn Error>> {
    if !matches!(
        (args[0].as_str(), argc),
        ("workspace-analyze", 2)
            | ("workspace-translate", 3)
            | ("class-graph", 2)
            | ("class-alias", 2)
            | ("class-identity", 2)
            | ("class-null-flow", 2)
            | ("class-escape", 2)
            | ("class-ownership", 2)
            | ("class-contract", 2)
            | ("class-ir", 2)
            | ("class-semantics", 2)
            | ("class-ops", 2)
            | ("class-op-gate", 2)
            | ("class-flow", 2)
            | ("class-flow-state", 2)
            | ("class-effects", 2)
            | ("class-lifetime", 2)
            | ("class-policy-matrix", 2)
            | ("class-fault-corpus", 2)
            | ("class-fault-corpus-write", 3)
            | ("class-fault-witness", 2)
            | ("class-fault-harness", 3)
            | ("class-fault-parity", 4)
            | ("class-diff-preflight", 2)
            | ("class-harness", 3)
            | ("class-parity", 4)
            | ("class-preview", 3)
            | ("class-simulate", 2)
            | ("class-execution", 2)
            | ("class-readiness", 2)
            | ("class-exception-effects", 2)
    ) {
        return Err("workspace usage: workspace-analyze <manifest.json> or workspace-translate <manifest.json> <new-output.rs>".into());
    }
    let manifest_path = Path::new(&args[1]);
    if manifest_path.extension().and_then(|s| s.to_str()) != Some("json")
        || std::fs::metadata(manifest_path)?.len() > 64 * 1024
    {
        return Err("workspace manifest must be a bounded .json file".into());
    }
    let manifest: ExplicitWorkspace = serde_json::from_slice(&std::fs::read(manifest_path)?)?;
    if manifest.sources.is_empty() || manifest.sources.len() > 256 {
        return Err("workspace supports 1..=256 explicit source files".into());
    }
    if !matches!(
        args[0].as_str(),
        "class-ownership"
            | "class-contract"
            | "class-ir"
            | "class-semantics"
            | "class-ops"
            | "class-op-gate"
            | "class-flow"
            | "class-flow-state"
            | "class-effects"
            | "class-lifetime"
            | "class-policy-matrix"
            | "class-fault-corpus"
            | "class-fault-corpus-write"
            | "class-fault-witness"
            | "class-fault-harness"
            | "class-fault-parity"
            | "class-diff-preflight"
            | "class-harness"
            | "class-parity"
            | "class-preview"
            | "class-simulate"
            | "class-execution"
            | "class-readiness"
    ) && !manifest.ownership_candidates.is_empty()
    {
        return Err("ownership_candidates are only accepted by class-ownership/class-contract/class-ir/class-semantics/class-ops/class-op-gate/class-flow/class-flow-state/class-effects/class-lifetime/class-policy-matrix/class-execution/class-readiness".into());
    }
    if manifest.ownership_candidates.len() > 256 {
        return Err("at most 256 explicit class ownership candidates".into());
    }
    if !matches!(
        args[0].as_str(),
        "class-simulate"
            | "class-fault-corpus"
            | "class-fault-corpus-write"
            | "class-fault-witness"
            | "class-fault-harness"
            | "class-fault-parity"
            | "class-diff-preflight"
            | "class-harness"
            | "class-parity"
            | "class-preview"
    ) && !manifest.scenario.is_empty()
    {
        return Err(
            "scenario is only permitted by the explicit class VM/harness/preview commands".into(),
        );
    }
    if manifest.scenario.len() > 256 {
        return Err("class-simulate accepts at most 256 bounded commands".into());
    }
    let base = manifest_path.parent().unwrap_or_else(|| Path::new("."));
    let mut sources = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    let mut bytes = 0_usize;
    for item in manifest.sources {
        if !item.ends_with(".cs")
            || item.contains(':')
            || item.contains('\\')
            || item.starts_with('/')
            || item.starts_with("./")
            || item
                .split('/')
                .any(|c| c.is_empty() || c == "." || c == "..")
            || !seen.insert(item.clone())
        {
            return Err("unsafe, duplicate or unsupported workspace source path".into());
        }
        let path = base.join(&item);
        let info = std::fs::symlink_metadata(&path)?;
        if info.file_type().is_symlink() || !info.is_file() || info.len() > 1024 * 1024 {
            return Err("workspace source must be a real .cs file no larger than 1 MiB".into());
        }
        bytes += usize::try_from(info.len())?;
        if bytes > 32 * 1024 * 1024 {
            return Err("workspace exceeds 32 MiB".into());
        }
        sources.push(CsharpSourceUnit {
            path: item,
            content: std::fs::read_to_string(&path)?,
        });
    }
    if args[0] == "class-exception-effects" {
        let report = catalogue_class_exception_effects(&manifest.root, &sources);
        if json {
            println!("{}", serde_json::to_string_pretty(&report)?);
        } else {
            println!(
                "C# exceptional effects: {} source sites, {} syntax blockers; CLR parity UNVERIFIED, native class emission REFUSED",
                report.sites.len(),
                report.blockers.len()
            );
        }
        if !report.syntax_inventory_complete {
            return Err("C# exceptional source inventory incomplete".into());
        }
        return Ok(());
    }
    if args[0] == "class-graph" {
        let report = analyze_reference_workspace_sources(&manifest.root, &sources);
        if json {
            println!("{}", serde_json::to_string_pretty(&report)?);
        } else {
            let unresolved = report
                .edges
                .iter()
                .filter(|edge| {
                    edge.resolution != "declared_class" && edge.resolution != "builtin_value"
                })
                .count();
            println!(
                "C# class type graph: {} classes, {} type edges, {} unresolved, {} blockers; native emission UNAVAILABLE",
                report.classes.len(),
                report.edges.len(),
                unresolved,
                report.blockers.len()
            );
            for blocker in &report.blockers {
                eprintln!(
                    "{}:{}: {}",
                    blocker.span.file, blocker.span.line, blocker.reason
                );
            }
        }
        if !report.syntax_analyzed || !report.blockers.is_empty() {
            return Err("C# reference class graph has unclassified source declarations".into());
        }
        return Ok(());
    }
    if args[0] == "class-alias" {
        let report = analyze_reference_aliases(&manifest.root, &sources);
        if json {
            println!("{}", serde_json::to_string_pretty(&report)?);
        } else {
            let events = report.methods.iter().map(|m| m.events.len()).sum::<usize>();
            println!(
                "C# class handles: {} straight-line methods, {} events, {} blockers; native class emission UNAVAILABLE",
                report.methods.len(),
                events,
                report.blockers.len()
            );
            for blocker in &report.blockers {
                eprintln!(
                    "{}:{}: {}",
                    blocker.span.file, blocker.span.line, blocker.reason
                );
            }
        }
        if !report.analysis_complete {
            return Err(
                "class alias analysis incomplete; unresolved control flow or reference effects"
                    .into(),
            );
        }
        return Ok(());
    }
    if args[0] == "class-identity" {
        let report = analyze_reference_identity(&manifest.root, &sources);
        if json {
            println!("{}", serde_json::to_string_pretty(&report)?);
        } else {
            let observations = report
                .methods
                .iter()
                .flat_map(|m| &m.observations)
                .collect::<Vec<_>>();
            let unknown = observations
                .iter()
                .filter(|o| o.result == "unknown")
                .count();
            println!(
                "C# identity/null observations: {} methods, {} checks, {} unresolved outcomes, {} blockers; native class emission UNAVAILABLE",
                report.methods.len(),
                observations.len(),
                unknown,
                report.blockers.len()
            );
            for blocker in &report.blockers {
                eprintln!(
                    "{}:{}: {}",
                    blocker.span.file, blocker.span.line, blocker.reason
                );
            }
        }
        if !report.analysis_complete {
            return Err("class identity/null analysis incomplete; no proven result".into());
        }
        return Ok(());
    }
    if args[0] == "class-null-flow" {
        let report = analyze_reference_null_flow(&manifest.root, &sources);
        if json {
            println!("{}", serde_json::to_string_pretty(&report)?);
        } else {
            let events = report.methods.iter().map(|m| m.events.len()).sum::<usize>();
            let joins = report
                .methods
                .iter()
                .flat_map(|m| &m.events)
                .filter(|e| e.kind == "join")
                .count();
            println!(
                "C# null-flow: {} methods, {} events, {} joins, {} blockers; native class emission UNAVAILABLE",
                report.methods.len(),
                events,
                joins,
                report.blockers.len()
            );
            for blocker in &report.blockers {
                eprintln!(
                    "{}:{}: {}",
                    blocker.span.file, blocker.span.line, blocker.reason
                );
            }
        }
        if !report.analysis_complete {
            return Err("class branch null-flow analysis incomplete".into());
        }
        return Ok(());
    }
    if args[0] == "class-escape" {
        let report = analyze_reference_escape_constraints(&manifest.root, &sources);
        if json {
            println!("{}", serde_json::to_string_pretty(&report)?);
        } else {
            let sites = report.classes.iter().map(|c| c.sites.len()).sum::<usize>();
            println!(
                "C# escape constraints: {} classes, {} potential sites, {} blockers; ownership UNRESOLVED, native emission UNAVAILABLE",
                report.classes.len(),
                sites,
                report.blockers.len()
            );
            for blocker in &report.blockers {
                eprintln!(
                    "{}:{}: {}",
                    blocker.span.file, blocker.span.line, blocker.reason
                );
            }
        }
        if !report.risk_sites_catalogued {
            return Err("C# class escape inventory incomplete".into());
        }
        return Ok(());
    }
    if args[0] == "class-ownership" {
        let report = assess_class_ownership_policies(
            &manifest.root,
            &sources,
            &manifest.ownership_candidates,
        );
        if json {
            println!("{}", serde_json::to_string_pretty(&report)?);
        } else {
            let instance_count = report
                .classes
                .iter()
                .filter(|class| class.has_reference_identity)
                .count();
            let blockers = report
                .classes
                .iter()
                .map(|class| class.requirements.len())
                .sum::<usize>();
            println!(
                "C# ownership gate: {} instance classes, {} unmet requirements, {} input blockers; all native instance-class emission REFUSED",
                instance_count,
                blockers,
                report.blockers.len()
            );
            for class in &report.classes {
                println!(
                    "{}: {} ({} unmet requirements)",
                    class.qualified_name,
                    class.disposition,
                    class.requirements.len()
                );
            }
            for blocker in &report.blockers {
                eprintln!(
                    "{}:{}: {}",
                    blocker.span.file, blocker.span.line, blocker.reason
                );
            }
        }
        return Err(
            "C# instance ownership policy cannot be approved from source-only evidence".into(),
        );
    }
    if args[0] == "class-contract" {
        let report = design_reference_class_contracts(
            &manifest.root,
            &sources,
            &manifest.ownership_candidates,
        );
        if json {
            println!("{}", serde_json::to_string_pretty(&report)?);
        } else {
            let obligations = report
                .classes
                .iter()
                .map(|c| c.obligations.len())
                .sum::<usize>();
            let sites = report
                .classes
                .iter()
                .map(|c| c.type_sites.len() + c.escape_sites.len())
                .sum::<usize>();
            println!(
                "C# class contract: {} classes, {} unproven semantic obligations, {} evidence sites, {} blockers; native class emission REFUSED",
                report.classes.len(),
                obligations,
                sites,
                report.blockers.len()
            );
            for class in &report.classes {
                println!(
                    "{}: {} ({} obligations)",
                    class.qualified_name,
                    class.disposition,
                    class.obligations.len()
                );
            }
            for blocker in &report.blockers {
                eprintln!(
                    "{}:{}: {}",
                    blocker.span.file, blocker.span.line, blocker.reason
                );
            }
        }
        return Err(
            "C# class semantics contract is unproven; native class emission refused".into(),
        );
    }
    if args[0] == "class-ir" {
        let report =
            build_reference_class_ir(&manifest.root, &sources, &manifest.ownership_candidates);
        if json {
            println!("{}", serde_json::to_string_pretty(&report)?);
        } else {
            let fields = report.classes.iter().map(|c| c.fields.len()).sum::<usize>();
            let methods = report
                .classes
                .iter()
                .map(|c| c.methods.len())
                .sum::<usize>();
            let constructors = report
                .classes
                .iter()
                .map(|c| c.constructors.len())
                .sum::<usize>();
            let properties = report
                .classes
                .iter()
                .map(|c| c.properties.len())
                .sum::<usize>();
            println!(
                "C# class IR skeleton: {} classes, {} fields, {} constructors, {} methods, {} properties, {} blockers; native class emission REFUSED",
                report.classes.len(),
                fields,
                constructors,
                methods,
                properties,
                report.blockers.len()
            );
            for blocker in &report.blockers {
                eprintln!(
                    "{}:{}: {}",
                    blocker.span.file, blocker.span.line, blocker.reason
                );
            }
        }
        return Err(
            "C# class IR is declaration-only and unverified; native class emission refused".into(),
        );
    }
    if args[0] == "class-semantics" {
        let report = link_reference_class_ir_semantics(
            &manifest.root,
            &sources,
            &manifest.ownership_candidates,
        );
        if json {
            println!("{}", serde_json::to_string_pretty(&report)?);
        } else {
            let methods = report
                .classes
                .iter()
                .map(|c| c.methods.len())
                .sum::<usize>();
            let traced = report
                .classes
                .iter()
                .flat_map(|c| &c.methods)
                .filter(|m| m.straight_line_traced || m.branch_null_traced)
                .count();
            let observations = report
                .classes
                .iter()
                .flat_map(|c| &c.methods)
                .map(|m| m.identity_observations.len())
                .sum::<usize>();
            println!(
                "C# class semantics: {} classes, {} methods, {} traced subset, {} identity observations, {} structural blockers; executable lowering REFUSED",
                report.classes.len(),
                methods,
                traced,
                observations,
                report.blockers.len()
            );
            for blocker in &report.blockers {
                eprintln!(
                    "{}:{}: {}",
                    blocker.span.file, blocker.span.line, blocker.reason
                );
            }
        }
        return Err(
            "C# class semantic evidence is source-only; native class emission refused".into(),
        );
    }
    if args[0] == "class-ops" {
        let report = catalogue_reference_operations(
            &manifest.root,
            &sources,
            &manifest.ownership_candidates,
        );
        if json {
            println!("{}", serde_json::to_string_pretty(&report)?);
        } else {
            let methods = report
                .classes
                .iter()
                .map(|c| c.methods.len())
                .sum::<usize>();
            let ops = report
                .classes
                .iter()
                .map(|c| {
                    c.class_scope_operations.len()
                        + c.methods.iter().map(|m| m.operations.len()).sum::<usize>()
                        + c.constructors
                            .iter()
                            .map(|m| m.operations.len())
                            .sum::<usize>()
                })
                .sum::<usize>();
            let blocked = report
                .classes
                .iter()
                .map(|c| {
                    c.class_scope_operations
                        .iter()
                        .chain(c.methods.iter().flat_map(|m| &m.operations))
                        .chain(c.constructors.iter().flat_map(|m| &m.operations))
                        .filter(|op| op.blocks_lowering())
                        .count()
                })
                .sum::<usize>();
            println!(
                "C# reference operations: {} classes, {} methods, {} symbolic nodes, {} unresolved or potential-effect nodes, {} blockers; native class emission REFUSED",
                report.classes.len(),
                methods,
                ops,
                blocked,
                report.blockers.len()
            );
            for blocker in &report.blockers {
                eprintln!(
                    "{}:{}: {}",
                    blocker.span.file, blocker.span.line, blocker.reason
                );
            }
        }
        return Err(
            "C# reference operations are source-only; native class emission refused".into(),
        );
    }
    if args[0] == "class-op-gate" {
        let report =
            audit_reference_operations(&manifest.root, &sources, &manifest.ownership_candidates);
        if json {
            println!("{}", serde_json::to_string_pretty(&report)?);
        } else {
            let operations = report
                .classes
                .iter()
                .map(|c| c.operation_count)
                .sum::<usize>();
            let missing = report
                .classes
                .iter()
                .map(|c| c.findings.len())
                .sum::<usize>();
            let effects = report
                .classes
                .iter()
                .map(|c| c.unresolved_effect_count + c.potential_escape_count)
                .sum::<usize>();
            println!(
                "C# reference op gate: {} classes, {} symbolic operations, {} unresolved/effect sites, {} integrity findings, {} blockers; native class emission REFUSED",
                report.classes.len(),
                operations,
                effects,
                missing,
                report.blockers.len()
            );
            for c in &report.classes {
                println!(
                    "{}: source replay {}, native blocked",
                    c.qualified_name,
                    if c.source_replay_matches {
                        "match"
                    } else {
                        "MISMATCH"
                    }
                );
                for finding in &c.findings {
                    eprintln!(
                        "{}:{}: {}: {}",
                        finding.span.file, finding.span.line, finding.code, finding.reason
                    );
                }
            }
            for blocker in &report.blockers {
                eprintln!(
                    "{}:{}: {}",
                    blocker.span.file, blocker.span.line, blocker.reason
                );
            }
        }
        return Err(
            "C# reference operation audit is source-only; native class emission refused".into(),
        );
    }
    if args[0] == "class-flow" {
        let report = catalogue_reference_flow_shapes(
            &manifest.root,
            &sources,
            &manifest.ownership_candidates,
        );
        if json {
            println!("{}", serde_json::to_string_pretty(&report)?);
        } else {
            let methods = report
                .classes
                .iter()
                .map(|c| c.methods.len())
                .sum::<usize>();
            let opaque = report
                .classes
                .iter()
                .flat_map(|c| &c.methods)
                .filter(|m| m.disposition == "opaque_unresolved")
                .count();
            let nodes = report
                .classes
                .iter()
                .flat_map(|c| &c.methods)
                .map(|m| m.nodes.len())
                .sum::<usize>();
            let edges = report
                .classes
                .iter()
                .flat_map(|c| &c.methods)
                .map(|m| m.edges.len())
                .sum::<usize>();
            println!(
                "C# reference flow shape: {} classes, {} methods ({} opaque), {} nodes, {} edges, {} blockers; native class emission REFUSED",
                report.classes.len(),
                methods,
                opaque,
                nodes,
                edges,
                report.blockers.len(),
            );
            for blocker in &report.blockers {
                eprintln!(
                    "{}:{}: {}",
                    blocker.span.file, blocker.span.line, blocker.reason
                );
            }
        }
        return Err("C# reference CFG is syntax-only; no ownership, execution semantics or native class emission".into());
    }
    if args[0] == "class-flow-state" {
        let report =
            propagate_reference_states(&manifest.root, &sources, &manifest.ownership_candidates);
        if json {
            println!("{}", serde_json::to_string_pretty(&report)?);
        } else {
            let methods = report
                .classes
                .iter()
                .map(|c| c.methods.len())
                .sum::<usize>();
            let traced = report
                .classes
                .iter()
                .flat_map(|c| &c.methods)
                .filter(|m| m.symbolic_state_catalogued)
                .count();
            let joins = report
                .classes
                .iter()
                .flat_map(|c| &c.methods)
                .map(|m| m.joins.len())
                .sum::<usize>();
            println!(
                "C# reference flow states: {} classes, {} methods ({} source-traced), {} join checks, {} blockers; native class emission REFUSED",
                report.classes.len(),
                methods,
                traced,
                joins,
                report.blockers.len(),
            );
            for blocker in &report.blockers {
                eprintln!(
                    "{}:{}: {}",
                    blocker.span.file, blocker.span.line, blocker.reason
                );
            }
        }
        return Err(
            "C# class flow states are symbolic and unverified; native class emission refused"
                .into(),
        );
    }
    if args[0] == "class-effects" {
        let report = catalogue_reference_effect_routes(
            &manifest.root,
            &sources,
            &manifest.ownership_candidates,
        );
        if json {
            println!("{}", serde_json::to_string_pretty(&report)?);
        } else {
            let methods = report
                .classes
                .iter()
                .map(|c| c.methods.len())
                .sum::<usize>();
            let sites = report
                .classes
                .iter()
                .map(|c| {
                    c.class_scope_sites.len()
                        + c.constructors.iter().map(|k| k.sites.len()).sum::<usize>()
                        + c.methods.iter().map(|m| m.sites.len()).sum::<usize>()
                })
                .sum::<usize>();
            let traced = report
                .classes
                .iter()
                .flat_map(|c| &c.methods)
                .filter(|m| m.traced_paths_catalogued)
                .count();
            println!(
                "C# reference effects: {} classes, {} methods ({} source-traced), {} potential sites, {} blockers; native class emission REFUSED",
                report.classes.len(),
                methods,
                traced,
                sites,
                report.blockers.len(),
            );
            for blocker in &report.blockers {
                eprintln!(
                    "{}:{}: {}",
                    blocker.span.file, blocker.span.line, blocker.reason
                );
            }
        }
        return Err(
            "C# reference effects are potential and source-only; native class emission refused"
                .into(),
        );
    }
    if args[0] == "class-lifetime" {
        let report = catalogue_reference_lifetime_constraints(
            &manifest.root,
            &sources,
            &manifest.ownership_candidates,
        );
        if json {
            println!("{}", serde_json::to_string_pretty(&report)?);
        } else {
            let obligations = report
                .classes
                .iter()
                .map(|class| {
                    class.class_scope_constraints.len()
                        + class
                            .methods
                            .iter()
                            .map(|m| m.constraints.len())
                            .sum::<usize>()
                        + class
                            .constructors
                            .iter()
                            .map(|c| c.constraints.len())
                            .sum::<usize>()
                        + class.ownership_requirements.len()
                })
                .sum::<usize>();
            println!(
                "C# class lifetime inventory: {} classes, {} unproven constraints, {} blockers; ownership/emission REFUSED",
                report.classes.len(),
                obligations,
                report.blockers.len(),
            );
            for blocker in &report.blockers {
                eprintln!(
                    "{}:{}: {}",
                    blocker.span.file, blocker.span.line, blocker.reason
                );
            }
        }
        return Err(
            "C# lifetime constraints are source-only; native class emission refused".into(),
        );
    }
    if args[0] == "class-policy-matrix" {
        let report = review_reference_policy_matrix(
            &manifest.root,
            &sources,
            &manifest.ownership_candidates,
        );
        if json {
            println!("{}", serde_json::to_string_pretty(&report)?);
        } else {
            let candidates = report
                .classes
                .iter()
                .map(|c| c.candidates.len())
                .sum::<usize>();
            let concerns = report
                .classes
                .iter()
                .flat_map(|c| &c.candidates)
                .map(|candidate| candidate.concerns.len())
                .sum::<usize>();
            println!(
                "C# policy matrix: {} classes, {} blocked candidates, {} unproven concerns, {} blockers; no native selection",
                report.classes.len(),
                candidates,
                concerns,
                report.blockers.len(),
            );
            for blocker in &report.blockers {
                eprintln!(
                    "{}:{}: {}",
                    blocker.span.file, blocker.span.line, blocker.reason
                );
            }
        }
        return Err(
            "C# source policy candidates are hypotheses, never native ownership approval".into(),
        );
    }
    if matches!(
        args[0].as_str(),
        "class-fault-corpus" | "class-fault-corpus-write"
    ) {
        let corpus = generate_null_read_fault_probes(
            &manifest.root,
            &sources,
            &manifest.ownership_candidates,
            &manifest.scenario,
        )
        .map_err(|e| format!("C# automatic null-fault corpus denied: {e}"))?;
        if args[0] == "class-fault-corpus-write" {
            let dir = Path::new(&args[2]);
            std::fs::create_dir(dir)?;
            let mut source = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(dir.join("OriginalSource.cs"))?;
            source.write_all(sources[0].content.as_bytes())?;
            source.flush()?;
            for (index, probe) in corpus.probes.iter().enumerate() {
                let manifest = serde_json::json!({
                    "root": &probe.case_id,
                    "sources": ["OriginalSource.cs"],
                    "ownership_candidates": &manifest.ownership_candidates,
                    "scenario": &probe.scenario,
                });
                let mut file = OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(dir.join(format!("case-{index:02}.json")))?;
                file.write_all(serde_json::to_string_pretty(&manifest)?.as_bytes())?;
                file.flush()?;
            }
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(dir.join("corpus.json"))?;
            file.write_all(serde_json::to_string_pretty(&corpus)?.as_bytes())?;
            file.flush()?;
        }
        if json {
            println!("{}", serde_json::to_string_pretty(&corpus)?);
        } else {
            println!(
                "C# null fault corpus: {} model-authored probes ({}), original-vs-native proof absent",
                corpus.probes.len(),
                corpus.class_name,
            );
        }
        return Ok(());
    }
    if args[0] == "class-fault-witness" {
        let witness = witness_terminal_null_read(
            &manifest.root,
            &sources,
            &manifest.ownership_candidates,
            &manifest.scenario,
        )
        .map_err(|e| format!("bounded null-fault witness denied: {e}"))?;
        if json {
            println!("{}", serde_json::to_string_pretty(&witness)?);
        } else {
            println!(
                "C# negative path: {} successful model steps then a null {} at step {}; no CLR/native execution",
                witness.prefix.len(),
                witness.field_name,
                witness.terminal_index,
            );
        }
        return Err(
            "C# null fault is a Rust-only witness, not an independently observed CLR exception"
                .into(),
        );
    }
    if args[0] == "class-fault-harness" {
        let bundle = build_null_read_fault_harness(
            &manifest.root,
            &sources,
            &manifest.ownership_candidates,
            &manifest.scenario,
        )
        .map_err(|e| format!("C# null-fault harness denied: {e}"))?;
        let dir = Path::new(&args[2]);
        std::fs::create_dir(dir)?;
        let files = [
            ("OriginalSource.cs", sources[0].content.as_str()),
            (
                "OriginalHarness.cs",
                bundle.original_harness_source.as_str(),
            ),
            ("NativeHarness.rs", bundle.native_harness_source.as_str()),
            ("Oracle.csproj", bundle.oracle_project_source.as_str()),
        ];
        for (name, content) in files {
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(dir.join(name))?;
            file.write_all(content.as_bytes())?;
            file.flush()?;
        }
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(dir.join("harness.json"))?;
        file.write_all(serde_json::to_string_pretty(&bundle)?.as_bytes())?;
        file.flush()?;
        if json {
            println!("{}", serde_json::to_string_pretty(&bundle)?);
        } else {
            println!(
                "C# typed exception and Rust Option fault-adapter SOURCES written to {}; never executed",
                dir.display(),
            );
        }
        return Ok(());
    }
    if args[0] == "class-fault-parity" {
        let bundle = build_null_read_fault_harness(
            &manifest.root,
            &sources,
            &manifest.ownership_candidates,
            &manifest.scenario,
        )
        .map_err(|e| format!("fault comparator contract denied: {e}"))?;
        let original_path = Path::new(&args[2]);
        let native_path = Path::new(&args[3]);
        for path in [original_path, native_path] {
            if std::fs::metadata(path)?.len() > 2 * 1024 * 1024 {
                return Err("fault recording exceeds 2 MiB per file".into());
            }
        }
        let original = std::fs::read_to_string(original_path)?;
        let native = std::fs::read_to_string(native_path)?;
        let result = compare_class_fault_stdout(
            &manifest.root,
            &bundle.source_fingerprint,
            &manifest.scenario,
            &bundle.witness,
            &original,
            &native,
        );
        if json {
            println!("{}", serde_json::to_string_pretty(&result)?);
        } else {
            println!(
                "C# null-fault comparison: parsed={}, pair_match={}, model_match={}, mismatches={}; CLR exception parity UNVERIFIED",
                result.structurally_valid,
                result.pair_observations_match,
                result.model_witness_matches_both,
                result.mismatches.len(),
            );
        }
        if result.structurally_valid && result.model_witness_matches_both {
            return Ok(());
        }
        return Err("C# and Rust null-fault recordings differ or violate the witness".into());
    }
    if args[0] == "class-diff-preflight" {
        let report = audit_class_differential_preflight(
            &manifest.root,
            &sources,
            &manifest.ownership_candidates,
            &manifest.scenario,
        );
        if json {
            println!("{}", serde_json::to_string_pretty(&report)?);
        } else {
            let gaps = report
                .obligations
                .iter()
                .filter(|o| o.status == "unproven" || o.status == "missing_scenario")
                .count();
            println!(
                "C# class differential preflight: authored_harness={}, {} unresolved checks, {} blockers; readiness DENIED",
                report.paired_harness_authored,
                gaps,
                report.source_blockers.len(),
            );
            for blocker in &report.source_blockers {
                eprintln!("{blocker}");
            }
        }
        return Err(
            "C# differential preflight is design/model evidence only; production emission DENIED"
                .into(),
        );
    }
    if args[0] == "class-harness" {
        let bundle = build_paired_class_harness(
            &manifest.root,
            &sources,
            &manifest.ownership_candidates,
            &manifest.scenario,
        )
        .map_err(|e| format!("paired C# class harness refused: {e}"))?;
        let dir = Path::new(&args[2]);
        std::fs::create_dir(dir)?;
        let original = dir.join("OriginalHarness.cs");
        let generated = dir.join("NativeHarness.rs");
        let provenance = dir.join("harness.json");
        let original_copy = dir.join("OriginalSource.cs");
        let oracle_project = dir.join("Oracle.csproj");
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(original_copy)?;
        file.write_all(sources[0].content.as_bytes())?;
        file.flush()?;
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(oracle_project)?;
        file.write_all(bundle.oracle_project_source.as_bytes())?;
        file.flush()?;
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(original)?;
        file.write_all(bundle.clr_harness_source.as_bytes())?;
        file.flush()?;
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(generated)?;
        file.write_all(bundle.native_harness_source.as_bytes())?;
        file.flush()?;
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(provenance)?;
        file.write_all(serde_json::to_string_pretty(&bundle)?.as_bytes())?;
        file.flush()?;
        if json {
            println!("{}", serde_json::to_string_pretty(&bundle)?);
        } else {
            println!(
                "Isolated C# .NET8 oracle source and Rust harness created in {}; no CLR execution, rustc, GC or parity proof",
                dir.display(),
            );
        }
        return Ok(());
    }
    if args[0] == "class-parity" {
        let contract = build_paired_class_harness(
            &manifest.root,
            &sources,
            &manifest.ownership_candidates,
            &manifest.scenario,
        )
        .map_err(|e| format!("class parity comparison contract refused: {e}"))?;
        let original_path = Path::new(&args[2]);
        let native_path = Path::new(&args[3]);
        for path in [original_path, native_path] {
            if std::fs::metadata(path)?.len() > 2 * 1024 * 1024 {
                return Err("class parity recording exceeds 2 MiB per file".into());
            }
        }
        let original = std::fs::read_to_string(original_path)?;
        let native = std::fs::read_to_string(native_path)?;
        let fingerprint = source_pair_fingerprint(&sources[0].content, &manifest.scenario);
        let comparison = compare_class_parity_stdout(
            &manifest.root,
            &fingerprint,
            &manifest.scenario,
            &original,
            &native,
        );
        let triage = triangulate_class_parity(comparison, &contract.expected_vm_steps);
        if json {
            println!("{}", serde_json::to_string_pretty(&triage)?);
        } else {
            println!(
                "C# class three-way diagnostics: {} steps, pair_match={}, CLR_vs_VM={}, native_vs_VM={}; origin and CLR parity UNVERIFIED",
                manifest.scenario.len(),
                triage.comparison.observations_match,
                triage.original_vs_vm.len(),
                triage.native_vs_vm.len(),
            );
        }
        if triage.comparison.structurally_valid
            && triage.comparison.observations_match
            && triage.vm_model_agrees_with_both
        {
            return Ok(());
        }
        return Err("C# recordings disagree, are invalid or diverge from VM model".into());
    }
    if args[0] == "class-preview" {
        let report =
            lower_reference_class_vm(&manifest.root, &sources, &manifest.ownership_candidates);
        let preview = emit_reference_class_preview(&report)
            .map_err(|e| format!("unverified C# class preview refused: {e}"))?;
        let target = Path::new(&args[2]);
        if target.extension().and_then(|ext| ext.to_str()) != Some("rs") {
            return Err("C# class preview requires a new .rs destination".into());
        }
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(target)?;
        file.write_all(preview.rust_source.as_bytes())?;
        file.flush()?;
        if json {
            println!("{}", serde_json::to_string_pretty(&preview)?);
        } else {
            println!(
                "Unverified native class PREVIEW written to {}; CLR/GC parity NOT proven; production emission DENIED",
                target.display(),
            );
        }
        return Ok(());
    }
    if args[0] == "class-simulate" {
        let report = replay_reference_class_vm(
            &manifest.root,
            &sources,
            &manifest.ownership_candidates,
            &manifest.scenario,
        );
        if json {
            println!("{}", serde_json::to_string_pretty(&report)?);
        } else {
            println!(
                "C# class simulation (Rust-only): {} scripted observations, {} objects, {} blockers; CLR parity UNVERIFIED; native emission DENIED",
                report.observations.len(),
                report.heap_object_count,
                report.blockers.len(),
            );
            for blocker in &report.blockers {
                eprintln!(
                    "{}:{}: {}",
                    blocker.span.file, blocker.span.line, blocker.reason
                );
            }
        }
        if report.simulated {
            return Ok(());
        }
        return Err("bounded class simulation blocked; no native class emitter enabled".into());
    }
    if args[0] == "class-execution" {
        let report = design_reference_class_execution(
            &manifest.root,
            &sources,
            &manifest.ownership_candidates,
        );
        if json {
            println!("{}", serde_json::to_string_pretty(&report)?);
        } else {
            let transitions = report
                .classes
                .iter()
                .map(|class| class.transitions.len())
                .sum::<usize>();
            println!(
                "C# class execution design: {} classes, {} unimplemented transitions, {} blockers; native emission DENIED",
                report.classes.len(),
                transitions,
                report.blockers.len(),
            );
            for blocker in &report.blockers {
                eprintln!(
                    "{}:{}: {}",
                    blocker.span.file, blocker.span.line, blocker.reason
                );
            }
        }
        return Err(
            "C# class execution transitions are design-only; native class emission DENIED".into(),
        );
    }
    if args[0] == "class-readiness" {
        let report = audit_reference_class_readiness(
            &manifest.root,
            &sources,
            &manifest.ownership_candidates,
        );
        if json {
            println!("{}", serde_json::to_string_pretty(&report)?);
        } else {
            let checks = report.classes.iter().map(|c| c.checks.len()).sum::<usize>();
            let missing = report
                .classes
                .iter()
                .flat_map(|c| &c.checks)
                .filter(|c| c.status == "implementation_missing")
                .count();
            println!(
                "C# class readiness: {} classes, {} source-only checks, {} missing runtime/compiler/parity gates, {} blockers; native emission DENIED",
                report.classes.len(),
                checks,
                missing,
                report.blockers.len(),
            );
            for class in &report.classes {
                println!(
                    "{}: {} ({} unproven domains)",
                    class.qualified_name,
                    class.disposition,
                    class.unproven_semantic_domains.len()
                );
            }
            for blocker in &report.blockers {
                eprintln!(
                    "{}:{}: {}",
                    blocker.span.file, blocker.span.line, blocker.reason
                );
            }
        }
        return Err(
            "C# CLR class semantic parity is unproven; native class readiness DENIED".into(),
        );
    }
    let report = analyze_workspace_sources(&manifest.root, &sources);
    if json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        println!(
            "C# workspace: {} source files, {} types, {} cross-file edges, {} blockers; parity UNVERIFIED",
            report.files.len(),
            report.types.len(),
            report.dependencies.len(),
            report.blockers.len()
        );
        for b in &report.blockers {
            eprintln!("{}:{}: {}", b.span.file, b.span.line, b.reason);
        }
    }
    if !report.complete() {
        return Err("C# workspace is incomplete; no native output".into());
    }
    if args[0] == "workspace-translate" {
        let target = Path::new(&args[2]);
        if target.extension().and_then(|s| s.to_str()) != Some("rs") {
            return Err("workspace native output must end with .rs".into());
        }
        let native = report.emit_rust()?;
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(target)?;
        file.write_all(native.as_bytes())?;
        file.flush()?;
        if !json {
            println!("Generated independent native Rust modules; source parity NOT proven");
        }
    }
    Ok(())
}

fn run_class_analysis(args: &[String], argc: usize, json: bool) -> Result<(), Box<dyn Error>> {
    if argc != 2 {
        return Err("usage: rustify-csharp class-analyze <file.cs> [--json]".into());
    }
    let source = &args[1];
    if Path::new(source).extension().and_then(|ext| ext.to_str()) != Some("cs")
        || std::fs::metadata(source)?.len() > 1024 * 1024
    {
        return Err("class analysis requires one .cs file <=1 MiB".into());
    }
    let input = std::fs::read_to_string(source)?;
    let report = analyze_reference_classes(source, &input);
    if json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        println!(
            "C# class inventory: {} classes, {} blockers, native class emission UNAVAILABLE",
            report.classes.len(),
            report.blockers.len()
        );
        for blocker in &report.blockers {
            eprintln!(
                "{}:{}: {}",
                blocker.span.file, blocker.span.line, blocker.reason
            );
        }
    }
    if !report.syntax_analyzed || report.classes.is_empty() || !report.blockers.is_empty() {
        return Err("reference class syntax could not be fully classified".into());
    }
    Ok(())
}
