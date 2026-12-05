use crate::lower_csharp_enum;
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

const MAX_FILES: usize = 20_000;
const MAX_DEPTH: usize = 32;
pub(crate) const MAX_SOURCE_BYTES: u64 = 1024 * 1024;

#[derive(Debug, Clone, Serialize)]
pub struct EnumInventoryEntry {
    pub relative_path: String,
    pub disposition: String,
    pub enum_name: Option<String>,
    pub enum_members: usize,
    pub blocker: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct EnumInventory {
    pub schema: &'static str,
    pub root: String,
    pub files_scanned: usize,
    pub enum_candidates: usize,
    pub blocked: usize,
    pub generated_rust_compiled: bool,
    pub clr_parity_verified: bool,
    pub entries: Vec<EnumInventoryEntry>,
}

fn walk(root: &Path, dir: &Path, depth: usize, files: &mut Vec<PathBuf>) -> Result<(), String> {
    if depth > MAX_DEPTH {
        return Err("enum inventory directory depth exceeds 32".into());
    }
    let mut items = fs::read_dir(dir)
        .map_err(|e| format!("cannot list source directory: {e}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("cannot enumerate source directory: {e}"))?;
    items.sort_by_key(|entry| entry.file_name());
    for entry in items {
        let path = entry.path();
        let kind = entry
            .file_type()
            .map_err(|e| format!("cannot inspect source entry: {e}"))?;
        if kind.is_symlink() {
            continue;
        }
        if kind.is_dir() {
            walk(root, &path, depth + 1, files)?;
        } else if kind.is_file() && path.extension().is_some_and(|ext| ext == "cs") {
            if !path.starts_with(root) {
                return Err("source escaped requested root".into());
            }
            if files.len() == MAX_FILES {
                return Err("enum inventory exceeds 20,000 C# inputs".into());
            }
            files.push(path);
        }
    }
    Ok(())
}

pub(crate) fn scan_csharp_source_paths(root: &Path) -> Result<Vec<PathBuf>, String> {
    let kind = fs::symlink_metadata(root)
        .map_err(|e| format!("cannot inspect source root: {e}"))?
        .file_type();
    if !kind.is_dir() || kind.is_symlink() {
        return Err("source root must be a real directory, not a symlink".into());
    }
    let mut files = Vec::new();
    walk(root, root, 0, &mut files)?;
    files.sort();
    Ok(files)
}

pub fn inventory_csharp_enums(root: &Path) -> Result<EnumInventory, String> {
    let files = scan_csharp_source_paths(root)?;
    let mut entries = Vec::with_capacity(files.len());
    let mut candidates = 0;
    for path in files {
        let relative = path
            .strip_prefix(root)
            .map_err(|_| "C# file left requested root")?
            .to_str()
            .ok_or("non-UTF-8 source path unsupported")?
            .replace('\\', "/");
        let source = fs::metadata(&path).map_err(|e| format!("cannot inspect C# file: {e}"));
        let result = match source {
            Ok(metadata) if metadata.len() <= MAX_SOURCE_BYTES => fs::read_to_string(&path)
                .map_err(|e| format!("cannot decode C# source: {e}"))
                .and_then(|text| lower_csharp_enum(&relative, &text)),
            Ok(_) => Err("C# input exceeds the 1 MiB enum parsing limit".into()),
            Err(err) => Err(err),
        };
        match result {
            Ok(report) => {
                candidates += 1;
                entries.push(EnumInventoryEntry {
                    relative_path: relative,
                    disposition: "native_enum_candidate".into(),
                    enum_name: Some(report.name),
                    enum_members: report.members.len(),
                    blocker: None,
                });
            }
            Err(reason) => entries.push(EnumInventoryEntry {
                relative_path: relative,
                disposition: "blocked_in_enum_slice".into(),
                enum_name: None,
                enum_members: 0,
                blocker: Some(reason),
            }),
        }
    }
    Ok(EnumInventory {
        schema: "rustify/csharp-real-enum-inventory@1",
        root: root.display().to_string(),
        files_scanned: entries.len(),
        enum_candidates: candidates,
        blocked: entries.len() - candidates,
        generated_rust_compiled: false,
        clr_parity_verified: false,
        entries,
    })
}
