
use rustify_core::{ANALYSIS_SCHEMA, Analysis, Severity, SourceFile, SourceLanguage, SourceRisk};
use std::error::Error;
use std::fmt;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

const MAX_SCAN_BYTES: u64 = 1_048_576;
const MAX_FILES: usize = 100_000;
const MAX_DEPTH: usize = 64;
const MAX_ENTRIES: usize = 200_000;
const MAX_TOTAL_SCAN_BYTES: u64 = 64 * 1024 * 1024;
const MAX_RISKS: usize = 100_000;

#[derive(Debug)]
pub enum AnalyzeError {
    Io(io::Error),
    NotADirectory(PathBuf),
    LimitExceeded(&'static str),
    NonPortablePath(PathBuf),
}

impl fmt::Display for AnalyzeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "source inventory failed: {error}"),
            Self::NotADirectory(path) => {
                write!(f, "analysis root is not a directory: {}", path.display())
            }
            Self::LimitExceeded(limit) => write!(f, "source inventory exceeded {limit}"),
            Self::NonPortablePath(path) => write!(f, "nonportable source path: {}", path.display()),
        }
    }
}

impl Error for AnalyzeError {}

impl From<io::Error> for AnalyzeError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

pub fn analyze(root: impl AsRef<Path>) -> Result<Analysis, AnalyzeError> {
    let root = fs::canonicalize(root)?;
    if !root.is_dir() {
        return Err(AnalyzeError::NotADirectory(root));
    }

    let mut result = Analysis {
        schema: ANALYSIS_SCHEMA.to_owned(),
        root: root.to_string_lossy().into_owned(),
        files: Vec::new(),
        risks: Vec::new(),
        unscanned_sources: 0,
    };
    let mut directories = vec![(root.clone(), 0_usize)];
    let mut entries = 0_usize;
    let mut scanned_bytes = 0_u64;

    while let Some((directory, depth)) = directories.pop() {
        if depth > MAX_DEPTH {
            return Err(AnalyzeError::LimitExceeded("maximum directory depth"));
        }
        for entry in fs::read_dir(directory)? {
            let entry = entry?;
            entries += 1;
            if entries > MAX_ENTRIES {
                return Err(AnalyzeError::LimitExceeded("maximum directory entry count"));
            }
            let file_type = entry.file_type()?;
            if file_type.is_symlink() {
                continue;
            }
            let name = entry.file_name();
            if file_type.is_dir() {
                if !ignored_dir(&name.to_string_lossy()) {
                    directories.push((entry.path(), depth + 1));
                }
                continue;
            }
            if !file_type.is_file() {
                continue;
            }
            let path = entry.path();
            let language = SourceLanguage::from_path(&path);
            if language == SourceLanguage::Unknown {
                continue;
            }
            if result.files.len() >= MAX_FILES {
                return Err(AnalyzeError::LimitExceeded("maximum source file count"));
            }
            let relative = path
                .strip_prefix(&root)
                .expect("walked path is beneath the canonical analysis root");
            let relative = relative
                .components()
                .map(|part| {
                    part.as_os_str()
                        .to_str()
                        .filter(|name| !name.contains('\\'))
                        .ok_or_else(|| AnalyzeError::NonPortablePath(path.clone()))
                })
                .collect::<Result<Vec<_>, _>>()?
                .join("/");
            let bytes = entry.metadata()?.len();
            result.files.push(SourceFile {
                path: relative.clone(),
                language,
                bytes,
            });
            if bytes > MAX_SCAN_BYTES {
                result.unscanned_sources += 1;
                continue;
            }
            let remaining = MAX_TOTAL_SCAN_BYTES - scanned_bytes;
            let mut content = Vec::new();
            let read_limit = MAX_SCAN_BYTES.min(remaining) + 1;
            let read = fs::File::open(path)
                .and_then(|file| file.take(read_limit).read_to_end(&mut content));
            scanned_bytes += content.len() as u64;
            if scanned_bytes > MAX_TOTAL_SCAN_BYTES {
                return Err(AnalyzeError::LimitExceeded("aggregate source read budget"));
            }
            if read.is_err() || content.len() as u64 > MAX_SCAN_BYTES {
                result.unscanned_sources += 1;
            } else if let Ok(text) = String::from_utf8(content) {
                scan_risks(&relative, language, &text, &mut result.risks);
                if result.risks.len() > MAX_RISKS {
                    return Err(AnalyzeError::LimitExceeded("maximum risk hint count"));
                }
            } else {
                result.unscanned_sources += 1;
            }
        }
    }

    result
        .files
        .sort_by(|left, right| left.path.cmp(&right.path));
    result.risks.sort_by(|left, right| {
        (&left.file, left.line, &left.code).cmp(&(&right.file, right.line, &right.code))
    });
    Ok(result)
}

fn ignored_dir(name: &str) -> bool {
    matches!(
        name,
        ".git"
            | ".hg"
            | ".svn"
            | "target"
            | "node_modules"
            | ".venv"
            | "venv"
            | "__pycache__"
            | "dist"
            | "build"
            | ".next"
            | "coverage"
            | "vendor"
    )
}

fn scan_risks(path: &str, language: SourceLanguage, source: &str, out: &mut Vec<SourceRisk>) {
    for (index, line) in source.lines().enumerate() {
        let mut flag = |token: &str, code: &str, explanation: &str| {
            if line.contains(token) {
                out.push(SourceRisk {
                    file: path.to_owned(),
                    line: index + 1,
                    severity: Severity::High,
                    code: code.to_owned(),
                    explanation: explanation.to_owned(),
                });
            }
        };
        match language {
            SourceLanguage::JavaScript | SourceLanguage::TypeScript => {
                flag(
                    "eval(",
                    "dynamic-evaluation",
                    "Dynamic evaluation needs explicit semantic review",
                );
                flag(
                    "new Function(",
                    "dynamic-code",
                    "Runtime-generated code cannot be lowered by static syntax translation",
                );
                flag(
                    "Proxy(",
                    "reflective-proxy",
                    "Proxy behavior requires identity and trap semantics",
                );
            }
            SourceLanguage::Python => {
                flag(
                    "eval(",
                    "dynamic-evaluation",
                    "Dynamic evaluation needs explicit semantic review",
                );
                flag(
                    "exec(",
                    "dynamic-code",
                    "Runtime-generated code needs explicit review",
                );
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inventory_skips_symlink_like_external_dirs_and_flags_risks() {
        let root = std::env::temp_dir().join(format!(
            "rustify-analyzer-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("time is valid")
                .as_nanos()
        ));
        fs::create_dir_all(root.join("src")).expect("create fixture");
        fs::create_dir_all(root.join("node_modules")).expect("create ignored directory");
        fs::write(root.join("src/index.ts"), "const x = eval(input);\n").expect("write source");
        fs::write(root.join("node_modules/hidden.ts"), "eval(a)").expect("write ignored");
        let result = analyze(&root).expect("analysis");
        fs::remove_dir_all(&root).expect("remove fixture");
        assert_eq!(result.files.len(), 1);
        assert_eq!(result.files[0].path, "src/index.ts");
        assert_eq!(result.risks.len(), 1);
        assert_eq!(result.risks[0].line, 1);
    }

    #[test]
    fn inventory_preserves_unscanned_sources_and_feeds_existing_plan() {
        let root = std::env::temp_dir().join(format!(
            "adf-inventory-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&root).unwrap();
        fs::write(root.join("main.rs"), "fn main() {}").unwrap();
        fs::write(root.join("legacy.cs"), "public class Legacy {}").unwrap();
        fs::write(
            root.join("large.ts"),
            vec![b'x'; MAX_SCAN_BYTES as usize + 1],
        )
        .unwrap();
        fs::write(root.join("binary.py"), [0xff, 0xfe]).unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(root.join("main.rs"), root.join("linked.rs")).unwrap();
        let inventory = analyze(&root).unwrap();
        let plan = crate::plan(&inventory);
        assert_eq!(inventory.files.len(), 4);
        assert_eq!(inventory.unscanned_sources, 2);
        assert_eq!(inventory.files[0].path, "binary.py");
        assert!(inventory.risks.is_empty());
        assert_eq!(plan.units.len(), 4);
        assert_eq!(plan.blockers.len(), 3);
        assert!(!plan.translation_implemented);
        assert!(analyze(root.join("main.rs")).is_err());
        fs::remove_dir_all(root).unwrap();
    }
}
