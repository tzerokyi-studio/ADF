use rustify_csharp::{
    analyze_source, diff_migration_feedback, generate_native_enum_batch, lower_csharp_enum,
    scan_migration_feedback,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        let base = std::env::temp_dir();
        loop {
            let path = base.join(format!(
                "adf-csharp-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("cannot create fixture directory: {error}"),
            }
        }
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn authored_static_method_emits_and_executes_native_boundaries() {
    let source =
        "public static class MathBox { public static int Add(int a, int b) { return a + b; } }";
    let report = analyze_source("MathBox.cs", source);
    assert!(report.complete(), "{:?}", report.blockers);
    assert!(!report.verified_against_original);
    let mut generated = report.emit_rust().expect("native Rust");
    generated.push_str(
        "\n#[test]\nfn authored_boundaries() {\n    assert_eq!(add(2, 3), 5);\n    assert_eq!(add(i32::MAX, 1), i32::MIN);\n}\n",
    );
    let scratch = Scratch::new();
    let file = scratch.path().join("native.rs");
    let binary = scratch.path().join("native_test");
    fs::write(&file, generated).expect("write generated fixture");
    let compile = Command::new("rustc")
        .args(["--edition=2024", "--test", "-D", "warnings"])
        .arg(&file)
        .arg("-o")
        .arg(&binary)
        .output()
        .expect("execute rustc");
    assert!(
        compile.status.success(),
        "{}",
        String::from_utf8_lossy(&compile.stderr)
    );
    let result = Command::new(binary).output().expect("run native fixture");
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stdout)
    );
}

#[test]
fn unsupported_source_refuses_native_output() {
    let source =
        "public static class MathBox { public static int Div(int a, int b) { return a / b; } }";
    let report = analyze_source("MathBox.cs", source);
    assert!(!report.complete() || report.emit_rust().is_err());
    assert!(report.emit_rust().is_err());
    assert!(lower_csharp_enum("Wide.cs", "public enum Wide : ulong { A = 0 }").is_err());
}

#[test]
fn mixed_batch_retains_blocker_and_refuses_overwrite() {
    let scratch = Scratch::new();
    let source = scratch.path().join("source");
    let output = scratch.path().join("generated");
    fs::create_dir(&source).expect("source dir");
    let supported = source.join("Shade.cs");
    fs::write(&supported, "public enum Shade : int { Zero = 0, One = 1 }")
        .expect("supported fixture");
    fs::write(source.join("Wide.cs"), "public enum Wide : ulong { A = 0 }")
        .expect("blocked fixture");
    let before = scan_migration_feedback(&source).expect("source feedback");
    let batch = generate_native_enum_batch(&source, &output).expect("native batch");
    assert_eq!(batch.sources_seen, 2);
    assert_eq!(batch.native_enum_modules_written, 1);
    assert_eq!(batch.blocked_or_unbatched, 1);
    assert!(!batch.verified_against_original_clr);
    let manifest = output.join("migration-report.json");
    let saved = fs::read(&manifest).expect("batch manifest");
    assert!(generate_native_enum_batch(&source, &output).is_err());
    assert_eq!(fs::read(manifest).expect("unchanged manifest"), saved);
    let compiled = Command::new("rustc")
        .args(["--edition=2024", "--crate-type", "lib", "-D", "warnings"])
        .arg(output.join("src/lib.rs"))
        .arg("-o")
        .arg(scratch.path().join("libbatch.rlib"))
        .output()
        .expect("compile native batch");
    assert!(
        compiled.status.success(),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    fs::write(&supported, "public enum Shade : int { Zero = 0, One = 2 }").expect("change source");
    let after = scan_migration_feedback(&source).expect("changed feedback");
    let diff = diff_migration_feedback(&before, &after).expect("feedback diff");
    assert!(!diff.gate_passed);
    assert_eq!(diff.changed_source, vec!["Shade.cs"]);
}
